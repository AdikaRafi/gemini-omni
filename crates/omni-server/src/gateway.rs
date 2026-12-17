use std::convert::Infallible;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use omni_core::VERSION;
use omni_core::security::constant_time_eq;
use omni_egress::EgressPolicy;
use omni_gemini::{
    ImageInput, NonceStreamingToolParser, StreamEvent, ToolChoice, ToolDef,
    anthropic_messages_to_prompt, build_drift_recovery_prompt, detect_tool_drift,
    estimate_tokens_local, generate_tool_nonce, google_contents_to_prompt,
    messages_to_prompt_with_nonce, parse_google_function_calls, parse_nonce_tool_calls,
    resolve_image_input, strip_builtin_code_exec_tail,
};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio_stream::wrappers::ReceiverStream;
use uuid::Uuid;

use crate::state::AppState;

const MAX_BODY_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_GATEWAY_IMAGES: usize = 6;

#[derive(Deserialize, Default)]
pub struct ApiKeyQuery {
    key: Option<String>,
}

pub fn gateway_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(root_info))
        .route("/v1/models", get(list_openai_models))
        .route("/v1/chat/completions", post(chat_completions))
        .route("/v1/messages", post(anthropic_messages))
        .route("/messages", post(anthropic_messages))
        .route("/v1/messages/count_tokens", post(anthropic_count_tokens))
        .route("/messages/count_tokens", post(anthropic_count_tokens))
        .route("/v1/responses", post(responses_api))
        .route("/v1beta/models", get(list_google_models))
        .route("/v1beta/models/{model_action}", post(google_generate))
        .route("/v1/agent/run", post(agent_run))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(state)
}

fn extract_candidate_api_key(headers: &HeaderMap, q: &ApiKeyQuery) -> Option<String> {
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok())
        && let Some(tok) = auth.strip_prefix("Bearer ")
    {
        return Some(tok.trim().to_owned());
    }
    for hname in ["x-api-key", "x-goog-api-key"] {
        if let Some(val) = headers.get(hname).and_then(|v| v.to_str().ok()) {
            return Some(val.trim().to_owned());
        }
    }
    q.key.as_ref().map(|k| k.trim().to_owned())
}

fn check_api_key(state: &AppState, headers: &HeaderMap, q: &ApiKeyQuery) -> bool {
    let cfg = state.config_snapshot();
    let candidate = extract_candidate_api_key(headers, q);
    if !cfg.gateway.api_keys.is_empty() {
        return candidate
            .as_deref()
            .map(|c| {
                cfg.gateway
                    .api_keys
                    .iter()
                    .any(|k| constant_time_eq(k, c))
            })
            .unwrap_or(false);
    }
    if cfg.gateway.allow_unauthenticated_localhost {
        return true;
    }
    let mcp_tok = state.mcp_token_value();
    if mcp_tok.is_empty() {
        return false;
    }
    candidate
        .as_deref()
        .map(|c| constant_time_eq(&mcp_tok, c))
        .unwrap_or(false)
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({"error": {"message": "invalid api key"}})),
    )
        .into_response()
}

async fn upload_gateway_images(
    state: &AppState,
    images: Vec<ImageInput>,
    account_id: Option<&str>,
) -> Result<Vec<String>, Response> {
    if images.is_empty() {
        return Ok(Vec::new());
    }
    if images.len() > MAX_GATEWAY_IMAGES {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": {
                    "message": format!(
                        "too many image attachments: {} (max {})",
                        images.len(),
                        MAX_GATEWAY_IMAGES
                    )
                }
            })),
        )
            .into_response());
    }
    let policy = EgressPolicy::default();
    let mut file_refs = Vec::with_capacity(images.len());
    for img in images {
        let (bytes, mime) = resolve_image_input(&img, &policy).await.map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": {"message": format!("invalid image attachment: {e}")}})),
            )
                .into_response()
        })?;
        // bytes is moved into upload_image and dropped immediately after Scotty upload completes
        let file_ref = state
            .web_client
            .upload_image(account_id, bytes, &mime)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({"error": {"message": format!("image upload failed: {e}")}})),
                )
                    .into_response()
            })?;
        file_refs.push(file_ref);
    }
    Ok(file_refs)
}

async fn root_info(State(state): State<Arc<AppState>>) -> Json<Value> {
    let cat = state.model_catalog.snapshot();
    let models: Vec<String> = cat.available_models.into_iter().map(|m| m.id).collect();
    Json(json!({
        "status": "ok",
        "name": "gemini-omni-gateway",
        "version": VERSION,
        "account_tier": cat.tier,
        "catalog_source": cat.source,
        "models": models
    }))
}

