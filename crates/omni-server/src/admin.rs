use std::convert::Infallible;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use omni_core::VERSION;
use omni_core::config::{OmniConfig, PolicyAction};
use omni_core::file_io::{NewlineMode, atomic_write_text};
use omni_core::security::{
    McpTokenScope, constant_time_eq, issue_mcp_ttl_token, parse_ttl_spec, totp,
};
use omni_gemini::{AccountSession, compute_cookie_hash, parse_viewer_status};
use omni_skills::{SkillIndex, discover_skill_roots};
use omni_tools::plugins::{
    disable_plugin, discover_plugins, enable_plugin, ensure_enabled_servers_allowed,
    redact_plugin_for_display,
};
use omni_tools::{ExternalMcpServerCfg, current_process_rss_mb, get_system_snapshot};
use rusqlite::params;
use rust_embed::Embed;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;
use uuid::Uuid;

use crate::accounts::{
    AccountPatch, build_account_public_views, build_usage_report, delete_account_in_db,
    find_existing_account_meta, format_usage_csv, insert_or_update_account, patch_account_in_db,
    persist_account_sync_result, persist_clear_cooldown,
};
use crate::agent_loop::{AgentAttachmentInput, run_local_agent_loop_with_attachments};
use crate::auth::{AdminClaims, issue_jwt, revoke_jti, unix_now, verify_jwt};
use crate::connect::{ConnectTarget, build_connect_context, render_snippet};
use crate::state::AppState;

const CHANGELOG_MD: &str = include_str!("../../../CHANGELOG.md");

#[derive(Embed)]
#[folder = "../../web"]
struct WebAssets;

const SESSION_COOKIE: &str = "gemini_admin_session";

#[derive(Deserialize, Default)]
pub struct SkillSearchQuery {
    q: Option<String>,
    limit: Option<usize>,
}

#[derive(Deserialize, Default)]
pub struct UsageQuery {
    range: Option<String>,
    account_id: Option<String>,
    status: Option<u16>,
    limit: Option<usize>,
    format: Option<String>,
    refresh: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct ConnectSnippetsQuery {
    target: Option<String>,
    show_secrets: Option<bool>,
}

pub fn admin_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(serve_index))
        .route("/static/{*path}", get(serve_static))
        .route("/health", get(admin_health))
        .route("/api/auth/info", get(auth_info))
        .route("/api/login", post(login))
        .route("/api/logout", post(logout))
        .route("/api/me", get(me))
        .route("/api/status", get(api_status))
        .route("/api/system", get(api_system))
        .route("/api/changelog", get(api_changelog))
        .route("/api/events", get(api_events))
        .route("/api/config", get(api_config_get).put(api_config_put))
        .route("/api/tools", get(api_tools_get))
        .route("/api/tools/policy", put(api_tools_policy_put))
        .route("/api/mcp/exposure-mode", put(api_mcp_exposure_mode_put))
        .route("/api/approvals", get(api_approvals_get))
        .route("/api/approvals/{id}", post(api_approval_decide))
        .route("/api/undo", get(api_undo_get))
        .route("/api/undo/{id}", post(api_undo_restore))
        .route("/api/jobs", get(api_jobs_get))
        .route("/api/jobs/{id}/stop", post(api_job_stop))
        .route("/api/memory", get(api_memory_get).put(api_memory_put))
        .route("/api/agent-rules", get(api_rules_get).put(api_rules_put))
        .route("/api/mcp-servers", get(api_mcp_list).post(api_mcp_add))
        .route("/api/mcp-servers/{id}", delete(api_mcp_delete))
        .route("/api/logs/audit", get(api_audit_logs))
        .route("/api/control/emergency", post(api_emergency))
        .route("/api/control/maintenance", post(api_control_maintenance))
        .route("/api/gateway/status", get(api_gateway_status))
        .route("/api/gateway/routing", put(api_gateway_routing_put))
        .route("/api/gateway/models/sync", post(api_gateway_models_sync))
        .route("/api/gateway/cookies", post(api_gateway_cookies))
        .route("/api/accounts", get(api_accounts_list).post(api_accounts_create))
        .route("/api/accounts/verify-all", post(api_accounts_verify_all))
        .route(
            "/api/accounts/{id}",
            patch(api_accounts_patch).delete(api_accounts_delete),
        )
        .route("/api/accounts/{id}/sync", post(api_accounts_sync))
        .route(
            "/api/accounts/{id}/clear-cooldown",
            post(api_accounts_clear_cooldown),
        )
        .route("/api/usage", get(api_usage_get))
        .route("/api/usage/export", get(api_usage_export))
        .route("/api/skills/sync", post(api_skills_sync))
        .route("/api/skills/search", get(api_skills_search))
        .route("/api/skills/{name}", get(api_skills_load))
        .route(
            "/api/agent/chat",
            post(api_agent_chat).layer(DefaultBodyLimit::max(32 * 1024 * 1024)),
        )
        .route("/api/tunnel/status", get(api_tunnel_status))
        .route("/api/tunnel/start", post(api_tunnel_start))
        .route("/api/tunnel/stop", post(api_tunnel_stop))
        .route("/api/plugins", get(api_plugins_list))
        .route("/api/plugins/sync", post(api_plugins_sync))
        .route("/api/plugins/{id}/enable", post(api_plugin_enable))
        .route("/api/plugins/{id}/disable", post(api_plugin_disable))
        .route("/api/connect/snippets", get(api_connect_snippets))
        .route("/api/security/mcp-token", post(api_security_mcp_token))
        .route("/api/security/status", get(api_security_status))
        .route(
            "/api/security/fail2ban/unban",
            post(api_security_fail2ban_unban),
        )
        .with_state(state)
}

