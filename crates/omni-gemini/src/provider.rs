use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::catalog::{AccountCatalog, ModelCatalogStore, fetch_account_catalog};
use crate::cdp_renew::{CdpRenewalManager, DEFAULT_CDP_HEADLESS_TIMEOUT_SECS};
use crate::cookies::{
    AccountPool, AccountSession, PageTokens, RoutingStrategy, make_google_auth_header,
    pick_fingerprint, unix_now_secs,
};
use crate::graphql_chat::{
    DEFAULT_CHAT_SUB_SIG, ResolvedTelemetry, execute_graphql_chat_detailed, is_canned_gemini_error,
};
use crate::header_525001261::BardAppMetadata;
use crate::models::{
    mode_id_to_category_name, resolve_model_with_catalog, think_mode_to_level_name,
};
use crate::multimodal::fetch_page_tokens;
use crate::protocol::{
    ConversationCursor, GeminiError, WrbStreamParser, build_stream_generate_body,
    build_stream_generate_url,
};

const STREAM_STALL_TIMEOUT: Duration = Duration::from_secs(35);

#[derive(Debug, Clone)]
pub enum StreamEvent {
    Delta(String),
    Thought(String),
    Heartbeat,
    Cursor(ConversationCursor),
    Telemetry(ResolvedTelemetry),
    Done,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageEventRecord {
    pub ts: i64,
    pub account_id: String,
    pub account_label: String,
    pub model_id: String,
    pub thinking_level: Option<String>,
    pub status_code: u16,
    pub latency_ms: u64,
    pub chars_in: usize,
    pub chars_out: usize,
    pub error_kind: Option<String>,
    pub cooldown_until: Option<i64>,
}

pub type UsageEventHook = Arc<dyn Fn(UsageEventRecord) + Send + Sync>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationRequest {
    pub model: String,
    pub prompt: String,
    pub file_refs: Vec<String>,
    pub temporary_chats: bool,
    pub cursor: Option<ConversationCursor>,
    pub emit_heartbeats: bool,
    #[serde(default)]
    pub account_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct OpenAiCompatConfig {
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub default_model: String,
}

#[derive(Debug, Clone)]
pub struct GeminiOfficialConfig {
    pub api_key: String,
    pub base_url: String,
}

pub type CookiePersistHook = Arc<dyn Fn(&str, &str) + Send + Sync>;

pub struct GeminiWebClient {
    client: Client,
    pub pool: Arc<AccountPool>,
    pub catalog: Arc<ModelCatalogStore>,
    pub chat_sub_sig: RwLock<String>,
    pub last_telemetry: RwLock<Option<ResolvedTelemetry>>,
    pub routing: RwLock<(RoutingStrategy, Option<String>)>,
    pub usage_hook: RwLock<Option<UsageEventHook>>,
    pub cdp_renewer: RwLock<Option<Arc<CdpRenewalManager>>>,
    pub cookie_persist_hook: RwLock<Option<CookiePersistHook>>,
    pub default_model: String,
    pub default_bl: String,
    pub default_xsrf: Option<String>,
    pub retry_attempts: u32,
    pub retry_delay_sec: u64,
    pub fingerprint_jitter_ms: u64,
}

impl GeminiWebClient {
    pub fn new(
        pool: Arc<AccountPool>,
        default_model: String,
        default_bl: String,
        default_xsrf: Option<String>,
        timeout_sec: u64,
    ) -> Result<Self, GeminiError> {
        Self::with_catalog(
            pool,
            Arc::new(ModelCatalogStore::new(AccountCatalog::minimal_fallback())),
            default_model,
            default_bl,
            default_xsrf,
            timeout_sec,
        )
    }

    pub fn with_catalog(
        pool: Arc<AccountPool>,
        catalog: Arc<ModelCatalogStore>,
        default_model: String,
        default_bl: String,
        default_xsrf: Option<String>,
        timeout_sec: u64,
    ) -> Result<Self, GeminiError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(timeout_sec.max(10)))
            .pool_max_idle_per_host(2)
            .pool_idle_timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| GeminiError::Transport(e.to_string()))?;
        Ok(Self {
            client,
            pool,
            catalog,
            chat_sub_sig: RwLock::new(DEFAULT_CHAT_SUB_SIG.to_owned()),
            last_telemetry: RwLock::new(None),
            routing: RwLock::new((RoutingStrategy::PriorityFailover, None)),
            usage_hook: RwLock::new(None),
            cdp_renewer: RwLock::new(None),
            cookie_persist_hook: RwLock::new(None),
            default_model,
            default_bl,
            default_xsrf,
            retry_attempts: 3,
            retry_delay_sec: 2,
            fingerprint_jitter_ms: 0,
        })
    }

    pub fn set_routing(&self, strategy: RoutingStrategy, pinned_account_id: Option<String>) {
        if let Ok(mut g) = self.routing.write() {
            *g = (strategy, pinned_account_id);
        }
    }

    pub fn get_routing(&self) -> (RoutingStrategy, Option<String>) {
        self.routing
            .read()
            .map(|g| g.clone())
            .unwrap_or((RoutingStrategy::PriorityFailover, None))
    }

    pub fn set_usage_hook(&self, hook: UsageEventHook) {
        if let Ok(mut g) = self.usage_hook.write() {
            *g = Some(hook);
        }
    }

    pub fn set_cdp_renewer(&self, renewer: Arc<CdpRenewalManager>) {
        if let Ok(mut g) = self.cdp_renewer.write() {
            *g = Some(renewer);
        }
    }

    pub fn set_cookie_persist_hook(&self, hook: CookiePersistHook) {
        if let Ok(mut g) = self.cookie_persist_hook.write() {
            *g = Some(hook);
        }
    }

    pub fn select_account_id_for_model(
        &self,
        model: &str,
        requested_account_id: Option<&str>,
    ) -> Option<String> {
        if let Some(req_id) = requested_account_id
            && !req_id.trim().is_empty()
        {
            return Some(req_id.trim().to_owned());
        }
        let cat_snapshot = self.catalog.snapshot();
        let resolved = resolve_model_with_catalog(model, &self.default_model, Some(&cat_snapshot))
            .ok()?;
        let (strategy, pinned_id) = self.get_routing();
        let catalogs_map = self.catalog.all_account_catalogs();
        self.pool
            .acquire_for_request(
                &resolved.name,
                resolved.mode_id,
                None,
                strategy,
                pinned_id.as_deref(),
                Some(&catalogs_map),
                &[],
            )
            .map(|lease| lease.session.id.clone())
    }

    pub async fn upload_image(
        &self,
        account_id: Option<&str>,
        bytes: Vec<u8>,
        mime_type: &str,
    ) -> Result<String, GeminiError> {
        self.upload_file(account_id, bytes, mime_type, None).await
    }

    pub async fn upload_file(
        &self,
        account_id: Option<&str>,
        bytes: Vec<u8>,
        mime_type: &str,
        filename: Option<&str>,
    ) -> Result<String, GeminiError> {
        let account = account_id
            .and_then(|aid| self.pool.get_by_id(aid))
            .or_else(|| {
                self.pool
                    .list_sessions()
                    .into_iter()
                    .find(|a| a.enabled && a.status != "auth_error")
            });
        crate::multimodal::upload_file_scotty(
            &self.client,
            account.as_ref(),
            bytes,
            mime_type,
            filename,
        )
        .await
    }

    pub async fn sync_account_catalog_for(
        &self,
        account_id: &str,
    ) -> Result<(AccountCatalog, Option<String>), GeminiError> {
        let mut acc = self
            .pool
            .get_by_id(account_id)
            .ok_or_else(|| GeminiError::InvalidRequest(format!("account not found: {account_id}")))?;
        let cached_sig = self.catalog.query_signature();
        let (mut cat, mut warn) =
            fetch_account_catalog(&self.client, Some(&acc), Some(&cached_sig)).await?;
        if !cat.authenticated
            && let Some(renewer) = self.cdp_renewer.read().ok().and_then(|g| g.clone())
            && renewer.has_profile(account_id)
            && let Ok(renewed) = renewer
                .renew_headless(
                    account_id,
                    Duration::from_secs(DEFAULT_CDP_HEADLESS_TIMEOUT_SECS),
                )
                .await
        {
            self.pool.update_cookies_by_id(account_id, &renewed.cookie_str);
            if let Some(persist) = self.cookie_persist_hook.read().ok().and_then(|g| g.clone()) {
                persist(account_id, &renewed.cookie_str);
            }
            if let Some(fresh_acc) = self.pool.get_by_id(account_id)
                && let Ok((c2, w2)) =
                    fetch_account_catalog(&self.client, Some(&fresh_acc), Some(&cached_sig)).await
            {
                cat = c2;
                warn = w2;
                acc = fresh_acc;
            }
        }
        let now_epoch = unix_now_secs() as i64;
        if let Some(bl) = cat.gemini_bl.clone() {
            self.pool.update_page_tokens_by_id(
                account_id,
                &PageTokens {
                    gemini_bl: Some(bl),
                    ..Default::default()
                },
            );
        }
        self.pool.update_tier_and_sync(
            account_id,
            &cat.tier,
            cat.authenticated,
            now_epoch,
            warn.clone(),
        );
        self.catalog.update_for_account(account_id, cat.clone());
        if cat.authenticated && !acc.cookie_str.trim().is_empty() {
            let _ = self.sync_account_usage_quota_for(account_id).await;
        }
        Ok((cat, warn))
    }

    pub async fn sync_account_usage_quota_for(
        &self,
        account_id: &str,
    ) -> Result<crate::catalog::RealtimeUsageQuota, String> {
        let acc = self
            .pool
            .get_by_id(account_id)
            .ok_or_else(|| format!("account not found: {account_id}"))?;
        if acc.cookie_str.trim().is_empty() {
            return Err("account cookie is empty".to_owned());
        }
        match crate::catalog::fetch_account_usage_quota(&self.client, &acc, None).await {
            Ok(quota) => {
                self.pool.set_realtime_quota(account_id, quota.clone());
                Ok(quota)
            }
            Err(e) => {
                let short_err = match &e {
                    GeminiError::Http {
                        status: status @ (401 | 403),
                        ..
                    } => format!("HTTP {status}: Cookie expired, sync ulang"),
                    GeminiError::Http { status, .. } => format!("HTTP {status}: Gagal cek kuota"),
                    other => other.to_string().chars().take(120).collect(),
                };
                self.pool.set_realtime_quota(
                    account_id,
                    crate::catalog::RealtimeUsageQuota::from_error(short_err, unix_now_secs()),
                );
                Err(e.to_string())
            }
        }
    }

    pub async fn sync_account_catalog(&self) -> AccountCatalog {
        let selected = self.pool.select();
        let acc_id = selected.as_ref().map(|(_, a)| a.id.clone());
        let acc_ref = selected.as_ref().map(|(_, a)| a);
        let cached_sig = self.catalog.query_signature();
        match fetch_account_catalog(&self.client, acc_ref, Some(&cached_sig)).await {
            Ok((cat, warn)) => {
                self.pool.set_auth_warning(warn.clone());
                let now_epoch = unix_now_secs() as i64;
                if let Some(ref id) = acc_id {
                    if let Some(bl) = cat.gemini_bl.clone() {
                        self.pool.update_page_tokens_by_id(
                            id,
                            &PageTokens {
                                gemini_bl: Some(bl),
                                ..Default::default()
                            },
                        );
                    }
                    self.pool.update_tier_and_sync(
                        id,
                        &cat.tier,
                        cat.authenticated,
                        now_epoch,
                        warn,
                    );
                    self.catalog.update_for_account(id, cat.clone());
                } else {
                    self.catalog.update(cat.clone());
                }
                cat
            }
            Err(e) => {
                let mut cur = self.catalog.snapshot();
                cur.schema_warnings
                    .push(format!("sync_account_catalog failed: {e}"));
                self.catalog.update(cur.clone());
                cur
            }
        }
    }

    pub async fn stream_generate(
        &self,
        req: GenerationRequest,
    ) -> Result<mpsc::Receiver<Result<StreamEvent, GeminiError>>, GeminiError> {
        let cat_snapshot = self.catalog.snapshot();
        let resolved =
            resolve_model_with_catalog(&req.model, &self.default_model, Some(&cat_snapshot))
                .map_err(|e| GeminiError::InvalidRequest(e.to_string()))?;
        let (tx, rx) = mpsc::channel(64);

        let client = self.client.clone();
        let pool = Arc::clone(&self.pool);
        let catalog = Arc::clone(&self.catalog);
        let default_bl = self.default_bl.clone();
        let default_xsrf = self.default_xsrf.clone();
        let retries = self.retry_attempts.max(1);
        let retry_delay = self.retry_delay_sec;
        let jitter_ms = self.fingerprint_jitter_ms;
        let cached_sub_sig = self.chat_sub_sig.read().expect("chat_sub_sig").clone();
        let (strategy, pinned_id) = self.get_routing();
        let usage_hook = self.usage_hook.read().ok().and_then(|g| g.clone());
        let cdp_renewer = self.cdp_renewer.read().ok().and_then(|g| g.clone());
        let cookie_persist_hook = self.cookie_persist_hook.read().ok().and_then(|g| g.clone());
        let requested_model_str = req.model.clone();
        let requested_account_id = req.account_id.clone();
        let chars_in = req.prompt.chars().count();
        let thinking_label = Some(resolved.thinking_level_name.clone());

        let emit_usage = move |hook: &Option<UsageEventHook>,
                               acc: Option<&AccountSession>,
                               model_id: &str,
                               think: Option<String>,
                               status_code: u16,
                               latency_ms: u64,
                               c_in: usize,
                               c_out: usize,
                               error_kind: Option<String>,
                               cooldown_until: Option<i64>| {
            if let Some(h) = hook {
                let (aid, alabel) = match acc {
                    Some(a) => (a.id.clone(), a.label.clone()),
                    None => ("anonymous".to_owned(), "Anonymous".to_owned()),
                };
                h(UsageEventRecord {
                    ts: unix_now_secs() as i64,
                    account_id: aid,
                    account_label: alabel,
                    model_id: model_id.to_owned(),
                    thinking_level: think,
                    status_code,
                    latency_ms,
                    chars_in: c_in,
                    chars_out: c_out,
                    error_kind,
                    cooldown_until,
                });
            }
        };

        tokio::spawn(async move {
            let mut excluded_ids: Vec<String> = Vec::new();
            let mut cdp_renewed_ids: Vec<String> = Vec::new();
            let catalogs_map = catalog.all_account_catalogs();

            // Try GEMINI_WEB_GRAPHQL/executeSubscription first for authenticated text requests
            // (skipped for Pro/Neon & Ultra/Carbon where StreamGenerate 525001261-jspb handles
            // mode routing reliably without browser BotGuard canned errors, and skipped when
            // loopback StreamGenerate test upstream override is active)
            if req.file_refs.is_empty()
                && !matches!(resolved.mode_id, 3 | 8)
                && crate::protocol::loopback_upstream_override().is_none()
            {
                let gql_attempts = pool.len().clamp(1, 16);
                for _ in 0..gql_attempts {
                    let Some(lease) = pool.acquire_for_request(
                        &resolved.name,
                        resolved.mode_id,
                        requested_account_id.as_deref(),
                        strategy,
                        pinned_id.as_deref(),
                        Some(&catalogs_map),
                        &excluded_ids,
                    ) else {
                        break;
                    };
                    if lease.session.cookie_str.trim().is_empty() {
                        break;
                    }
                    let acc = lease.session.clone();
                    let acc_resolved = catalogs_map
                        .get(&acc.id)
                        .and_then(|c| {
                            resolve_model_with_catalog(&requested_model_str, &resolved.name, Some(c))
                                .ok()
                        })
                        .unwrap_or_else(|| resolved.clone());
                    let bl_for_gql = acc
                        .gemini_bl
                        .clone()
                        .unwrap_or_else(|| default_bl.clone());
                    let t0 = Instant::now();
                    match execute_graphql_chat_detailed(
                        &client,
                        &acc,
                        &req.prompt,
                        &acc_resolved,
                        req.temporary_chats,
                        req.cursor.as_ref(),
                        &bl_for_gql,
                        &cached_sub_sig,
                    )
                    .await
                    {
                        Ok(out) => {
                            let text = out.text;
                            let thought = out.thought;
                            let out_cursor = out.cursor;
                            let mut tel = out.telemetry;
                            if !is_canned_gemini_error(&text) && !text.trim().is_empty() {
                                let ms = t0.elapsed().as_millis() as u64;
                                pool.record_success(&acc.id, unix_now_secs() as i64);
                                emit_usage(
                                    &usage_hook,
                                    Some(&acc),
                                    &acc_resolved.name,
                                    thinking_label.clone(),
                                    200,
                                    ms,
                                    chars_in,
                                    text.chars().count(),
                                    None,
                                    None,
                                );
                                tel.requested_model = requested_model_str.clone();
                                let _ = tx.send(Ok(StreamEvent::Telemetry(tel))).await;
                                if let Some(th) = thought
                                    && !th.trim().is_empty()
                                {
                                    let _ = tx.send(Ok(StreamEvent::Thought(th))).await;
                                }
                                let _ = tx.send(Ok(StreamEvent::Delta(text))).await;
                                if let Some(c) = out_cursor {
                                    let _ = tx.send(Ok(StreamEvent::Cursor(c))).await;
                                }
                                let _ = tx.send(Ok(StreamEvent::Done)).await;
                                return;
                            }
                            // Fall through to StreamGenerate instead of prematurely downgrading
                            break;
                        }
                        Err(GeminiError::Http { status: 429, .. }) => {
                            let ms = t0.elapsed().as_millis() as u64;
                            let cd = pool.mark_rate_limited_adaptive(&acc.id);
                            emit_usage(
                                &usage_hook,
                                Some(&acc),
                                &resolved.name,
                                thinking_label.clone(),
                                429,
                                ms,
                                chars_in,
                                0,
                                Some("rate_limited".to_owned()),
                                cd.map(|(_, until, _)| until),
                            );
                            excluded_ids.push(acc.id.clone());
                            continue;
                        }
                        Err(GeminiError::Http {
                            status: status @ (401 | 403),
                            ..
                        }) => {
                            if !cdp_renewed_ids.contains(&acc.id)
                                && let Some(ref renewer) = cdp_renewer
                                && renewer.has_profile(&acc.id)
                            {
                                cdp_renewed_ids.push(acc.id.clone());
                                if let Ok(renewed) = renewer
                                    .renew_headless(
                                        &acc.id,
                                        Duration::from_secs(DEFAULT_CDP_HEADLESS_TIMEOUT_SECS),
                                    )
                                    .await
                                {
                                    pool.update_cookies_by_id(&acc.id, &renewed.cookie_str);
                                    if let Some(ref persist) = cookie_persist_hook {
                                        persist(&acc.id, &renewed.cookie_str);
                                    }
                                    continue;
                                }
                            }
                            let ms = t0.elapsed().as_millis() as u64;
                            pool.mark_auth_error(
                                &acc.id,
                                format!("HTTP {status} unauthorized during GraphQL chat"),
                            );
                            emit_usage(
                                &usage_hook,
                                Some(&acc),
                                &resolved.name,
                                thinking_label.clone(),
                                status,
                                ms,
                                chars_in,
                                0,
                                Some("auth_error".to_owned()),
                                None,
                            );
                            excluded_ids.push(acc.id.clone());
                            continue;
                        }
                        Err(_) => {
                            // Fall through to StreamGenerate with 525001261-jspb header
                            break;
                        }
                    }
                }
            }

            let mut last_err: Option<GeminiError> = None;
            let mut refreshed_tokens = false;
            let mut force_anonymous = false;
            let max_attempts = retries.max(pool.len().min(16) as u32).max(2);

            for attempt in 0..max_attempts {
                if jitter_ms > 0 {
                    let delay = (unix_now_secs() % jitter_ms).max(1);
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                }

                let lease_opt = if force_anonymous {
                    None
                } else {
                    pool.acquire_for_request(
                        &resolved.name,
                        resolved.mode_id,
                        requested_account_id.as_deref(),
                        strategy,
                        pinned_id.as_deref(),
                        Some(&catalogs_map),
                        &excluded_ids,
                    )
                };
                if lease_opt.is_none() && requested_account_id.is_some() {
                    last_err = Some(GeminiError::InvalidRequest(
                        "requested account unavailable, disabled, or failed".to_owned(),
                    ));
                    break;
                }
                let acc_opt = lease_opt.as_ref().map(|l| l.session.clone());
                let active_resolved = acc_opt
                    .as_ref()
                    .and_then(|a| catalogs_map.get(&a.id))
                    .and_then(|c| {
                        resolve_model_with_catalog(&requested_model_str, &resolved.name, Some(c))
                            .ok()
                    })
                    .unwrap_or_else(|| resolved.clone());
                let t0 = Instant::now();

                let bl = acc_opt
                    .as_ref()
                    .and_then(|a| a.gemini_bl.clone())
                    .unwrap_or_else(|| default_bl.clone());
                let xsrf = if force_anonymous {
                    None
                } else {
                    acc_opt
                        .as_ref()
                        .and_then(|a| a.xsrf_token.clone())
                        .or_else(|| default_xsrf.clone())
                };
                let auth_user = acc_opt
                    .as_ref()
                    .and_then(|a| a.auth_user.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty());

                let reqid = unix_now_secs() % 1_000_000;
                let url = build_stream_generate_url(auth_user, &bl, reqid);
                let body = build_stream_generate_body(
                    &req.prompt,
                    &active_resolved,
                    &req.file_refs,
                    if force_anonymous {
                        true
                    } else {
                        req.temporary_chats
                    },
                    if force_anonymous {
                        None
                    } else {
                        req.cursor.as_ref()
                    },
                    xsrf.as_deref(),
                );

                let referer = match auth_user {
                    Some(au) => format!("https://gemini.google.com/u/{au}/app"),
                    None => "https://gemini.google.com/app".to_owned(),
                };

                let jspb_hdr = BardAppMetadata {
                    mode_id: active_resolved.bard_mode_id.clone(),
                    mode_category: Some(active_resolved.mode_id),
                    thinking_level: Some(active_resolved.think_mode),
                    is_temporary_chat: if force_anonymous {
                        true
                    } else {
                        req.temporary_chats
                    },
                    gemini_bl: Some(bl.clone()),
                    mode_variant_id: active_resolved.mode_variant_id.clone(),
                    routing_variant_id: active_resolved.routing_variant_id.clone(),
                }
                .encode_525001261_jspb();

                let fp = pick_fingerprint();
                let mut builder = client
                    .post(&url)
                    .header("Content-Type", "application/x-www-form-urlencoded")
                    .header("Origin", "https://gemini.google.com")
                    .header("Referer", referer)
                    .header("X-Same-Domain", "1")
                    .header("x-goog-ext-525001261-jspb", jspb_hdr)
                    .header("User-Agent", fp.user_agent)
                    .header("Accept-Language", fp.accept_language);
                if let Some(ch) = fp.sec_ch_ua {
                    builder = builder.header("Sec-Ch-Ua", ch);
                }
                if let Some(plat) = fp.sec_ch_ua_platform {
                    builder = builder.header("Sec-Ch-Ua-Platform", plat);
                }
                if let Some(ref acc) = acc_opt {
                    if !acc.cookie_str.is_empty() {
                        builder = builder.header("Cookie", &acc.cookie_str);
                    }
                    if let Some(auth_hdr) = make_google_auth_header(
                        acc.sapisid.as_deref(),
                        acc.sapisid_1p.as_deref(),
                        acc.sapisid_3p.as_deref(),
                        unix_now_secs(),
                    ) {
                        builder = builder.header("Authorization", auth_hdr);
                    }
                    if let Some(au) = auth_user {
                        builder = builder.header("X-Goog-AuthUser", au);
                    }
                }

                match builder.body(body).send().await {
                    Ok(resp) => {
                        let status = resp.status().as_u16();
                        if status == 429
                            && let Some(ref acc) = acc_opt
                        {
                            let ms = t0.elapsed().as_millis() as u64;
                            let cd = pool.mark_rate_limited_adaptive(&acc.id);
                            emit_usage(
                                &usage_hook,
                                Some(acc),
                                &active_resolved.name,
                                thinking_label.clone(),
                                429,
                                ms,
                                chars_in,
                                0,
                                Some("rate_limited".to_owned()),
                                cd.map(|(_, until, _)| until),
                            );
                            excluded_ids.push(acc.id.clone());
                            last_err = Some(GeminiError::Http {
                                status,
                                body: "rate limited".to_owned(),
                            });
                            continue;
                        }
                        if (status == 401 || status == 403)
                            && let Some(ref acc) = acc_opt
                        {
                            if status == 401 && !refreshed_tokens {
                                refreshed_tokens = true;
                                if let Ok(tokens) =
                                    fetch_page_tokens(&client, acc_opt.as_ref()).await
                                    && (tokens.xsrf_token.is_some() || tokens.gemini_bl.is_some())
                                {
                                    pool.update_page_tokens_by_id(&acc.id, &tokens);
                                    last_err = Some(GeminiError::Http {
                                        status,
                                        body: "refreshed page tokens after 401".to_owned(),
                                    });
                                    continue;
                                }
                            }
                            if !cdp_renewed_ids.contains(&acc.id)
                                && let Some(ref renewer) = cdp_renewer
                                && renewer.has_profile(&acc.id)
                            {
                                cdp_renewed_ids.push(acc.id.clone());
                                if let Ok(renewed) = renewer
                                    .renew_headless(
                                        &acc.id,
                                        Duration::from_secs(DEFAULT_CDP_HEADLESS_TIMEOUT_SECS),
                                    )
                                    .await
                                {
                                    pool.update_cookies_by_id(&acc.id, &renewed.cookie_str);
                                    if let Some(ref persist) = cookie_persist_hook {
                                        persist(&acc.id, &renewed.cookie_str);
                                    }
                                    refreshed_tokens = false;
                                    last_err = Some(GeminiError::Http {
                                        status,
                                        body: format!(
                                            "renewed cookies via headless CDP after HTTP {status}"
                                        ),
                                    });
                                    continue;
                                }
                            }
                            let ms = t0.elapsed().as_millis() as u64;
                            pool.mark_auth_error(
                                &acc.id,
                                format!("Cookie Gemini expired atau tidak lengkap (HTTP {status})"),
                            );
                            emit_usage(
                                &usage_hook,
                                Some(acc),
                                &active_resolved.name,
                                thinking_label.clone(),
                                status,
                                ms,
                                chars_in,
                                0,
                                Some("auth_error".to_owned()),
                                None,
                            );
                            excluded_ids.push(acc.id.clone());
                            refreshed_tokens = false;
                            // Non-mutating check so RoundRobin cursor is not double-advanced
                            let has_other = pool.has_eligible_account(
                                requested_account_id.as_deref(),
                                &excluded_ids,
                            );
                            if !has_other && requested_account_id.is_none() {
                                pool.set_auth_warning(Some(
                                    "Cookie Gemini expired atau tidak lengkap (HTTP 401/403). Gateway berjalan di mode anonim (Flash/Thinking/Auto). Sync ulang cookie dari ekstensi Chrome atau jalankan `gemini-omni cdp-login` untuk mode Pro."
                                        .to_owned(),
                                ));
                                force_anonymous = true;
                            }
                            last_err = Some(GeminiError::Http {
                                status,
                                body: format!("cookie unauthorized ({status})"),
                            });
                            continue;
                        }
                        if (status == 400 || status == 405)
                            && let Some(ref acc) = acc_opt
                            && let Ok(tokens) = fetch_page_tokens(&client, acc_opt.as_ref()).await
                        {
                            pool.update_page_tokens_by_id(&acc.id, &tokens);
                            last_err = Some(GeminiError::Http {
                                status,
                                body: "refreshed page tokens".to_owned(),
                            });
                            continue;
                        }
                        if !resp.status().is_success() {
                            let ms = t0.elapsed().as_millis() as u64;
                            let err_body = resp.text().await.unwrap_or_default();
                            emit_usage(
                                &usage_hook,
                                acc_opt.as_ref(),
                                &active_resolved.name,
                                thinking_label.clone(),
                                status,
                                ms,
                                chars_in,
                                0,
                                Some(format!("http_{status}")),
                                None,
                            );
                            last_err = Some(GeminiError::Http {
                                status,
                                body: err_body.chars().take(200).collect(),
                            });
                            if attempt + 1 < max_attempts {
                                tokio::time::sleep(Duration::from_secs(retry_delay)).await;
                            }
                            continue;
                        }
                        if acc_opt.is_some() {
                            pool.set_auth_warning(None);
                        }

                        let mut parser = WrbStreamParser::new();
                        let mut chars_out: usize = 0;
                        let mut stream = resp.bytes_stream();
                        let mut hb_iv = tokio::time::interval(Duration::from_secs(2));
                        hb_iv.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                        let mut last_activity = Instant::now();

                        loop {
                            let stall_deadline =
                                tokio::time::Instant::from_std(last_activity + STREAM_STALL_TIMEOUT);
                            tokio::select! {
                                _ = tokio::time::sleep_until(stall_deadline) => {
                                    last_err = Some(GeminiError::Transport(
                                        "stream stall watchdog triggered after 35s".to_owned(),
                                    ));
                                    break;
                                }
                                _ = hb_iv.tick(), if req.emit_heartbeats => {
                                    if tx.send(Ok(StreamEvent::Heartbeat)).await.is_err() {
                                        return;
                                    }
                                }
                                item = stream.next() => {
                                    match item {
                                        Some(Ok(bytes)) => {
                                            last_activity = Instant::now();
                                            let text = String::from_utf8_lossy(&bytes);
                                            match parser.push_chunk(&text) {
                                                Ok(deltas) => {
                                                    for d in deltas {
                                                        chars_out += d.chars().count();
                                                        if tx.send(Ok(StreamEvent::Delta(d))).await.is_err() {
                                                            return;
                                                        }
                                                    }
                                                }
                                                Err(e) => {
                                                    let _ = tx.send(Err(e)).await;
                                                    return;
                                                }
                                            }
                                        }
                                        Some(Err(e)) => {
                                            last_err = Some(GeminiError::Transport(e.to_string()));
                                            break;
                                        }
                                        None => {
                                            if let Ok(tail) = parser.finish() {
                                                for d in tail {
                                                    chars_out += d.chars().count();
                                                    let _ = tx.send(Ok(StreamEvent::Delta(d))).await;
                                                }
                                            }
                                            let ms = t0.elapsed().as_millis() as u64;
                                            if let Some(ref acc) = acc_opt {
                                                pool.record_success(&acc.id, unix_now_secs() as i64);
                                            }
                                            emit_usage(
                                                &usage_hook,
                                                acc_opt.as_ref(),
                                                &active_resolved.name,
                                                thinking_label.clone(),
                                                200,
                                                ms,
                                                chars_in,
                                                chars_out,
                                                None,
                                                None,
                                            );
                                            let res_cat = parser
                                                .resolved_mode_category
                                                .map(|c| mode_id_to_category_name(c).to_owned());
                                            let res_think = parser
                                                .resolved_thinking_level
                                                .map(|t| think_mode_to_level_name(t).to_owned());
                                            let downgraded = res_cat.as_deref()
                                                != Some(active_resolved.mode_category_name.as_str())
                                                && res_cat.is_some();
                                            let tel = ResolvedTelemetry {
                                                requested_model: requested_model_str.clone(),
                                                resolved_mode_category: res_cat,
                                                resolved_thinking_level: res_think,
                                                transport: "stream_generate".to_owned(),
                                                downgraded,
                                                fallback_note: if downgraded {
                                                    Some("Dialihkan oleh server Gemini Web saat StreamGenerate.".to_owned())
                                                } else {
                                                    None
                                                },
                                            };
                                            let _ = tx.send(Ok(StreamEvent::Telemetry(tel))).await;
                                            if let Some(c) = parser.last_cursor.take() {
                                                let _ = tx.send(Ok(StreamEvent::Cursor(c))).await;
                                            }
                                            let _ = tx.send(Ok(StreamEvent::Done)).await;
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        last_err = Some(GeminiError::Transport(e.to_string()));
                    }
                }

                if attempt + 1 < retries {
                    tokio::time::sleep(Duration::from_secs(retry_delay)).await;
                }
            }

            let _ = tx
                .send(Err(last_err.unwrap_or_else(|| {
                    GeminiError::Transport("all attempts failed".to_owned())
                })))
                .await;
        });

        Ok(rx)
    }
}

pub enum ProviderBackend {
    GeminiWeb(Arc<GeminiWebClient>),
    OpenAiCompat(OpenAiCompatConfig),
    GeminiOfficialApi(GeminiOfficialConfig),
}

#[derive(Debug, Clone, Default)]
pub struct GeneratedResponse {
    pub text: String,
    pub thought: Option<String>,
    pub telemetry: Option<ResolvedTelemetry>,
}

pub struct ProviderRouter {
    client: Client,
    backends: Vec<ProviderBackend>,
}

impl ProviderRouter {
    pub fn new(backends: Vec<ProviderBackend>) -> Result<Self, GeminiError> {
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(120))
            .pool_max_idle_per_host(2)
            .pool_idle_timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| GeminiError::Transport(e.to_string()))?;
        Ok(Self { client, backends })
    }

    pub fn from_cookies_only(
        accounts: Vec<AccountSession>,
        default_model: String,
        default_bl: String,
    ) -> Result<Self, GeminiError> {
        let pool = Arc::new(AccountPool::new(accounts));
        let web = Arc::new(GeminiWebClient::new(
            pool,
            default_model,
            default_bl,
            None,
            180,
        )?);
        Self::new(vec![ProviderBackend::GeminiWeb(web)])
    }

    pub async fn generate_text_with_failover(
        &self,
        model: &str,
        prompt: &str,
    ) -> Result<String, GeminiError> {
        let (text, _) = self.generate_with_telemetry(model, prompt).await?;
        Ok(text)
    }

    pub async fn generate_with_telemetry(
        &self,
        model: &str,
        prompt: &str,
    ) -> Result<(String, Option<ResolvedTelemetry>), GeminiError> {
        self.generate_with_telemetry_for(model, prompt, None).await
    }

    pub async fn generate_with_telemetry_for(
        &self,
        model: &str,
        prompt: &str,
        account_id: Option<String>,
    ) -> Result<(String, Option<ResolvedTelemetry>), GeminiError> {
        self.generate_with_telemetry_and_files(model, prompt, Vec::new(), account_id)
            .await
    }

    pub async fn stream_generate_with_files(
        &self,
        model: &str,
        prompt: &str,
        file_refs: Vec<String>,
        account_id: Option<String>,
    ) -> Result<mpsc::Receiver<Result<StreamEvent, GeminiError>>, GeminiError> {
        let mut last_err = GeminiError::Transport("no providers configured".to_owned());
        for backend in &self.backends {
            if let ProviderBackend::GeminiWeb(web) = backend {
                let req = GenerationRequest {
                    model: model.to_owned(),
                    prompt: prompt.to_owned(),
                    file_refs: file_refs.clone(),
                    temporary_chats: false,
                    cursor: None,
                    emit_heartbeats: true,
                    account_id: account_id.clone(),
                };
                match web.stream_generate(req).await {
                    Ok(rx) => return Ok(rx),
                    Err(e) => last_err = e,
                }
            }
        }
        // Fallback for non-GeminiWeb backends: run non-streaming and emit events
        let res = self
            .generate_detailed_with_files(model, prompt, file_refs, account_id)
            .await
            .map_err(|_| last_err)?;
        let (tx, rx) = mpsc::channel(8);
        tokio::spawn(async move {
            if let Some(tel) = res.telemetry {
                let _ = tx.send(Ok(StreamEvent::Telemetry(tel))).await;
            }
            if let Some(th) = res.thought
                && !th.trim().is_empty()
            {
                let _ = tx.send(Ok(StreamEvent::Thought(th))).await;
            }
            if !res.text.is_empty() {
                let _ = tx.send(Ok(StreamEvent::Delta(res.text))).await;
            }
            let _ = tx.send(Ok(StreamEvent::Done)).await;
        });
        Ok(rx)
    }

    pub async fn generate_with_telemetry_and_files(
        &self,
        model: &str,
        prompt: &str,
        file_refs: Vec<String>,
        account_id: Option<String>,
    ) -> Result<(String, Option<ResolvedTelemetry>), GeminiError> {
        let res = self
            .generate_detailed_with_files(model, prompt, file_refs, account_id)
            .await?;
        Ok((res.text, res.telemetry))
    }

    pub async fn generate_detailed_with_files(
        &self,
        model: &str,
        prompt: &str,
        file_refs: Vec<String>,
        account_id: Option<String>,
    ) -> Result<GeneratedResponse, GeminiError> {
        let mut last_err = GeminiError::Transport("no providers configured".to_owned());
        for backend in &self.backends {
            match backend {
                ProviderBackend::GeminiWeb(web) => {
                    let req = GenerationRequest {
                        model: model.to_owned(),
                        prompt: prompt.to_owned(),
                        file_refs: file_refs.clone(),
                        temporary_chats: false,
                        cursor: None,
                        emit_heartbeats: false,
                        account_id: account_id.clone(),
                    };
                    match web.stream_generate(req).await {
                        Ok(mut rx) => {
                            let mut acc = String::new();
                            let mut thought_acc = String::new();
                            let mut tel: Option<ResolvedTelemetry> = None;
                            let mut stream_err = None;
                            while let Some(ev) = rx.recv().await {
                                match ev {
                                    Ok(StreamEvent::Delta(d)) => acc.push_str(&d),
                                    Ok(StreamEvent::Thought(th)) => {
                                        if !thought_acc.is_empty() && !thought_acc.ends_with('\n') {
                                            thought_acc.push_str("\n\n");
                                        }
                                        thought_acc.push_str(&th);
                                    }
                                    Ok(StreamEvent::Telemetry(t)) => {
                                        if let Ok(mut g) = web.last_telemetry.write() {
                                            *g = Some(t.clone());
                                        }
                                        tel = Some(t);
                                    }
                                    Ok(StreamEvent::Done) => {
                                        return Ok(GeneratedResponse {
                                            text: acc,
                                            thought: if thought_acc.trim().is_empty() {
                                                None
                                            } else {
                                                Some(thought_acc)
                                            },
                                            telemetry: tel,
                                        });
                                    }
                                    Ok(_) => {}
                                    Err(e) => {
                                        stream_err = Some(e);
                                        break;
                                    }
                                }
                            }
                            if let Some(e) = stream_err {
                                last_err = e;
                            } else if !acc.is_empty() {
                                return Ok(GeneratedResponse {
                                    text: acc,
                                    thought: if thought_acc.trim().is_empty() {
                                        None
                                    } else {
                                        Some(thought_acc)
                                    },
                                    telemetry: tel,
                                });
                            }
                        }
                        Err(e) => last_err = e,
                    }
                }
                ProviderBackend::OpenAiCompat(cfg) => {
                    let url = format!("{}/chat/completions", cfg.base_url.trim_end_matches('/'));
                    let target_model = if model.is_empty() {
                        &cfg.default_model
                    } else {
                        model
                    };
                    let body = serde_json::json!({
                        "model": target_model,
                        "messages": [{"role": "user", "content": prompt}],
                        "stream": false
                    });
                    let mut req = self.client.post(&url).json(&body);
                    if !cfg.api_key.is_empty() {
                        req = req.bearer_auth(&cfg.api_key);
                    }
                    match req.send().await {
                        Ok(resp) if resp.status().is_success() => {
                            if let Ok(json) = resp.json::<serde_json::Value>().await
                                && let Some(msg) = json.pointer("/choices/0/message")
                                && let Some(txt) = msg.get("content").and_then(|v| v.as_str())
                            {
                                let thought = msg
                                    .get("reasoning_content")
                                    .and_then(|v| v.as_str())
                                    .map(str::trim)
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_owned);
                                return Ok(GeneratedResponse {
                                    text: txt.to_owned(),
                                    thought,
                                    telemetry: None,
                                });
                            }
                        }
                        Ok(resp) => {
                            last_err = GeminiError::Http {
                                status: resp.status().as_u16(),
                                body: "openai-compat error".to_owned(),
                            };
                        }
                        Err(e) => last_err = GeminiError::Transport(e.to_string()),
                    }
                }
                ProviderBackend::GeminiOfficialApi(cfg) => {
                    let url = format!(
                        "{}/v1beta/models/{}:generateContent?key={}",
                        cfg.base_url.trim_end_matches('/'),
                        model,
                        cfg.api_key
                    );
                    let body = serde_json::json!({
                        "contents": [{"role": "user", "parts": [{"text": prompt}]}]
                    });
                    match self.client.post(&url).json(&body).send().await {
                        Ok(resp) if resp.status().is_success() => {
                            if let Ok(json) = resp.json::<serde_json::Value>().await
                                && let Some(txt) = json
                                    .pointer("/candidates/0/content/parts/0/text")
                                    .and_then(|v| v.as_str())
                            {
                                return Ok(GeneratedResponse {
                                    text: txt.to_owned(),
                                    thought: None,
                                    telemetry: None,
                                });
                            }
                        }
                        Ok(resp) => {
                            last_err = GeminiError::Http {
                                status: resp.status().as_u16(),
                                body: "gemini official api error".to_owned(),
                            };
                        }
                        Err(e) => last_err = GeminiError::Transport(e.to_string()),
                    }
                }
            }
        }
        Err(last_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn test_provider_router_failover_to_openai_compat() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            if let Ok((mut s, _)) = listener.accept().await {
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf).await;
                let payload = r#"{"choices":[{"message":{"content":"fallback-ok"}}]}"#;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    payload.len(),
                    payload
                );
                let _ = s.write_all(resp.as_bytes()).await;
            }
        });

        let router = ProviderRouter::new(vec![ProviderBackend::OpenAiCompat(OpenAiCompatConfig {
            name: "mock-ollama".to_owned(),
            base_url: format!("http://127.0.0.1:{port}/v1"),
            api_key: String::new(),
            default_model: "llama3".to_owned(),
        })])
        .unwrap();

        let out = router
            .generate_text_with_failover("llama3", "hi")
            .await
            .unwrap();
        assert_eq!(out, "fallback-ok");
    }
}