async fn list_openai_models(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ApiKeyQuery>,
) -> Response {
    if !check_api_key(&state, &headers, &q) {
        return unauthorized();
    }
    let cat = state.model_catalog.snapshot();
    let data: Vec<Value> = cat
        .available_models
        .into_iter()
        .map(|m| {
            json!({
                "id": m.id,
                "display_name": m.display_name,
                "object": "model",
                "created": 1700000000,
                "owned_by": "google",
                "mode_label": m.mode_label,
                "supports_thinking_level": m.supports_thinking_level,
                "thinking_options": m.thinking_options,
                "description": m.description
            })
        })
        .collect();
    Json(json!({
        "object": "list",
        "account_tier": cat.tier,
        "catalog_source": cat.source,
        "data": data
    }))
    .into_response()
}

async fn list_google_models(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ApiKeyQuery>,
) -> Response {
    if !check_api_key(&state, &headers, &q) {
        return unauthorized();
    }
    let cat = state.model_catalog.snapshot();
    let models: Vec<Value> = cat
        .available_models
        .into_iter()
        .map(|m| {
            json!({
                "name": format!("models/{}", m.id),
                "displayName": m.display_name,
                "modeLabel": m.mode_label,
                "supportsThinkingLevel": m.supports_thinking_level,
                "thinkingOptions": m.thinking_options,
                "description": m.description,
                "supportedGenerationMethods": ["generateContent", "streamGenerateContent"]
            })
        })
        .collect();
    Json(json!({
        "models": models,
        "accountTier": cat.tier,
        "catalogSource": cat.source
    }))
    .into_response()
}

fn parse_openai_tool_choice(val: Option<&Value>) -> Option<ToolChoice> {
    let tc = val?;
    if let Some(s) = tc.as_str() {
        return match s {
            "none" => Some(ToolChoice::None),
            "required" | "any" => Some(ToolChoice::Required),
            "auto" => Some(ToolChoice::Auto),
            _ => None,
        };
    }
    if tc.get("type").and_then(Value::as_str) == Some("function")
        && let Some(name) = tc.pointer("/function/name").and_then(Value::as_str)
    {
        return Some(ToolChoice::Named(name.to_owned()));
    }
    None
}