fn with_security_headers(mut resp: Response) -> Response {
    let h = resp.headers_mut();
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    resp
}

fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in raw.split(';') {
        if let Some((k, v)) = part.trim().split_once('=')
            && k.trim() == name
        {
            return Some(v.trim().to_owned());
        }
    }
    None
}

enum AuthResult {
    TokenAuthed,
    CookieAuthed(AdminClaims),
}

fn authorize(
    state: &AppState,
    headers: &HeaderMap,
    require_csrf: bool,
) -> Result<AuthResult, Response> {
    let admin_tok = state.admin_token.read().expect("admin_token").clone();

    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        && let Some(tok) = auth.strip_prefix("Bearer ")
        && constant_time_eq(&admin_tok, tok.trim())
    {
        return Ok(AuthResult::TokenAuthed);
    }
    if let Some(xtok) = headers.get("x-admin-token").and_then(|v| v.to_str().ok())
        && constant_time_eq(&admin_tok, xtok.trim())
    {
        return Ok(AuthResult::TokenAuthed);
    }

    if let Some(cookie_jwt) = extract_cookie(headers, SESSION_COOKIE)
        && let Some(claims) = verify_jwt(&cookie_jwt, &admin_tok, &state.db)
    {
        if require_csrf {
            let csrf = headers
                .get("x-csrf-token")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            if !constant_time_eq(&claims.csrf, csrf.trim()) {
                return Err(with_security_headers(
                    (
                        StatusCode::FORBIDDEN,
                        Json(json!({"error": "missing or invalid X-CSRF-Token"})),
                    )
                        .into_response(),
                ));
            }
        }
        return Ok(AuthResult::CookieAuthed(claims));
    }

    Err(with_security_headers(
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": "unauthorized"})),
        )
            .into_response(),
    ))
}

async fn serve_index() -> Response {
    match WebAssets::get("index.html") {
        Some(f) => with_security_headers(
            (
                [
                    (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                    (header::CACHE_CONTROL, "no-cache, must-revalidate"),
                ],
                f.data.into_owned(),
            )
                .into_response(),
        ),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn serve_static(Path(path): Path<String>) -> Response {
    let clean = path.trim_start_matches('/');
    match WebAssets::get(clean) {
        Some(f) => {
            let mime = mime_guess::from_path(clean).first_or_octet_stream();
            with_security_headers(
                (
                    [
                        (header::CONTENT_TYPE, mime.as_ref().to_owned()),
                        (header::CACHE_CONTROL, "no-cache, must-revalidate".to_owned()),
                    ],
                    f.data.into_owned(),
                )
                    .into_response(),
            )
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn admin_health() -> Json<Value> {
    Json(json!({"status": "ok", "version": VERSION, "host": "127.0.0.1"}))
}

async fn auth_info(State(state): State<Arc<AppState>>) -> Json<Value> {
    let totp_enabled = state.config.read().expect("cfg").admin.totp;
    Json(json!({"totp_enabled": totp_enabled}))
}

async fn login(State(state): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    let ip = "127.0.0.1";
    if state.login_limiter.is_locked(ip) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({"error": "too many failed logins; try again in 5m"})),
        )
            .into_response();
    }

    let supplied = body
        .get("token")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let admin_tok = state.admin_token.read().expect("admin_token").clone();
    if !constant_time_eq(&admin_tok, supplied) {
        state.login_limiter.record_fail(ip);
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": "invalid admin token"})),
        )
            .into_response();
    }

    let cfg = state.config.read().expect("cfg").clone();
    if cfg.admin.totp {
        let totp_file = state.base_dir.join("admin-totp.txt");
        if let Ok(sec) = std::fs::read_to_string(totp_file) {
            let code = body.get("totp").and_then(Value::as_str).unwrap_or("");
            let now = crate::auth::unix_now();
            if !totp::verify_at(sec.trim(), code, now, 1) {
                state.login_limiter.record_fail(ip);
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"error": "invalid TOTP code"})),
                )
                    .into_response();
            }
        }
    }

    state.login_limiter.clear(ip);
    let (jwt, claims) = issue_jwt(&admin_tok, cfg.admin.session_minutes * 60);
    let cookie = format!("{SESSION_COOKIE}={jwt}; HttpOnly; SameSite=Strict; Path=/");

    let mut resp = Json(json!({"ok": true, "csrf_token": claims.csrf})).into_response();
    resp.headers_mut()
        .insert(header::SET_COOKIE, HeaderValue::from_str(&cookie).unwrap());
    with_security_headers(resp)
}

async fn logout(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let auth = match authorize(&state, &headers, true) {
        Ok(a) => a,
        Err(r) => return r,
    };
    if let AuthResult::CookieAuthed(claims) = auth {
        revoke_jti(&state.db, &claims.jti);
    }
    let clear = format!("{SESSION_COOKIE}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0");
    let mut resp = Json(json!({"ok": true})).into_response();
    resp.headers_mut()
        .insert(header::SET_COOKIE, HeaderValue::from_str(&clear).unwrap());
    with_security_headers(resp)
}

async fn me(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    match authorize(&state, &headers, false) {
        Ok(AuthResult::CookieAuthed(c)) => {
            Json(json!({"authenticated": true, "csrf_token": c.csrf})).into_response()
        }
        Ok(AuthResult::TokenAuthed) => {
            Json(json!({"authenticated": true, "csrf_token": ""})).into_response()
        }
        Err(r) => r,
    }
}

