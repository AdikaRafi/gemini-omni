use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::Json;
use omni_core::file_io::{NewlineMode, atomic_write_text};
use omni_gemini::{AccountSession, compute_cookie_hash, parse_viewer_status};
use rusqlite::params;
use serde_json::{Value, json};
use uuid::Uuid;

use super::common::authorize;
use crate::accounts::{
    build_account_public_views, find_existing_account_meta, insert_or_update_account,
    persist_account_sync_result,
};
use crate::agent_loop::{AgentAttachmentInput, run_local_agent_loop_with_attachments};
use crate::state::AppState;

pub(super) async fn api_gateway_status(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let cfg = state.config_snapshot();
    let cat = state.model_catalog.snapshot();
    let effective_default = cat.best_default_model(&cfg.gateway.default_model);
    let accounts_summary = if let Ok(g) = state.db.lock() {
        build_account_public_views(&g, &state.account_pool, &state.model_catalog)
    } else {
        Vec::new()
    };
    Json(json!({
        "gateway_port": cfg.gateway.port,
        "default_model": effective_default,
        "configured_default_model": cfg.gateway.default_model,
        "accounts_in_pool": state.account_pool.len(),
        "routing_strategy": cfg.gateway.routing_strategy,
        "pinned_account_id": cfg.gateway.pinned_account_id,
        "accounts": accounts_summary,
        "stateful_sessions": cfg.gateway.stateful_sessions,
        "available_models": cat.available_models,
        "locked_models": cat.locked_models,
        "account_tier": cat.tier,
        "account_authenticated": cat.authenticated,
        "catalog_source": cat.source,
        "catalog_synced_at": cat.synced_at,
        "schema_warnings": cat.schema_warnings,
        "thinking_levels": [
            {"id": "low", "value": 1, "label": "Low", "description": "Fast and efficient"},
            {"id": "medium", "value": 4, "label": "Medium", "description": "Balanced depth"},
            {"id": "high", "value": 2, "label": "High", "description": "Extra thorough"}
        ],
        "auth_warning": state.account_pool.auth_warning(),
    }))
    .into_response()
}


pub(super) async fn api_gateway_models_sync(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    let cfg = state.config_snapshot();
    let cat = state.sync_models_now().await;
    let effective_default = cat.best_default_model(&cfg.gateway.default_model);
    Json(json!({
        "ok": true,
        "account_tier": cat.tier,
        "account_authenticated": cat.authenticated,
        "catalog_source": cat.source,
        "catalog_synced_at": cat.synced_at,
        "default_model": effective_default,
        "available_models": cat.available_models,
        "locked_models": cat.locked_models,
        "schema_warnings": cat.schema_warnings,
        "auth_warning": state.account_pool.auth_warning(),
    }))
    .into_response()
}