async fn chat_completions(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ApiKeyQuery>,
    Json(req): Json<Value>,
) -> Response {
    if !check_api_key(&state, &headers, &q) {
        return unauthorized();
    }
    let configured_default = state.config_snapshot().gateway.default_model;
    let default_model = state
        .model_catalog
        .snapshot()
        .best_default_model(&configured_default);
    let model = req
        .get("model")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&default_model)
        .to_owned();
    let messages = req
        .get("messages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let tools: Option<Vec<ToolDef>> = req.get("tools").and_then(Value::as_array).map(|arr| {
        arr.iter()
            .filter_map(|t| {
                let fn_obj = t.get("function").unwrap_or(t);
                Some(ToolDef {
                    name: fn_obj.get("name")?.as_str()?.to_owned(),
                    description: fn_obj
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned(),
                    parameters: fn_obj
                        .get("parameters")
                        .cloned()
                        .unwrap_or_else(|| json!({})),
                })
            })
            .collect()
    });
    let tool_choice = parse_openai_tool_choice(req.get("tool_choice"));
    let tools_present = tools
        .as_ref()
        .is_some_and(|t| !t.is_empty() && !matches!(tool_choice, Some(ToolChoice::None)));
    let stream = req.get("stream").and_then(Value::as_bool).unwrap_or(false);
    let nonce = generate_tool_nonce();
    let (prompt, images) = messages_to_prompt_with_nonce(
        &messages,
        tools.as_deref(),
        tool_choice.as_ref(),
        if tools_present { Some(&nonce) } else { None },
    );
    if prompt.trim().is_empty() && images.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": {"message": "empty prompt"}})),
        )
            .into_response();
    }

    let account_id = req
        .get("account_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            headers
                .get("x-omni-account-id")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        });
    let account_id = if !images.is_empty() && account_id.is_none() {
        state.web_client.select_account_id_for_model(&model, None)
    } else {
        account_id
    };
    let file_refs = match upload_gateway_images(&state, images, account_id.as_deref()).await {
        Ok(refs) => refs,
        Err(resp) => return resp,
    };
    let router = state.router_snapshot();
    let cid = format!("chatcmpl-{}", &Uuid::new_v4().simple().to_string()[..12]);

    if stream {
        let mut upstream_rx = match router
            .stream_generate_with_files(&model, &prompt, file_refs, account_id)
            .await
        {
            Ok(rx) => rx,
            Err(e) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({"error": {"message": format!("upstream error: {e}")}})),
                )
                    .into_response();
            }
        };
        let (tx, rx) = tokio::sync::mpsc::channel::<Result<Event, Infallible>>(32);
        tokio::spawn(async move {
            let mut parser = NonceStreamingToolParser::new(&nonce);
            let mut sent_role = false;
            let mut tc_index: usize = 0;

            while let Some(ev) = upstream_rx.recv().await {
                match ev {
                    Ok(StreamEvent::Thought(th)) => {
                        if !th.trim().is_empty() {
                            let mut delta = json!({"reasoning_content": th});
                            if !sent_role {
                                delta["role"] = json!("assistant");
                                sent_role = true;
                            }
                            let chunk = json!({
                                "id": cid,
                                "object": "chat.completion.chunk",
                                "model": model,
                                "choices": [{"index": 0, "delta": delta, "finish_reason": null}]
                            });
                            if tx
                                .send(Ok(Event::default().data(chunk.to_string())))
                                .await
                                .is_err()
                            {
                                return;
                            }
                        }
                    }
                    Ok(StreamEvent::Delta(d)) => {
                        let (prose, calls) = if tools_present {
                            parser.push(&d)
                        } else {
                            (strip_builtin_code_exec_tail(&d), Vec::new())
                        };
                        if !prose.is_empty() {
                            let mut delta = json!({"content": prose});
                            if !sent_role {
                                delta["role"] = json!("assistant");
                                sent_role = true;
                            }
                            let chunk = json!({
                                "id": cid,
                                "object": "chat.completion.chunk",
                                "model": model,
                                "choices": [{"index": 0, "delta": delta, "finish_reason": null}]
                            });
                            if tx
                                .send(Ok(Event::default().data(chunk.to_string())))
                                .await
                                .is_err()
                            {
                                return;
                            }
                        }
                        if !calls.is_empty() {
                            let tc_json: Vec<Value> = calls
                                .iter()
                                .map(|tc| {
                                    let idx = tc_index;
                                    tc_index += 1;
                                    json!({
                                        "index": idx,
                                        "id": tc.id,
                                        "type": "function",
                                        "function": {
                                            "name": tc.name,
                                            "arguments": tc.arguments.to_string()
                                        }
                                    })
                                })
                                .collect();
                            let mut delta = json!({"tool_calls": tc_json});
                            if !sent_role {
                                delta["role"] = json!("assistant");
                                sent_role = true;
                            }
                            let chunk = json!({
                                "id": cid,
                                "object": "chat.completion.chunk",
                                "model": model,
                                "choices": [{"index": 0, "delta": delta, "finish_reason": null}]
                            });
                            if tx
                                .send(Ok(Event::default().data(chunk.to_string())))
                                .await
                                .is_err()
                            {
                                return;
                            }
                        }
                    }
                    Ok(StreamEvent::Done) => break,
                    Ok(_) => {}
                    Err(e) => {
                        let err_chunk = json!({"error": {"message": format!("upstream error: {e}")}});
                        let _ = tx.send(Ok(Event::default().data(err_chunk.to_string()))).await;
                        let _ = tx.send(Ok(Event::default().data("[DONE]"))).await;
                        return;
                    }
                }
            }

            let (tail_prose, tail_calls) = if tools_present {
                parser.finish()
            } else {
                (String::new(), Vec::new())
            };
            if !tail_prose.is_empty() {
                let mut delta = json!({"content": tail_prose});
                if !sent_role {
                    delta["role"] = json!("assistant");
                    sent_role = true;
                }
                let chunk = json!({
                    "id": cid,
                    "object": "chat.completion.chunk",
                    "model": model,
                    "choices": [{"index": 0, "delta": delta, "finish_reason": null}]
                });
                let _ = tx.send(Ok(Event::default().data(chunk.to_string()))).await;
            }
            if !tail_calls.is_empty() {
                let tc_json: Vec<Value> = tail_calls
                    .iter()
                    .map(|tc| {
                        let idx = tc_index;
                        tc_index += 1;
                        json!({
                            "index": idx,
                            "id": tc.id,
                            "type": "function",
                            "function": {
                                "name": tc.name,
                                "arguments": tc.arguments.to_string()
                            }
                        })
                    })
                    .collect();
                let mut delta = json!({"tool_calls": tc_json});
                if !sent_role {
                    delta["role"] = json!("assistant");
                }
                let chunk = json!({
                    "id": cid,
                    "object": "chat.completion.chunk",
                    "model": model,
                    "choices": [{"index": 0, "delta": delta, "finish_reason": null}]
                });
                let _ = tx.send(Ok(Event::default().data(chunk.to_string()))).await;
            }

            let finish = if tc_index > 0 { "tool_calls" } else { "stop" };
            let end = json!({
                "id": cid,
                "object": "chat.completion.chunk",
                "model": model,
                "choices": [{"index": 0, "delta": {}, "finish_reason": finish}]
            });
            let _ = tx.send(Ok(Event::default().data(end.to_string()))).await;
            let _ = tx.send(Ok(Event::default().data("[DONE]"))).await;
        });
        return Sse::new(ReceiverStream::new(rx))
            .keep_alive(KeepAlive::default())
            .into_response();
    }

    let mut gen_res = match router
        .generate_detailed_with_files(&model, &prompt, file_refs.clone(), account_id.clone())
        .await
    {
        Ok(res) => res,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(json!({"error": {"message": format!("upstream error: {e}")}})),
            )
                .into_response();
        }
    };

    let (mut clean_text, mut tool_calls) = if tools_present {
        parse_nonce_tool_calls(&gen_res.text, &nonce)
    } else {
        (strip_builtin_code_exec_tail(&gen_res.text), Vec::new())
    };

    if let Some(reason) = detect_tool_drift(
        &gen_res.text,
        &clean_text,
        &tool_calls,
        tools_present,
        tool_choice.as_ref(),
        if tools_present { Some(&nonce) } else { None },
    ) {
        let retry_prompt = build_drift_recovery_prompt(
            &prompt,
            reason,
            if tools_present { Some(&nonce) } else { None },
        );
        if let Ok(retry_res) = router
            .generate_detailed_with_files(&model, &retry_prompt, file_refs, account_id)
            .await
        {
            gen_res = retry_res;
            let parsed = if tools_present {
                parse_nonce_tool_calls(&gen_res.text, &nonce)
            } else {
                (strip_builtin_code_exec_tail(&gen_res.text), Vec::new())
            };
            clean_text = parsed.0;
            tool_calls = parsed.1;
        }
    }

    let finish = if tool_calls.is_empty() {
        "stop"
    } else {
        "tool_calls"
    };

    let mut msg = json!({
        "role": "assistant",
        "content": if clean_text.is_empty() { Value::Null } else { json!(clean_text) }
    });
    if let Some(th) = gen_res.thought.as_deref().filter(|s| !s.trim().is_empty()) {
        msg["reasoning_content"] = json!(th);
    }
    if !tool_calls.is_empty() {
        msg["tool_calls"] = json!(
            tool_calls
                .iter()
                .map(|tc| json!({
                    "id": tc.id,
                    "type": "function",
                    "function": {"name": tc.name, "arguments": tc.arguments.to_string()}
                }))
                .collect::<Vec<_>>()
        );
    }

    let mut resp = Json(json!({
        "id": cid,
        "object": "chat.completion",
        "model": model,
        "choices": [{"index": 0, "message": msg, "finish_reason": finish}],
    }))
    .into_response();
    if let Some(tel) = gen_res.telemetry {
        let hdr_val = format!(
            "{}|{}|{}",
            tel.resolved_mode_category.as_deref().unwrap_or("unknown"),
            tel.resolved_thinking_level.as_deref().unwrap_or("unknown"),
            tel.transport
        );
        if let Ok(hv) = axum::http::HeaderValue::from_str(&hdr_val) {
            resp.headers_mut().insert("x-omni-resolved-model", hv);
        }
    }
    resp
}