async fn api_status(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let skills_indexed = state
        .db
        .lock()
        .ok()
        .and_then(|g| {
            g.conn()
                .query_row("SELECT count(*) FROM skills_meta", [], |r| {
                    r.get::<_, i64>(0)
                })
                .ok()
        })
        .unwrap_or(0);
    Json(json!({
        "version": VERSION,
        "skills_indexed": skills_indexed,
        "accounts": state.account_pool.len(),
        "jobs_count": state.supervisor.list_jobs().len(),
        "tunnel": state.tunnel.status(),
    }))
    .into_response()
}

async fn api_system(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    Json(get_system_snapshot()).into_response()
}

async fn api_changelog(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    Json(json!({
        "version": VERSION,
        "changelog": CHANGELOG_MD,
    }))
    .into_response()
}

async fn api_events(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let rx = state.sse_tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|res| match res {
        Ok(v) => Some(Ok::<Event, Infallible>(
            Event::default().data(v.to_string()),
        )),
        Err(_) => None,
    });
    Sse::new(stream)
        .keep_alive(KeepAlive::default())
        .into_response()
}

async fn api_config_get(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let cfg = state.config.read().expect("cfg").clone();
    Json(cfg).into_response()
}

async fn api_config_put(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(new_cfg): Json<OmniConfig>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    if let Err(e) = new_cfg.validate() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": e.to_string()})),
        )
            .into_response();
    }
    let raw = serde_json::to_string_pretty(&new_cfg).unwrap();
    let _ = atomic_write_text(
        &state.base_dir.join("config.json"),
        &raw,
        false,
        true,
        NewlineMode::Lf,
        10 * 1024 * 1024,
    );
    let strat = new_cfg.gateway.routing_strategy.clone();
    let pinned = new_cfg.gateway.pinned_account_id.clone();
    *state.config.write().expect("cfg") = new_cfg;
    state.apply_routing_config(&strat, pinned);
    Json(json!({"ok": true})).into_response()
}

async fn api_tools_get(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let cfg = state.config.read().expect("cfg").clone();
    let tools: Vec<Value> = state
        .registry
        .list_all()
        .into_iter()
        .map(|t| {
            let pol = state.registry.effective_policy(&t.name, &cfg);
            json!({
                "name": t.name,
                "category": t.category,
                "risk_tier": t.risk_tier,
                "source": t.source,
                "policy": pol,
            })
        })
        .collect();
    Json(json!({
        "tools": tools,
        "mcp_exposure_mode": cfg.server.mcp_exposure_mode,
        "meta_tools_count": omni_tools::meta_tool_specs().len(),
    }))
    .into_response()
}

async fn api_mcp_exposure_mode_put(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let mode = body
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if !matches!(mode.as_str(), "compact" | "curated" | "full") {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "mode must be 'compact', 'curated', or 'full'"})),
        )
            .into_response();
    }
    let (raw, visible_count) = {
        let mut cfg = state.config.write().expect("cfg");
        cfg.server.mcp_exposure_mode = mode.clone();
        let visible = state
            .registry
            .list_all()
            .into_iter()
            .filter(|t| state.registry.effective_policy(&t.name, &cfg) != PolicyAction::Deny)
            .count();
        let exposed = match mode.as_str() {
            "compact" => omni_tools::meta_tool_specs().len(),
            "curated" => omni_tools::meta_tool_specs().len() + 15.min(visible),
            _ => omni_tools::meta_tool_specs().len() + visible,
        };
        (serde_json::to_string_pretty(&*cfg).unwrap(), exposed)
    };
    let _ = atomic_write_text(
        &state.base_dir.join("config.json"),
        &raw,
        false,
        true,
        NewlineMode::Lf,
        10 * 1024 * 1024,
    );
    Json(json!({
        "ok": true,
        "mcp_exposure_mode": mode,
        "tools_exposed_mcp": visible_count,
    }))
    .into_response()
}

async fn api_tools_policy_put(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let name = body.get("name").and_then(Value::as_str).unwrap_or("");
    if state.registry.get(name).is_none() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": format!("unknown tool '{name}'")})),
        )
            .into_response();
    }
    let Ok(pol) =
        serde_json::from_value::<PolicyAction>(body.get("policy").cloned().unwrap_or(Value::Null))
    else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid policy"})),
        )
            .into_response();
    };
    let raw = {
        let mut cfg = state.config.write().expect("cfg");
        cfg.security.tool_policy.insert(name.to_owned(), pol);
        serde_json::to_string_pretty(&*cfg).unwrap()
    };
    let _ = atomic_write_text(
        &state.base_dir.join("config.json"),
        &raw,
        false,
        true,
        NewlineMode::Lf,
        10 * 1024 * 1024,
    );
    Json(json!({"ok": true})).into_response()
}

async fn api_approvals_get(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let list: Vec<Value> = state
        .db
        .lock()
        .ok()
        .and_then(|g| {
            let mut stmt = g
                .conn()
                .prepare("SELECT id, tool_name, args_json, status, created_at FROM approvals ORDER BY created_at DESC LIMIT 50")
                .ok()?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(json!({
                        "id": r.get::<_, String>(0)?,
                        "tool_name": r.get::<_, String>(1)?,
                        "args_json": r.get::<_, String>(2)?,
                        "status": r.get::<_, String>(3)?,
                        "created_at": r.get::<_, i64>(4)?,
                    }))
                })
                .ok()?;
            Some(rows.flatten().collect())
        })
        .unwrap_or_default();
    Json(json!({"approvals": list})).into_response()
}