pub(super) async fn api_gateway_cookies(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    // Allow token auth without CSRF (for Chrome extension 1-click push) or cookie+CSRF
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    let raw_str = if let Some(s) = body.get("raw").and_then(Value::as_str) {
        s.to_owned()
    } else {
        body.to_string()
    };
    let mode = body
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or("upsert")
        .trim()
        .to_ascii_lowercase();
    let req_account_id = body
        .get("account_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let req_label = body
        .get("label")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(64).collect::<String>());
    let req_auth_user = body
        .get("auth_user")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let (cfg_auth_user, default_conc) = {
        let c = state.config_snapshot();
        (
            c.gateway.auth_user.clone(),
            c.gateway.default_max_concurrency.max(1),
        )
    };
    let mut parsed_accounts =
        AccountSession::from_json_or_raw(&raw_str, req_auth_user.clone().or(cfg_auth_user));
    let count = parsed_accounts.len();
    if count == 0 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "no valid cookie entries parsed"})),
        )
            .into_response();
    }

    // Keep cookies.json backup updated for legacy CLI compatibility
    let _ = atomic_write_text(
        &state.base_dir.join("cookies.json"),
        &raw_str,
        false,
        true,
        NewlineMode::Lf,
        1024 * 1024,
    );

    let parsed_raw = serde_json::from_str::<Value>(&raw_str).ok();
    let viewer_status = body
        .get("viewer_status")
        .or_else(|| parsed_raw.as_ref().and_then(|v| v.get("viewer_status")));
    let ext_cat_opt = viewer_status.map(|vs| {
        let sig = state.model_catalog.query_signature();
        let bl = body
            .get("gemini_bl")
            .and_then(Value::as_str)
            .or_else(|| {
                parsed_raw
                    .as_ref()
                    .and_then(|v| v.get("gemini_bl"))
                    .and_then(Value::as_str)
            })
            .map(str::to_owned);
        parse_viewer_status(vs, "extension_live", &sig, bl)
    });

    let skip_sync = body
        .get("skip_sync")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut saved_ids = Vec::with_capacity(parsed_accounts.len());
    let mut saved_flags: Vec<(String, bool, bool)> = Vec::with_capacity(parsed_accounts.len());
    {
        let existing_count = state.account_pool.len();
        let db_g = match state.db.lock() {
            Ok(g) => g,
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error": "database lock error"})),
                )
                    .into_response();
            }
        };
        if mode == "replace" {
            let _ = db_g.conn().execute("DELETE FROM accounts", []);
        }
        for (i, acc) in parsed_accounts.iter_mut().enumerate() {
            let hash = if acc.cookie_hash.is_empty() {
                compute_cookie_hash(&acc.cookie_str, acc.auth_user.as_deref())
            } else {
                acc.cookie_hash.clone()
            };
            acc.cookie_hash = hash.clone();

            let requested_id = if i == 0 && mode != "add" {
                req_account_id.as_deref()
            } else {
                None
            };
            let existing_meta = if mode == "replace" {
                None
            } else {
                find_existing_account_meta(&db_g, requested_id, &hash).ok().flatten()
            };

            let (was_updated, was_dedup) = if let Some((meta, matched_by_hash)) = existing_meta {
                acc.id = meta.id.clone();
                acc.label = if i == 0 && let Some(ref lbl) = req_label {
                    lbl.clone()
                } else {
                    meta.label.clone()
                };
                acc.enabled = meta.enabled;
                acc.priority = meta.priority;
                acc.max_concurrency = meta.max_concurrency;
                acc.soft_limit_hourly = meta.soft_limit_hourly;
                acc.soft_limit_daily = meta.soft_limit_daily;
                acc.auto_switch_soft = meta.auto_switch_soft;
                acc.tier = meta.tier.clone();
                acc.status = if meta.enabled {
                    "active".to_owned()
                } else {
                    "disabled".to_owned()
                };
                acc.last_error = None;
                let dedup = matched_by_hash && requested_id.is_none_or(|rid| rid != meta.id);
                (true, dedup)
            } else {
                if i == 0 && mode != "add" && let Some(ref target_id) = req_account_id {
                    acc.id = target_id.clone();
                } else {
                    acc.id = format!("acc-{}", &Uuid::new_v4().simple().to_string()[..12]);
                }
                if i == 0 && let Some(ref lbl) = req_label {
                    acc.label = lbl.clone();
                } else {
                    let n = existing_count + i + 1;
                    let au_suffix = acc
                        .auth_user
                        .as_deref()
                        .map(|u| format!(" (u/{u})"))
                        .unwrap_or_default();
                    acc.label = format!("Account {n}{au_suffix}");
                }
                acc.priority = ((existing_count + i + 1) as i32) * 10;
                acc.max_concurrency = default_conc;
                acc.status = "active".to_owned();
                acc.last_error = None;
                (false, false)
            };

            let cat_json = ext_cat_opt
                .as_ref()
                .filter(|c| c.authenticated)
                .and_then(|c| serde_json::to_string(c).ok());
            if let Some(ref ec) = ext_cat_opt
                && ec.authenticated
            {
                acc.tier = ec.tier.clone();
                if acc.enabled {
                    acc.status = "active".to_owned();
                }
            }
            if let Ok(saved) = insert_or_update_account(&db_g, acc, cat_json.as_deref()) {
                saved_ids.push(saved.id.clone());
                saved_flags.push((saved.id, was_updated, was_dedup));
            }
        }
    }

    state.reload_accounts_from_db();

    let synced_cat = if let Some(ref ec) = ext_cat_opt
        && ec.authenticated
    {
        for sid in &saved_ids {
            state.model_catalog.update_for_account(sid, ec.clone());
            if let Ok(g) = state.db.lock() {
                persist_account_sync_result(&g, sid, ec, None);
            }
        }
        state.account_pool.set_auth_warning(None);
        let agg = state.model_catalog.snapshot();
        state.apply_catalog(agg.clone());
        agg
    } else if skip_sync {
        state.model_catalog.snapshot()
    } else if !saved_ids.is_empty() {
        let mut last_cat = None;
        for sid in &saved_ids {
            if let Ok((cat, _)) = state.sync_account_by_id(sid).await {
                last_cat = Some(cat);
            }
        }
        if last_cat.is_some() {
            state.model_catalog.snapshot()
        } else {
            state.sync_models_now().await
        }
    } else {
        state.sync_models_now().await
    };

    let saved_accounts: Vec<Value> = state
        .db
        .lock()
        .map(|g| {
            let views = build_account_public_views(&g, &state.account_pool, &state.model_catalog);
            saved_flags
                .iter()
                .filter_map(|(sid, updated, dedup)| {
                    views.iter().find(|v| &v.id == sid).map(|v| {
                        json!({
                            "id": v.id,
                            "label": v.label,
                            "initials": v.initials,
                            "tier": v.tier,
                            "status": v.status,
                            "auth_user": v.auth_user,
                            "available_models_count": v.available_models_count,
                            "updated": updated,
                            "deduplicated": dedup,
                        })
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    for saved_view in &saved_accounts {
        let sid = saved_view.get("id").and_then(Value::as_str).unwrap_or("");
        let actual_status = saved_view
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("active");
        let label = saved_view.get("label").and_then(Value::as_str).unwrap_or(sid);
        let _ = state.sse_tx.send(json!({
            "type": "account_health_changed",
            "account_id": sid,
            "account_label": label,
            "status": actual_status,
            "reason": "cookies synced",
            "ts": crate::auth::unix_now() as i64,
        }));
    }

    if let Ok(g) = state.db.lock() {
        let _ = g.conn().execute(
            "INSERT INTO audit_events (ts, action, actor, detail) VALUES (?1, 'cookies_updated', 'admin', ?2)",
            params![
                crate::auth::unix_now() as i64,
                format!(
                    "mode={mode} saved={} pool={} tier={} models={}",
                    saved_ids.len(),
                    state.account_pool.len(),
                    synced_cat.tier,
                    synced_cat.available_models.len()
                )
            ],
        );
    }
    Json(json!({
        "ok": true,
        "accounts": state.account_pool.len(),
        "saved_ids": saved_ids,
        "saved_accounts": saved_accounts,
        "tier": synced_cat.tier,
        "available_models_count": synced_cat.available_models.len(),
        "catalog_source": synced_cat.source,
    }))
    .into_response()
}


pub(super) async fn api_agent_chat(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let configured_default = state.config_snapshot().gateway.default_model.clone();
    let default_model = state
        .model_catalog
        .snapshot()
        .best_default_model(&configured_default);
    let model = body
        .get("model")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&default_model);
    let prompt = body.get("prompt").and_then(Value::as_str).unwrap_or("");
    let account_id = body
        .get("account_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let attachments: Vec<AgentAttachmentInput> = match body.get("attachments") {
        Some(v) if !v.is_null() => match serde_json::from_value(v.clone()) {
            Ok(list) => list,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({"error": format!("invalid attachments payload: {e}")})),
                )
                    .into_response();
            }
        },
        _ => Vec::new(),
    };
    if prompt.trim().is_empty() && attachments.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "prompt or attachments required"})),
        )
            .into_response();
    }
    match run_local_agent_loop_with_attachments(&state, model, prompt, 12, account_id, attachments)
        .await
    {
        Ok(res) => Json(res).into_response(),
        Err(e) => (StatusCode::BAD_GATEWAY, Json(json!({"error": e}))).into_response(),
    }
}