async fn anthropic_count_tokens(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ApiKeyQuery>,
    Json(req): Json<Value>,
) -> Response {
    if !check_api_key(&state, &headers, &q) {
        return unauthorized();
    }
    let input_tokens = estimate_tokens_local(&req);
    Json(json!({ "input_tokens": input_tokens })).into_response()
}

async fn anthropic_messages(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ApiKeyQuery>,
    Json(req): Json<Value>,
) -> Response {
    if !check_api_key(&state, &headers, &q) {
        return unauthorized();
    }
    let configured_default = state.config_snapshot().gateway.default_model;
    let default_model = state
        .model_catalog
        .snapshot()
        .best_default_model(&configured_default);
    let raw_model = req
        .get("model")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&default_model)
        .to_owned();

    let nonce = generate_tool_nonce();
    let payload = anthropic_messages_to_prompt(&req, Some(&nonce));
    if payload.prompt.trim().is_empty() && payload.images.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "type": "error",
                "error": {"type": "invalid_request_error", "message": "empty messages"}
            })),
        )
            .into_response();
    }

    let model = if let Some(suf) = payload.thinking_effort_suffix
        && !raw_model.contains("@think=")
        && !raw_model.ends_with(suf)
    {
        format!("{raw_model}{suf}")
    } else {
        raw_model
    };

    let stream = req.get("stream").and_then(Value::as_bool).unwrap_or(false);
    let input_tokens = estimate_tokens_local(&req);

    let account_id = req
        .get("account_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            headers
                .get("x-omni-account-id")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        });
    let account_id = if !payload.images.is_empty() && account_id.is_none() {
        state.web_client.select_account_id_for_model(&model, None)
    } else {
        account_id
    };
    let file_refs = match upload_gateway_images(&state, payload.images, account_id.as_deref()).await {
        Ok(refs) => refs,
        Err(resp) => return resp,
    };

    let router = state.router_snapshot();
    let msg_id = format!("msg_{}", &Uuid::new_v4().simple().to_string()[..20]);
    let has_tools = payload.has_tools;
    let prompt = payload.prompt;
    let tool_choice = payload.tool_choice;

    if stream {
        let mut upstream_rx = match router
            .stream_generate_with_files(&model, &prompt, file_refs, account_id)
            .await
        {
            Ok(rx) => rx,
            Err(e) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({
                        "type": "error",
                        "error": {"type": "api_error", "message": format!("upstream error: {e}")}
                    })),
                )
                    .into_response();
            }
        };

        let (tx, rx) = tokio::sync::mpsc::channel::<Result<Event, Infallible>>(32);
        tokio::spawn(async move {
            let start_ev = json!({
                "type": "message_start",
                "message": {
                    "id": msg_id,
                    "type": "message",
                    "role": "assistant",
                    "content": [],
                    "model": model,
                    "stop_reason": null,
                    "stop_sequence": null,
                    "usage": {"input_tokens": input_tokens, "output_tokens": 0}
                }
            });
            if tx
                .send(Ok(Event::default()
                    .event("message_start")
                    .data(start_ev.to_string())))
                .await
                .is_err()
            {
                return;
            }

            let mut parser = NonceStreamingToolParser::new(&nonce);
            let mut block_idx: usize = 0;
            let mut active_block: Option<&'static str> = None; // "thinking" | "text"
            let mut output_chars: usize = 0;
            let mut tool_calls_emitted: usize = 0;

            while let Some(ev) = upstream_rx.recv().await {
                match ev {
                    Ok(StreamEvent::Thought(th)) => {
                        if th.trim().is_empty() {
                            continue;
                        }
                        output_chars += th.chars().count();
                        if active_block != Some("thinking") {
                            if active_block.is_some() {
                                let stop_b = json!({"type": "content_block_stop", "index": block_idx});
                                let _ = tx
                                    .send(Ok(Event::default()
                                        .event("content_block_stop")
                                        .data(stop_b.to_string())))
                                    .await;
                                block_idx += 1;
                            }
                            let start_b = json!({
                                "type": "content_block_start",
                                "index": block_idx,
                                "content_block": {"type": "thinking", "thinking": ""}
                            });
                            if tx
                                .send(Ok(Event::default()
                                    .event("content_block_start")
                                    .data(start_b.to_string())))
                                .await
                                .is_err()
                            {
                                return;
                            }
                            active_block = Some("thinking");
                        }
                        let delta_b = json!({
                            "type": "content_block_delta",
                            "index": block_idx,
                            "delta": {"type": "thinking_delta", "thinking": th}
                        });
                        if tx
                            .send(Ok(Event::default()
                                .event("content_block_delta")
                                .data(delta_b.to_string())))
                            .await
                            .is_err()
                        {
                            return;
                        }
                    }
                    Ok(StreamEvent::Delta(d)) => {
                        let (prose, calls) = if has_tools {
                            parser.push(&d)
                        } else {
                            (strip_builtin_code_exec_tail(&d), Vec::new())
                        };
                        if !prose.is_empty() {
                            output_chars += prose.chars().count();
                            if active_block != Some("text") {
                                if active_block.is_some() {
                                    let stop_b =
                                        json!({"type": "content_block_stop", "index": block_idx});
                                    let _ = tx
                                        .send(Ok(Event::default()
                                            .event("content_block_stop")
                                            .data(stop_b.to_string())))
                                        .await;
                                    block_idx += 1;
                                }
                                let start_b = json!({
                                    "type": "content_block_start",
                                    "index": block_idx,
                                    "content_block": {"type": "text", "text": ""}
                                });
                                if tx
                                    .send(Ok(Event::default()
                                        .event("content_block_start")
                                        .data(start_b.to_string())))
                                    .await
                                    .is_err()
                                {
                                    return;
                                }
                                active_block = Some("text");
                            }
                            let delta_b = json!({
                                "type": "content_block_delta",
                                "index": block_idx,
                                "delta": {"type": "text_delta", "text": prose}
                            });
                            if tx
                                .send(Ok(Event::default()
                                    .event("content_block_delta")
                                    .data(delta_b.to_string())))
                                .await
                                .is_err()
                            {
                                return;
                            }
                        }
                        for tc in calls {
                            if active_block.is_some() {
                                let stop_b =
                                    json!({"type": "content_block_stop", "index": block_idx});
                                let _ = tx
                                    .send(Ok(Event::default()
                                        .event("content_block_stop")
                                        .data(stop_b.to_string())))
                                    .await;
                                block_idx += 1;
                                active_block = None;
                            }
                            let toolu_id =
                                format!("toolu_{}", &Uuid::new_v4().simple().to_string()[..16]);
                            let partial_json = tc.arguments.to_string();
                            output_chars += partial_json.chars().count();
                            let start_b = json!({
                                "type": "content_block_start",
                                "index": block_idx,
                                "content_block": {
                                    "type": "tool_use",
                                    "id": toolu_id,
                                    "name": tc.name,
                                    "input": {}
                                }
                            });
                            let _ = tx
                                .send(Ok(Event::default()
                                    .event("content_block_start")
                                    .data(start_b.to_string())))
                                .await;
                            let delta_b = json!({
                                "type": "content_block_delta",
                                "index": block_idx,
                                "delta": {"type": "input_json_delta", "partial_json": partial_json}
                            });
                            let _ = tx
                                .send(Ok(Event::default()
                                    .event("content_block_delta")
                                    .data(delta_b.to_string())))
                                .await;
                            let stop_b = json!({"type": "content_block_stop", "index": block_idx});
                            let _ = tx
                                .send(Ok(Event::default()
                                    .event("content_block_stop")
                                    .data(stop_b.to_string())))
                                .await;
                            block_idx += 1;
                            tool_calls_emitted += 1;
                        }
                    }
                    Ok(StreamEvent::Done) => break,
                    Ok(_) => {}
                    Err(e) => {
                        let err_ev = json!({
                            "type": "error",
                            "error": {"type": "api_error", "message": format!("upstream error: {e}")}
                        });
                        let _ = tx
                            .send(Ok(Event::default().event("error").data(err_ev.to_string())))
                            .await;
                        return;
                    }
                }
            }

            let (tail_prose, tail_calls) = if has_tools {
                parser.finish()
            } else {
                (String::new(), Vec::new())
            };
            if !tail_prose.is_empty() {
                output_chars += tail_prose.chars().count();
                if active_block != Some("text") {
                    if active_block.is_some() {
                        let stop_b = json!({"type": "content_block_stop", "index": block_idx});
                        let _ = tx
                            .send(Ok(Event::default()
                                .event("content_block_stop")
                                .data(stop_b.to_string())))
                            .await;
                        block_idx += 1;
                    }
                    let start_b = json!({
                        "type": "content_block_start",
                        "index": block_idx,
                        "content_block": {"type": "text", "text": ""}
                    });
                    let _ = tx
                        .send(Ok(Event::default()
                            .event("content_block_start")
                            .data(start_b.to_string())))
                        .await;
                    active_block = Some("text");
                }
                let delta_b = json!({
                    "type": "content_block_delta",
                    "index": block_idx,
                    "delta": {"type": "text_delta", "text": tail_prose}
                });
                let _ = tx
                    .send(Ok(Event::default()
                        .event("content_block_delta")
                        .data(delta_b.to_string())))
                    .await;
            }
            if active_block.is_some() {
                let stop_b = json!({"type": "content_block_stop", "index": block_idx});
                let _ = tx
                    .send(Ok(Event::default()
                        .event("content_block_stop")
                        .data(stop_b.to_string())))
                    .await;
                block_idx += 1;
            }
            for tc in tail_calls {
                let toolu_id = format!("toolu_{}", &Uuid::new_v4().simple().to_string()[..16]);
                let partial_json = tc.arguments.to_string();
                output_chars += partial_json.chars().count();
                let start_b = json!({
                    "type": "content_block_start",
                    "index": block_idx,
                    "content_block": {
                        "type": "tool_use",
                        "id": toolu_id,
                        "name": tc.name,
                        "input": {}
                    }
                });
                let _ = tx
                    .send(Ok(Event::default()
                        .event("content_block_start")
                        .data(start_b.to_string())))
                    .await;
                let delta_b = json!({
                    "type": "content_block_delta",
                    "index": block_idx,
                    "delta": {"type": "input_json_delta", "partial_json": partial_json}
                });
                let _ = tx
                    .send(Ok(Event::default()
                        .event("content_block_delta")
                        .data(delta_b.to_string())))
                    .await;
                let stop_b = json!({"type": "content_block_stop", "index": block_idx});
                let _ = tx
                    .send(Ok(Event::default()
                        .event("content_block_stop")
                        .data(stop_b.to_string())))
                    .await;
                block_idx += 1;
                tool_calls_emitted += 1;
            }

            let stop_reason = if tool_calls_emitted > 0 {
                "tool_use"
            } else {
                "end_turn"
            };
            let msg_delta = json!({
                "type": "message_delta",
                "delta": {"stop_reason": stop_reason, "stop_sequence": null},
                "usage": {"output_tokens": (output_chars / 4).max(1)}
            });
            let _ = tx
                .send(Ok(Event::default()
                    .event("message_delta")
                    .data(msg_delta.to_string())))
                .await;
            let msg_stop = json!({"type": "message_stop"});
            let _ = tx
                .send(Ok(Event::default()
                    .event("message_stop")
                    .data(msg_stop.to_string())))
                .await;
        });

        return Sse::new(ReceiverStream::new(rx))
            .keep_alive(KeepAlive::default())
            .into_response();
    }

    let mut gen_res = match router
        .generate_detailed_with_files(&model, &prompt, file_refs.clone(), account_id.clone())
        .await
    {
        Ok(res) => res,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(json!({
                    "type": "error",
                    "error": {"type": "api_error", "message": format!("upstream error: {e}")}
                })),
            )
                .into_response();
        }
    };

    let (mut clean_text, mut tool_calls) = if has_tools {
        parse_nonce_tool_calls(&gen_res.text, &nonce)
    } else {
        (strip_builtin_code_exec_tail(&gen_res.text), Vec::new())
    };

    if let Some(reason) = detect_tool_drift(
        &gen_res.text,
        &clean_text,
        &tool_calls,
        has_tools,
        tool_choice.as_ref(),
        if has_tools { Some(&nonce) } else { None },
    ) {
        let retry_prompt = build_drift_recovery_prompt(
            &prompt,
            reason,
            if has_tools { Some(&nonce) } else { None },
        );
        if let Ok(retry_res) = router
            .generate_detailed_with_files(&model, &retry_prompt, file_refs, account_id)
            .await
        {
            gen_res = retry_res;
            let parsed = if has_tools {
                parse_nonce_tool_calls(&gen_res.text, &nonce)
            } else {
                (strip_builtin_code_exec_tail(&gen_res.text), Vec::new())
            };
            clean_text = parsed.0;
            tool_calls = parsed.1;
        }
    }

    let mut content_blocks: Vec<Value> = Vec::new();
    let mut output_chars: usize = 0;

    if let Some(th) = gen_res.thought.as_deref().filter(|s| !s.trim().is_empty()) {
        output_chars += th.chars().count();
        content_blocks.push(json!({
            "type": "thinking",
            "thinking": th
        }));
    }
    if !clean_text.is_empty() {
        output_chars += clean_text.chars().count();
        content_blocks.push(json!({
            "type": "text",
            "text": clean_text
        }));
    }
    let has_tool_use = !tool_calls.is_empty();
    for tc in tool_calls {
        let toolu_id = format!("toolu_{}", &Uuid::new_v4().simple().to_string()[..16]);
        output_chars += tc.arguments.to_string().chars().count();
        content_blocks.push(json!({
            "type": "tool_use",
            "id": toolu_id,
            "name": tc.name,
            "input": tc.arguments
        }));
    }
    if content_blocks.is_empty() {
        content_blocks.push(json!({"type": "text", "text": ""}));
    }

    let stop_reason = if has_tool_use {
        "tool_use"
    } else {
        "end_turn"
    };

    let mut resp = Json(json!({
        "id": msg_id,
        "type": "message",
        "role": "assistant",
        "content": content_blocks,
        "model": model,
        "stop_reason": stop_reason,
        "stop_sequence": null,
        "usage": {
            "input_tokens": input_tokens,
            "output_tokens": (output_chars / 4).max(1)
        }
    }))
    .into_response();

    if let Some(tel) = gen_res.telemetry {
        let hdr_val = format!(
            "{}|{}|{}",
            tel.resolved_mode_category.as_deref().unwrap_or("unknown"),
            tel.resolved_thinking_level.as_deref().unwrap_or("unknown"),
            tel.transport
        );
        if let Ok(hv) = axum::http::HeaderValue::from_str(&hdr_val) {
            resp.headers_mut().insert("x-omni-resolved-model", hv);
        }
    }
    resp
}