async fn api_approval_decide(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let approve = body
        .get("approve")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    match state.decide_approval(&id, approve, "admin").await {
        Ok(ok) => Json(json!({"ok": ok})).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_undo_get(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let snaps = state.executor.undo.list(&state.db);
    Json(json!({"snapshots": snaps})).into_response()
}

async fn api_undo_restore(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    match state.executor.undo.restore(&state.db, &id) {
        Ok(msg) => Json(json!({"ok": true, "message": msg})).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_jobs_get(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    Json(json!({"jobs": state.supervisor.list_jobs()})).into_response()
}

async fn api_job_stop(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    Json(json!({"ok": state.supervisor.stop_job(&id)})).into_response()
}

async fn api_memory_get(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let content = std::fs::read_to_string(state.base_dir.join("memory.md")).unwrap_or_default();
    Json(json!({"content": content})).into_response()
}

async fn api_memory_put(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let content = body.get("content").and_then(Value::as_str).unwrap_or("");
    if let Some(reason) = state.scrubber.detect_secret_reason(content) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": format!("blocked secret in memory.md: {reason}")})),
        )
            .into_response();
    }
    let _ = atomic_write_text(
        &state.base_dir.join("memory.md"),
        content,
        false,
        true,
        NewlineMode::Preserve,
        10 * 1024 * 1024,
    );
    Json(json!({"ok": true})).into_response()
}

async fn api_rules_get(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let content =
        std::fs::read_to_string(state.base_dir.join("AGENT_RULES.md")).unwrap_or_default();
    Json(json!({"content": content})).into_response()
}

async fn api_rules_put(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let content = body.get("content").and_then(Value::as_str).unwrap_or("");
    let _ = atomic_write_text(
        &state.base_dir.join("AGENT_RULES.md"),
        content,
        false,
        true,
        NewlineMode::Preserve,
        10 * 1024 * 1024,
    );
    Json(json!({"ok": true})).into_response()
}

async fn api_mcp_list(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    Json(json!({"servers": state.executor.mcp_hub.load_servers()})).into_response()
}

async fn api_mcp_add(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(entry): Json<ExternalMcpServerCfg>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let entry_enabled = entry.enabled;
    let cfg = state.config.read().expect("cfg").clone();
    let mut servers = state.executor.mcp_hub.load_servers();
    servers.retain(|s| s.id != entry.id);
    servers.push(entry);
    if let Err(e) = state.executor.mcp_hub.save_servers(&servers, &cfg) {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": e}))).into_response();
    }
    state.executor.mcp_hub.sync_registry(&state.registry).await;
    if entry_enabled {
        let mut live = state.config.write().expect("cfg");
        ensure_enabled_servers_allowed(&state.base_dir, &mut live, &servers);
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_mcp_delete(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let cfg = state.config.read().expect("cfg").clone();
    let mut servers = state.executor.mcp_hub.load_servers();
    servers.retain(|s| s.id != id);
    let _ = state.executor.mcp_hub.save_servers(&servers, &cfg);
    state.executor.mcp_hub.close_server(&id).await;
    state.registry.set_external_enabled(&id, false);
    Json(json!({"ok": true})).into_response()
}

async fn api_audit_logs(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let events: Vec<Value> = state
        .db
        .lock()
        .ok()
        .and_then(|g| {
            let mut stmt = g
                .conn()
                .prepare(
                    "SELECT ts, action, actor, detail FROM audit_events ORDER BY id DESC LIMIT 100",
                )
                .ok()?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(json!({
                        "ts": r.get::<_, i64>(0)?,
                        "action": r.get::<_, String>(1)?,
                        "actor": r.get::<_, String>(2)?,
                        "detail": r.get::<_, String>(3)?,
                    }))
                })
                .ok()?;
            Some(rows.flatten().collect())
        })
        .unwrap_or_default();
    Json(json!({"events": events})).into_response()
}

async fn api_emergency(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    state.rotate_tokens_emergency();
    Json(json!({"ok": true, "message": "Tokens rotated and all active jobs stopped."}))
        .into_response()
}

async fn api_control_maintenance(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    let (pruned_usage, compacted_rows) = state.run_maintenance_compact();
    let daemon_rss_mb = current_process_rss_mb();
    Json(json!({
        "ok": true,
        "pruned_usage": pruned_usage,
        "compacted_rows": compacted_rows,
        "daemon_rss_mb": daemon_rss_mb,
    }))
    .into_response()
}

async fn api_gateway_status(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let cfg = state.config.read().expect("cfg").clone();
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

async fn api_gateway_models_sync(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    let cfg = state.config.read().expect("cfg").clone();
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

async fn api_gateway_cookies(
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
        let c = state.config.read().expect("cfg");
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

async fn api_skills_sync(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from);
    let extra_roots: Vec<std::path::PathBuf> = state
        .config
        .read()
        .expect("cfg")
        .skills
        .extra_roots
        .iter()
        .map(std::path::PathBuf::from)
        .collect();
    let roots = discover_skill_roots(&state.base_dir, home.as_deref(), &extra_roots);
    let res = state
        .db
        .lock()
        .map_err(|_| "db lock".to_owned())
        .and_then(|g| SkillIndex::sync(&g, &roots).map_err(|e| e.to_string()));
    match res {
        Ok(stats) => Json(stats).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_skills_search(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<SkillSearchQuery>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let query = q.q.unwrap_or_default();
    let limit = q.limit.unwrap_or(10).min(50);
    let res = state
        .db
        .lock()
        .map_err(|_| "db lock".to_owned())
        .and_then(|g| SkillIndex::search(&g, &query, limit).map_err(|e| e.to_string()));
    match res {
        Ok(hits) => Json(json!({"hits": hits})).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_skills_load(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let max_bytes = state.config.read().expect("cfg").skills.max_skill_bytes;
    let res = state
        .db
        .lock()
        .map_err(|_| "db lock".to_owned())
        .and_then(|g| SkillIndex::load(&g, &name, max_bytes).map_err(|e| e.to_string()));
    match res {
        Ok(skill) => Json(skill).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_agent_chat(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let configured_default = state.config.read().expect("cfg").gateway.default_model.clone();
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

fn home_dir_opt() -> Option<std::path::PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
}

async fn api_tunnel_status(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    Json(state.tunnel.status()).into_response()
}

async fn api_tunnel_start(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Option<Json<Value>>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let mut cfg = state.config.read().expect("cfg").clone();
    if let Some(Json(v)) = body {
        if let Some(m) = v.get("mode").and_then(Value::as_str) {
            cfg.tunnel.mode = m.to_owned();
        }
        if let Some(e) = v.get("expose").and_then(Value::as_str) {
            cfg.tunnel.expose = e.to_owned();
        }
        if let Some(p) = v.get("https_port").and_then(Value::as_u64) {
            cfg.tunnel.https_port = p as u16;
        }
        if let Some(f) = v.get("force_overwrite").and_then(Value::as_bool) {
            cfg.tunnel.force_overwrite = f;
        }
    }
    cfg.tunnel.target_port = cfg.server.port;
    if let Err(e) = cfg.validate() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": e.to_string()})),
        )
            .into_response();
    }
    let raw = serde_json::to_string_pretty(&cfg).unwrap();
    let _ = atomic_write_text(
        &state.base_dir.join("config.json"),
        &raw,
        false,
        true,
        NewlineMode::Lf,
        cfg.server.max_write_bytes,
    );
    *state.config.write().expect("cfg") = cfg.clone();

    let mcp_tok = state.mcp_token.read().expect("mcp_token").clone();
    let st = state
        .tunnel
        .start(&cfg.tunnel, cfg.server.port, &mcp_tok, &state.base_dir)
        .await;
    Json(st).into_response()
}

async fn api_tunnel_stop(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let st = state.tunnel.stop(true).await;
    Json(st).into_response()
}

async fn api_plugins_list(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let cfg = state.config.read().expect("cfg").clone();
    let servers = state.executor.mcp_hub.load_servers();
    let list: Vec<_> = discover_plugins(home_dir_opt().as_deref(), &servers, &state.registry, &cfg)
        .into_iter()
        .map(|p| redact_plugin_for_display(&p))
        .collect();
    Json(json!({"plugins": list})).into_response()
}

async fn api_plugin_enable(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    body: Option<Json<Value>>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let pol_str = body
        .as_ref()
        .and_then(|Json(v)| v.get("policy").and_then(Value::as_str))
        .unwrap_or("allow");
    let policy = match pol_str {
        "ask" => PolicyAction::Ask,
        "deny" => PolicyAction::Deny,
        _ => PolicyAction::Allow,
    };

    let mut work_cfg = state.config.read().expect("cfg").clone();
    let home = home_dir_opt();
    let res = enable_plugin(
        &id,
        policy,
        home.as_deref(),
        &state.base_dir,
        &mut work_cfg,
        &state.executor.mcp_hub,
        &state.registry,
    )
    .await;
    match res {
        Ok(r) => {
            let servers_now = state.executor.mcp_hub.load_servers();
            let extra_roots: Vec<std::path::PathBuf> = {
                let mut live = state.config.write().expect("cfg");
                let pol_key = format!("{}__*", r.id);
                if let Some(&p) = work_cfg.security.tool_policy.get(&pol_key) {
                    live.security.tool_policy.insert(pol_key, p);
                }
                for sd in &work_cfg.skills.extra_roots {
                    if !live.skills.extra_roots.contains(sd) {
                        live.skills.extra_roots.push(sd.clone());
                    }
                }
                for rd in &work_cfg.skills.enabled_plugin_rules {
                    if !live.skills.enabled_plugin_rules.contains(rd) {
                        live.skills.enabled_plugin_rules.push(rd.clone());
                    }
                }
                ensure_enabled_servers_allowed(&state.base_dir, &mut live, &servers_now);
                if let Ok(raw) = serde_json::to_string_pretty(&*live) {
                    let _ = atomic_write_text(
                        &state.base_dir.join("config.json"),
                        &raw,
                        false,
                        true,
                        NewlineMode::Lf,
                        live.server.max_write_bytes,
                    );
                }
                live.skills.extra_roots.iter().map(std::path::PathBuf::from).collect()
            };
            if r.skills_added {
                let roots = discover_skill_roots(&state.base_dir, home.as_deref(), &extra_roots);
                if let Ok(g) = state.db.lock() {
                    let _ = SkillIndex::sync(&g, &roots);
                }
            }
            Json(r).into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_plugin_disable(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    let mut cfg = state.config.read().expect("cfg").clone();
    let home = home_dir_opt();
    match disable_plugin(
        &id,
        home.as_deref(),
        &state.base_dir,
        &mut cfg,
        &state.executor.mcp_hub,
        &state.registry,
    )
    .await
    {
        Ok(()) => {
            *state.config.write().expect("cfg") = cfg;
            Json(json!({"ok": true, "id": id, "enabled": false})).into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_plugins_sync(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }
    state.executor.mcp_hub.sync_registry(&state.registry).await;
    let servers = state.executor.mcp_hub.load_servers();
    let extra_roots: Vec<std::path::PathBuf> = {
        let mut live = state.config.write().expect("cfg");
        ensure_enabled_servers_allowed(&state.base_dir, &mut live, &servers);
        live.skills
            .extra_roots
            .iter()
            .map(std::path::PathBuf::from)
            .collect()
    };
    let home = home_dir_opt();
    let roots = discover_skill_roots(&state.base_dir, home.as_deref(), &extra_roots);
    if let Ok(g) = state.db.lock() {
        let _ = SkillIndex::sync(&g, &roots);
    }
    Json(json!({"ok": true})).into_response()
}

async fn api_accounts_list(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let cfg = state.config.read().expect("cfg").clone();
    let views = match state.db.lock() {
        Ok(g) => build_account_public_views(&g, &state.account_pool, &state.model_catalog),
        Err(_) => Vec::new(),
    };
    Json(json!({
        "accounts": views,
        "total": views.len(),
        "routing_strategy": cfg.gateway.routing_strategy,
        "pinned_account_id": cfg.gateway.pinned_account_id,
    }))
    .into_response()
}

async fn api_accounts_create(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    let raw = body
        .get("raw")
        .or_else(|| body.get("cookie"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| body.to_string());
    let auth_user = body
        .get("auth_user")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let label = body
        .get("label")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(64).collect::<String>());
    let priority = body
        .get("priority")
        .and_then(Value::as_i64)
        .map(|v| (v as i32).clamp(1, 9999));
    let soft_h = body
        .get("soft_limit_hourly")
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let soft_d = body
        .get("soft_limit_daily")
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let auto_sw = body
        .get("auto_switch_soft")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let max_conc = body
        .get("max_concurrency")
        .and_then(Value::as_u64)
        .map(|v| (v as usize).clamp(1, 16))
        .unwrap_or_else(|| {
            state
                .config
                .read()
                .map(|c| c.gateway.default_max_concurrency.max(1))
                .unwrap_or(2)
        });
    let skip_sync = body
        .get("skip_sync")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut parsed = AccountSession::from_json_or_raw(&raw, auth_user);
    if parsed.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "no valid cookie entries parsed"})),
        )
            .into_response();
    }

    let existing_count = state.account_pool.len();
    let mut created_ids = Vec::with_capacity(parsed.len());
    {
        let Ok(db_g) = state.db.lock() else {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "db lock error"})),
            )
                .into_response();
        };
        for (i, acc) in parsed.iter_mut().enumerate() {
            let hash = if acc.cookie_hash.is_empty() {
                compute_cookie_hash(&acc.cookie_str, acc.auth_user.as_deref())
            } else {
                acc.cookie_hash.clone()
            };
            acc.cookie_hash = hash.clone();
            if let Ok(Some((meta, _))) = find_existing_account_meta(&db_g, None, &hash) {
                acc.id = meta.id;
                acc.label = if i == 0 && let Some(ref l) = label {
                    l.clone()
                } else {
                    meta.label
                };
                acc.enabled = meta.enabled;
                acc.priority = priority.unwrap_or(meta.priority);
                acc.max_concurrency = body
                    .get("max_concurrency")
                    .and_then(Value::as_u64)
                    .map(|v| (v as usize).clamp(1, 16))
                    .unwrap_or(meta.max_concurrency);
                acc.soft_limit_hourly = body
                    .get("soft_limit_hourly")
                    .and_then(Value::as_u64)
                    .map(|v| v as u32)
                    .unwrap_or(meta.soft_limit_hourly);
                acc.soft_limit_daily = body
                    .get("soft_limit_daily")
                    .and_then(Value::as_u64)
                    .map(|v| v as u32)
                    .unwrap_or(meta.soft_limit_daily);
                acc.auto_switch_soft = body
                    .get("auto_switch_soft")
                    .and_then(Value::as_bool)
                    .unwrap_or(meta.auto_switch_soft);
                acc.tier = meta.tier;
                acc.status = if acc.enabled {
                    "active".to_owned()
                } else {
                    "disabled".to_owned()
                };
            } else {
                acc.id = format!("acc-{}", &Uuid::new_v4().simple().to_string()[..12]);
                acc.label = if i == 0 && let Some(ref l) = label {
                    l.clone()
                } else {
                    format!("Account {}", existing_count + i + 1)
                };
                acc.priority = priority.unwrap_or(((existing_count + i + 1) as i32) * 10);
                acc.max_concurrency = max_conc;
                acc.soft_limit_hourly = soft_h;
                acc.soft_limit_daily = soft_d;
                acc.auto_switch_soft = auto_sw;
            }
            match insert_or_update_account(&db_g, acc, None) {
                Ok(saved) => created_ids.push(saved.id),
                Err(e) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({"error": e})),
                    )
                        .into_response();
                }
            }
        }
        let _ = db_g.conn().execute(
            "INSERT INTO audit_events (ts, action, actor, detail) VALUES (?1, 'account_added', 'admin', ?2)",
            params![
                crate::auth::unix_now() as i64,
                format!("created={}", created_ids.len())
            ],
        );
    }

    state.reload_accounts_from_db();
    if !skip_sync {
        for id in &created_ids {
            let _ = state.sync_account_by_id(id).await;
        }
    }

    let views = state
        .db
        .lock()
        .map(|g| build_account_public_views(&g, &state.account_pool, &state.model_catalog))
        .unwrap_or_default();
    let created: Vec<_> = views
        .iter()
        .filter(|v| created_ids.contains(&v.id))
        .cloned()
        .collect();
    Json(json!({
        "ok": true,
        "created_ids": created_ids,
        "created": created,
        "total": views.len(),
    }))
    .into_response()
}

async fn api_accounts_patch(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(patch_req): Json<AccountPatch>,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    let updated = match state.db.lock() {
        Ok(g) => match patch_account_in_db(&g, &id, &patch_req) {
            Ok(u) => u,
            Err(e) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error": e})),
                )
                    .into_response();
            }
        },
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "db lock error"})),
            )
                .into_response();
        }
    };
    if !updated {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "account not found"})),
        )
            .into_response();
    }
    state.reload_accounts_from_db();
    let view = state.db.lock().ok().and_then(|g| {
        build_account_public_views(&g, &state.account_pool, &state.model_catalog)
            .into_iter()
            .find(|v| v.id == id)
    });
    Json(json!({"ok": true, "account": view})).into_response()
}