pub(super) async fn api_gateway_routing_put(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    let strategy = body
        .get("routing_strategy")
        .and_then(Value::as_str)
        .unwrap_or("priority_failover")
        .trim()
        .to_owned();
    let pinned = body
        .get("pinned_account_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    if !matches!(
        strategy.as_str(),
        "priority_failover" | "round_robin" | "pinned"
    ) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "routing_strategy must be 'priority_failover', 'round_robin', or 'pinned'"
            })),
        )
            .into_response();
    }
    if strategy == "pinned" && let Some(ref pid) = pinned && state.account_pool.get_by_id(pid).is_none() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "pinned_account_id not found in pool"})),
        )
            .into_response();
    }
    {
        let mut cfg = state.config_write();
        cfg.gateway.routing_strategy = strategy.clone();
        cfg.gateway.pinned_account_id = pinned.clone();
        if let Ok(raw) = serde_json::to_string_pretty(&*cfg) {
            let _ = atomic_write_text(
                &state.base_dir.join("config.json"),
                &raw,
                false,
                true,
                NewlineMode::Lf,
                cfg.server.max_write_bytes,
            );
        }
    }
    state.apply_routing_config(&strategy, pinned.clone());
    Json(json!({
        "ok": true,
        "routing_strategy": strategy,
        "pinned_account_id": pinned,
    }))
    .into_response()
}