async fn responses_api(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ApiKeyQuery>,
    Json(req): Json<Value>,
) -> Response {
    if !check_api_key(&state, &headers, &q) {
        return unauthorized();
    }
    let configured_default = state.config_snapshot().gateway.default_model;
    let default_model = state
        .model_catalog
        .snapshot()
        .best_default_model(&configured_default);
    let model = req
        .get("model")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&default_model)
        .to_owned();
    let prompt = req
        .get("input")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let account_id = req
        .get("account_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            headers
                .get("x-omni-account-id")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        });
    let router = state.router_snapshot();
    let text = match router
        .generate_with_telemetry_for(&model, &prompt, account_id)
        .await
    {
        Ok((t, _)) => t,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(json!({"error": {"message": format!("upstream error: {e}")}})),
            )
                .into_response();
        }
    };
    let rid = format!("resp_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let mid = format!("msg_{}", &Uuid::new_v4().simple().to_string()[..12]);
    Json(json!({
        "id": rid,
        "object": "response",
        "status": "completed",
        "model": model,
        "output": [{
            "type": "message",
            "id": mid,
            "role": "assistant",
            "status": "completed",
            "content": [{"type": "output_text", "text": text, "annotations": []}]
        }]
    }))
    .into_response()
}

async fn google_generate(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ApiKeyQuery>,
    Path(model_action): Path<String>,
    Json(req): Json<Value>,
) -> Response {
    if !check_api_key(&state, &headers, &q) {
        return unauthorized();
    }
    let configured_default = state.config_snapshot().gateway.default_model;
    let default_model = state
        .model_catalog
        .snapshot()
        .best_default_model(&configured_default);
    let model = model_action
        .split(':')
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&default_model)
        .to_owned();
    let (prompt, images) = google_contents_to_prompt(&req);
    let account_id = headers
        .get("x-omni-account-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let account_id = if !images.is_empty() && account_id.is_none() {
        state.web_client.select_account_id_for_model(&model, None)
    } else {
        account_id
    };
    let file_refs = match upload_gateway_images(&state, images, account_id.as_deref()).await {
        Ok(refs) => refs,
        Err(resp) => return resp,
    };
    let router = state.router_snapshot();
    let gen_res = match router
        .generate_detailed_with_files(&model, &prompt, file_refs, account_id)
        .await
    {
        Ok(res) => res,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(json!({"error": {"message": format!("upstream error: {e}")}})),
            )
                .into_response();
        }
    };
    let include_thoughts = req
        .pointer("/generationConfig/thinkingConfig/includeThoughts")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let stripped_text = strip_builtin_code_exec_tail(&gen_res.text);
    let (clean, fcs) = parse_google_function_calls(&stripped_text);
    let mut parts = Vec::new();
    if include_thoughts
        && let Some(th) = gen_res.thought.as_deref().filter(|s| !s.trim().is_empty())
    {
        parts.push(json!({"thought": true, "text": th}));
    }
    if !clean.is_empty() {
        parts.push(json!({"text": clean}));
    }
    for fc in fcs {
        parts.push(json!({"functionCall": {"name": fc.name, "args": fc.arguments}}));
    }
    Json(json!({
        "candidates": [{"content": {"parts": parts, "role": "model"}, "finishReason": "STOP", "index": 0}],
        "modelVersion": model
    }))
    .into_response()
}