async fn api_accounts_delete(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    let deleted = match state.db.lock() {
        Ok(g) => match delete_account_in_db(&g, &id) {
            Ok(d) => {
                if d {
                    let _ = g.conn().execute(
                        "INSERT INTO audit_events (ts, action, actor, detail) VALUES (?1, 'account_deleted', 'admin', ?2)",
                        params![crate::auth::unix_now() as i64, format!("id={id}")],
                    );
                }
                d
            }
            Err(e) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error": e})),
                )
                    .into_response();
            }
        },
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "db lock error"})),
            )
                .into_response();
        }
    };
    if !deleted {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "account not found"})),
        )
            .into_response();
    }
    state.account_pool.remove_account(&id);
    state.model_catalog.remove_account(&id);
    // Clear pinned_account_id if deleted
    {
        let mut cfg = state.config.write().expect("cfg");
        if cfg.gateway.pinned_account_id.as_deref() == Some(id.as_str()) {
            cfg.gateway.pinned_account_id = None;
            let strat = cfg.gateway.routing_strategy.clone();
            state.apply_routing_config(&strat, None);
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
    }
    Json(json!({"ok": true, "deleted_id": id})).into_response()
}

async fn api_accounts_sync(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    match state.sync_account_by_id(&id).await {
        Ok((cat, warn)) => Json(json!({
            "ok": true,
            "account_id": id,
            "tier": cat.tier,
            "authenticated": cat.authenticated,
            "available_models_count": cat.available_models.len(),
            "warning": warn,
        }))
        .into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_accounts_clear_cooldown(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    if !state.account_pool.clear_cooldown(&id) {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "account not found"})),
        )
            .into_response();
    }
    if let Ok(g) = state.db.lock() {
        persist_clear_cooldown(&g, &id);
    }
    let _ = state.sse_tx.send(json!({
        "type": "account_health_changed",
        "account_id": id,
        "status": "active",
        "reason": "cooldown cleared manually",
        "ts": crate::auth::unix_now() as i64,
    }));
    Json(json!({"ok": true, "account_id": id})).into_response()
}

async fn api_accounts_verify_all(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    let has_token =
        headers.get("x-admin-token").is_some() || headers.get(header::AUTHORIZATION).is_some();
    if let Err(r) = authorize(&state, &headers, !has_token) {
        return r;
    }
    let results = state.verify_all_accounts().await;
    Json(json!({
        "ok": true,
        "checked": results.len(),
        "results": results,
    }))
    .into_response()
}

async fn api_gateway_routing_put(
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
        let mut cfg = state.config.write().expect("cfg");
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

async fn api_usage_get(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<UsageQuery>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let now_secs = crate::auth::unix_now();
    let force_refresh = matches!(
        q.refresh.as_deref().map(str::trim),
        Some("1" | "true" | "yes")
    );
    let stale_ids: Vec<String> = state
        .account_pool
        .list_sessions()
        .into_iter()
        .filter(|a| {
            if !a.enabled || a.status == "disabled" || a.cookie_str.trim().is_empty() {
                return false;
            }
            if let Some(ref af) = q.account_id
                && !af.is_empty()
                && a.id != *af
            {
                return false;
            }
            if force_refresh {
                return true;
            }
            match state.account_pool.get_realtime_quota(&a.id) {
                Some(rq) => rq.is_stale(now_secs),
                None => true,
            }
        })
        .map(|a| a.id)
        .collect();
    for aid in stale_ids {
        let _ = state.web_client.sync_account_usage_quota_for(&aid).await;
    }
    let report = match state.db.lock() {
        Ok(g) => build_usage_report(
            &g,
            &state.account_pool,
            q.range.as_deref(),
            q.account_id.as_deref(),
            q.status,
            q.limit.unwrap_or(100),
        ),
        Err(_) => Err("db lock error".to_owned()),
    };
    match report {
        Ok(rep) => Json(rep).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e})),
        )
            .into_response(),
    }
}