async fn agent_run(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ApiKeyQuery>,
    Json(req): Json<Value>,
) -> Response {
    if !check_api_key(&state, &headers, &q) {
        return unauthorized();
    }
    let configured_default = state.config_snapshot().gateway.default_model;
    let default_model = state
        .model_catalog
        .snapshot()
        .best_default_model(&configured_default);
    let model = req
        .get("model")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&default_model);
    let prompt = req.get("prompt").and_then(Value::as_str).unwrap_or("");
    let max_steps = req.get("max_steps").and_then(Value::as_u64).unwrap_or(12) as usize;
    let account_id = req
        .get("account_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            headers
                .get("x-omni-account-id")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        });
    let attachments: Vec<crate::agent_loop::AgentAttachmentInput> = match req.get("attachments") {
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
    match crate::agent_loop::run_local_agent_loop_with_attachments(
        &state,
        model,
        prompt,
        max_steps,
        account_id,
        attachments,
    )
    .await
    {
        Ok(res) => Json(json!(res)).into_response(),
        Err(e) => (StatusCode::BAD_GATEWAY, Json(json!({"error": e}))).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_api_key_fail_closed_when_api_keys_empty() {
        let mut dir = std::env::temp_dir();
        dir.push(format!(
            "omni_gw_auth_{}_{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let state = AppState::build(dir.clone(), omni_core::config::OmniConfig::default()).unwrap();
        let mcp_tok = state.mcp_token_value();
        let empty_q = ApiKeyQuery { key: None };

        // Default: api_keys empty + allow_unauthenticated_localhost = false -> unauthenticated rejected
        assert!(!check_api_key(&state, &HeaderMap::new(), &empty_q));

        let mut wrong_hdr = HeaderMap::new();
        wrong_hdr.insert("authorization", "Bearer wrong-key".parse().unwrap());
        assert!(!check_api_key(&state, &wrong_hdr, &empty_q));

        // Matching secret-token (mcp_token) accepted via Bearer, x-api-key, x-goog-api-key, or ?key=
        let mut bearer_hdr = HeaderMap::new();
        bearer_hdr.insert(
            "authorization",
            format!("Bearer {mcp_tok}").parse().unwrap(),
        );
        assert!(check_api_key(&state, &bearer_hdr, &empty_q));

        let mut xapi_hdr = HeaderMap::new();
        xapi_hdr.insert("x-api-key", mcp_tok.parse().unwrap());
        assert!(check_api_key(&state, &xapi_hdr, &empty_q));

        assert!(check_api_key(
            &state,
            &HeaderMap::new(),
            &ApiKeyQuery {
                key: Some(mcp_tok.clone())
            }
        ));

        // Opt-in allow_unauthenticated_localhost = true allows empty headers
        state.config_write().gateway.allow_unauthenticated_localhost = true;
        assert!(check_api_key(&state, &HeaderMap::new(), &empty_q));

        // Explicit api_keys override fallback
        {
            let mut cfg = state.config_write();
            cfg.gateway.allow_unauthenticated_localhost = false;
            cfg.gateway.api_keys = vec!["sk-explicit-only".to_owned()];
        }
        assert!(!check_api_key(&state, &bearer_hdr, &empty_q));
        let mut exp_hdr = HeaderMap::new();
        exp_hdr.insert("authorization", "Bearer sk-explicit-only".parse().unwrap());
        assert!(check_api_key(&state, &exp_hdr, &empty_q));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