async fn api_usage_export(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<UsageQuery>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }
    let fmt = q
        .format
        .as_deref()
        .unwrap_or("json")
        .trim()
        .to_ascii_lowercase();
    let report = match state.db.lock() {
        Ok(g) => build_usage_report(
            &g,
            &state.account_pool,
            q.range.as_deref(),
            q.account_id.as_deref(),
            q.status,
            q.limit.unwrap_or(500),
        ),
        Err(_) => Err("db lock error".to_owned()),
    };
    match report {
        Ok(rep) => {
            if fmt == "csv" {
                let csv = format_usage_csv(&rep);
                let mut resp = (StatusCode::OK, csv).into_response();
                resp.headers_mut().insert(
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("text/csv; charset=utf-8"),
                );
                resp.headers_mut().insert(
                    header::CONTENT_DISPOSITION,
                    HeaderValue::from_static("attachment; filename=\"gemini-omni-usage.csv\""),
                );
                with_security_headers(resp)
            } else {
                let mut resp = Json(rep).into_response();
                resp.headers_mut().insert(
                    header::CONTENT_DISPOSITION,
                    HeaderValue::from_static("attachment; filename=\"gemini-omni-usage.json\""),
                );
                with_security_headers(resp)
            }
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e})),
        )
            .into_response(),
    }
}

async fn api_connect_snippets(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ConnectSnippetsQuery>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }

    let targets: Vec<ConnectTarget> = match q.target.as_deref().map(str::trim) {
        None | Some("") | Some("all") => ConnectTarget::all().to_vec(),
        Some(raw) => match ConnectTarget::parse_str(raw) {
            Ok(t) => vec![t],
            Err(e) => {
                return (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response();
            }
        },
    };

    let cfg = state.config.read().expect("cfg").clone();
    let catalog = state.model_catalog.snapshot();
    let mcp_tok = state.mcp_token.read().expect("mcp_tok").clone();
    let tunnel_status = state.tunnel.status();
    let show_secrets = q.show_secrets.unwrap_or(false);

    let ctx = build_connect_context(
        &cfg,
        Some(&catalog),
        &mcp_tok,
        tunnel_status.public_url.as_deref(),
        show_secrets,
    );
    let home = home_dir_opt();
    let snippets: Vec<_> = targets
        .into_iter()
        .map(|t| render_snippet(t, &ctx, home.as_deref()))
        .collect();

    with_security_headers(
        Json(json!({
            "context": ctx,
            "snippets": snippets,
        }))
        .into_response(),
    )
}

async fn api_security_mcp_token(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Option<Json<Value>>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }

    let payload = body.map(|Json(v)| v).unwrap_or_else(|| json!({}));
    let ttl_raw = payload
        .get("ttl")
        .and_then(Value::as_str)
        .unwrap_or("30m");
    let scope_raw = payload
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or("full");
    let ip = payload
        .get("ip")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let ttl_secs = match parse_ttl_spec(ttl_raw) {
        Ok(v) => v,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response();
        }
    };
    let scope = match McpTokenScope::parse_str(scope_raw) {
        Ok(s) => s,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response();
        }
    };

    let master_secret = state.mcp_token.read().expect("mcp_tok").clone();
    let token = match issue_mcp_ttl_token(&master_secret, ttl_secs, scope, ip.clone()) {
        Ok(t) => t,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string() })),
            )
                .into_response();
        }
    };

    let now = unix_now();
    let expires_at = now.saturating_add(ttl_secs);
    let _ = state.db.lock().map(|g| {
        g.conn().execute(
            "INSERT INTO audit_log (ts, actor, action, target, status, details_json)
             VALUES (?1, 'admin', 'security.mcp_token.issue', ?2, 'ok', ?3)",
            params![
                now as i64,
                scope.as_str(),
                json!({ "ttl_secs": ttl_secs, "ip": ip, "expires_at": expires_at }).to_string(),
            ],
        )
    });

    with_security_headers(
        Json(json!({
            "token": token,
            "ttl_secs": ttl_secs,
            "scope": scope.as_str(),
            "ip": ip,
            "expires_at": expires_at,
        }))
        .into_response(),
    )
}

async fn api_security_status(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    if let Err(r) = authorize(&state, &headers, false) {
        return r;
    }

    let cfg = state.config.read().expect("cfg").clone();
    let entries = state.fail2ban.list_entries();
    let banned_count = entries.iter().filter(|e| e.banned).count();
    let tracked_count = state.fail2ban.tracked_count();
    let tunnel = state.tunnel.status();

    let cdp_profiles: Vec<Value> = state
        .account_pool
        .list_sessions()
        .into_iter()
        .map(|acc| {
            let has_profile = state.cdp_renewer.has_profile(&acc.id);
            let in_cooldown = state.cdp_renewer.is_in_cooldown(&acc.id);
            json!({
                "account_id": acc.id,
                "label": acc.label,
                "has_profile": has_profile,
                "in_cooldown": in_cooldown,
            })
        })
        .collect();

    with_security_headers(
        Json(json!({
            "fail2ban": {
                "tracked_count": tracked_count,
                "banned_count": banned_count,
                "entries": entries,
            },
            "tunnel": tunnel,
            "mcp_hardening": {
                "exposure_mode": cfg.server.mcp_exposure_mode,
                "always_allow_hints": cfg.server.mcp_always_allow_hints,
                "allow_legacy_query_master_token": cfg.server.mcp_allow_legacy_query_master_token,
                "allowed_origins": cfg.server.mcp_allowed_origins,
                "tunnel_idle_timeout_minutes": cfg.tunnel.tunnel_idle_timeout_minutes,
            },
            "cdp_profiles": cdp_profiles,
        }))
        .into_response(),
    )
}

async fn api_security_fail2ban_unban(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = authorize(&state, &headers, true) {
        return r;
    }

    let clear_all = body
        .get("clear_all")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let removed = if clear_all {
        state.fail2ban.clear_all()
    } else if let Some(ip) = body
        .get("ip")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        usize::from(state.fail2ban.clear_ip(ip))
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "provide 'ip' or 'clear_all': true" })),
        )
            .into_response();
    };

    with_security_headers(
        Json(json!({
            "ok": true,
            "removed": removed,
            "remaining": state.fail2ban.tracked_count(),
        }))
        .into_response(),
    )
}
