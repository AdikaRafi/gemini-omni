use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use omni_core::config::OmniConfig;
use omni_core::security::{ApprovalStore, Fail2BanStore, SecretScrubber};
use omni_core::{OmniDb, ToolRegistry};
use omni_egress::EgressPolicy;
use omni_gemini::{
    AccountCatalog, AccountPool, CdpRenewalManager, GeminiWebClient, ModelCatalogStore,
    ProviderBackend, ProviderRouter, RoutingStrategy,
};
use omni_proc::ProcessSupervisor;
use omni_tools::{ApprovalWaiters, ToolExecutor};
use serde_json::{Value, json};
use tokio::sync::{Mutex as AsyncMutex, broadcast};

use crate::accounts::{
    hydrate_pool_usage_from_db, load_accounts_from_db, migrate_legacy_cookies_if_empty,
    persist_account_sync_result, persist_usage_event, update_account_cookies_in_db,
};
use crate::auth::{LoginLimiter, load_or_create_token, random_hex_token, unix_now};
use crate::tunnel::TunnelManager;

pub struct AppState {
    pub base_dir: PathBuf,
    pub config: Arc<RwLock<OmniConfig>>,
    pub db: Arc<Mutex<OmniDb>>,
    pub registry: Arc<ToolRegistry>,
    pub executor: Arc<ToolExecutor>,
    pub supervisor: Arc<ProcessSupervisor>,
    pub scrubber: Arc<SecretScrubber>,
    pub account_pool: Arc<AccountPool>,
    pub model_catalog: Arc<ModelCatalogStore>,
    pub web_client: Arc<GeminiWebClient>,
    pub router: Arc<RwLock<Arc<ProviderRouter>>>,
    pub approval_waiters: ApprovalWaiters,
    pub sse_tx: broadcast::Sender<Value>,
    pub mcp_token: RwLock<String>,
    pub admin_token: RwLock<String>,
    pub login_limiter: LoginLimiter,
    pub fail2ban: Arc<Fail2BanStore>,
    pub cdp_renewer: Arc<CdpRenewalManager>,
    pub tunnel: Arc<TunnelManager>,
}

impl AppState {
    pub fn build(base_dir: PathBuf, config: OmniConfig) -> Result<Arc<Self>, String> {
        std::fs::create_dir_all(&base_dir).map_err(|e| e.to_string())?;
        let db = Arc::new(Mutex::new(
            OmniDb::open(&base_dir.join("omni.db")).map_err(|e| e.to_string())?,
        ));

        let mcp_tok = load_or_create_token(&base_dir.join("secret-token.txt"));
        let admin_tok = load_or_create_token(&base_dir.join("admin-token.txt"));

        let scrubber = Arc::new(SecretScrubber::new(&[mcp_tok.clone(), admin_tok.clone()]));
        let registry = Arc::new(ToolRegistry::new());
        let supervisor = Arc::new(ProcessSupervisor::new(base_dir.join("logs")));
        let approval_waiters: ApprovalWaiters = Arc::new(AsyncMutex::new(HashMap::new()));
        let egress_policy = Arc::new(EgressPolicy::default());

        let (sse_tx, _) = broadcast::channel(128);
        let cfg_lock = Arc::new(RwLock::new(config.clone()));

        let mut executor = ToolExecutor::new(
            base_dir.clone(),
            Arc::clone(&cfg_lock),
            Arc::clone(&db),
            Arc::clone(&registry),
            Arc::clone(&supervisor),
            Arc::clone(&scrubber),
            egress_policy,
            Arc::clone(&approval_waiters),
        );
        let sse_clone = sse_tx.clone();
        executor.on_approval_created = Some(Arc::new(move |id, tool, args| {
            let _ = sse_clone.send(json!({
                "type": "approval_required",
                "id": id,
                "tool_name": tool,
                "args": args,
            }));
        }));

        let initial_catalog = load_persisted_catalog(&db);
        let model_catalog = Arc::new(ModelCatalogStore::new(initial_catalog));
        let (initial_accounts, per_account_catalogs) = {
            let g = db.lock().map_err(|_| "db lock".to_owned())?;
            let _ = migrate_legacy_cookies_if_empty(&g, &base_dir, &config);
            load_accounts_from_db(&g).unwrap_or_default()
        };
        model_catalog.replace_all_accounts(per_account_catalogs);
        let pool = Arc::new(AccountPool::new(initial_accounts));
        if let Ok(g) = db.lock() {
            hydrate_pool_usage_from_db(&g, &pool);
        }
        let web_client = Arc::new(
            GeminiWebClient::with_catalog(
                Arc::clone(&pool),
                Arc::clone(&model_catalog),
                config.gateway.default_model.clone(),
                config.gateway.gemini_bl.clone(),
                config.gateway.xsrf_token.clone(),
                config.gateway.request_timeout_sec,
            )
            .map_err(|e| e.to_string())?,
        );
        web_client.set_routing(
            RoutingStrategy::from_str_lossy(&config.gateway.routing_strategy),
            config.gateway.pinned_account_id.clone(),
        );
        let db_hook = Arc::clone(&db);
        let sse_hook = sse_tx.clone();
        web_client.set_usage_hook(Arc::new(move |ev| {
            let events = if let Ok(g) = db_hook.lock() {
                persist_usage_event(&g, &ev)
            } else {
                Vec::new()
            };
            for msg in events {
                let _ = sse_hook.send(msg);
            }
        }));

        let cdp_renewer = Arc::new(CdpRenewalManager::new(base_dir.join("cdp-profiles")));
        web_client.set_cdp_renewer(Arc::clone(&cdp_renewer));
        let db_cookie_hook = Arc::clone(&db);
        let sse_cookie_hook = sse_tx.clone();
        web_client.set_cookie_persist_hook(Arc::new(move |account_id, cookie_str| {
            if let Ok(g) = db_cookie_hook.lock() {
                let _ = update_account_cookies_in_db(&g, account_id, cookie_str);
            }
            let _ = sse_cookie_hook.send(json!({
                "type": "account_cdp_renewed",
                "account_id": account_id,
            }));
        }));

        let router = Arc::new(
            ProviderRouter::new(vec![ProviderBackend::GeminiWeb(Arc::clone(&web_client))])
                .map_err(|e| e.to_string())?,
        );

        let tunnel = Arc::new(TunnelManager::new(&config.tunnel, config.server.port));
        let fail2ban = Arc::new(Fail2BanStore::new());

        Ok(Arc::new(Self {
            base_dir,
            config: cfg_lock,
            db,
            registry,
            executor: Arc::new(executor),
            supervisor,
            scrubber,
            account_pool: pool,
            model_catalog,
            web_client,
            router: Arc::new(RwLock::new(router)),
            approval_waiters,
            sse_tx,
            mcp_token: RwLock::new(mcp_tok),
            admin_token: RwLock::new(admin_tok),
            login_limiter: LoginLimiter::default(),
            fail2ban,
            cdp_renewer,
            tunnel,
        }))
    }

    pub fn persist_catalog(&self, cat: &AccountCatalog) {
        if let Ok(g) = self.db.lock() {
            if let Ok(json_str) = serde_json::to_string(cat) {
                let _ = g.conn().execute(
                    "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
                    rusqlite::params!["model_catalog_json", json_str],
                );
            }
            let _ = g.conn().execute(
                "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
                rusqlite::params!["bootstrap_query_sig", &cat.query_signature],
            );
        }
    }

    pub fn apply_catalog(&self, cat: AccountCatalog) {
        self.model_catalog.update(cat.clone());
        self.persist_catalog(&cat);
        let _ = self.sse_tx.send(json!({
            "type": "models_synced",
            "tier": cat.tier,
            "count": cat.available_models.len(),
            "source": cat.source,
        }));
    }

    pub async fn sync_models_now(&self) -> AccountCatalog {
        let sessions = self.account_pool.list_sessions();
        let enabled_ids: Vec<String> = sessions
            .into_iter()
            .filter(|a| a.enabled)
            .map(|a| a.id)
            .collect();
        if enabled_ids.is_empty() {
            let cat = self.web_client.sync_account_catalog().await;
            self.apply_catalog(cat.clone());
            return cat;
        }
        for aid in enabled_ids {
            let _ = self.sync_account_by_id(&aid).await;
        }
        let agg = self.model_catalog.snapshot();
        self.apply_catalog(agg.clone());
        agg
    }

    pub async fn sync_account_by_id(
        &self,
        account_id: &str,
    ) -> Result<(AccountCatalog, Option<String>), String> {
        let prev_status = self
            .account_pool
            .get_by_id(account_id)
            .map(|a| a.status)
            .unwrap_or_default();
        let (cat, warn) = self
            .web_client
            .sync_account_catalog_for(account_id)
            .await
            .map_err(|e| e.to_string())?;
        if let Ok(g) = self.db.lock() {
            persist_account_sync_result(&g, account_id, &cat, warn.as_deref());
        }
        if !cat.authenticated {
            self.model_catalog.remove_account(account_id);
        }
        let agg = self.model_catalog.snapshot();
        self.persist_catalog(&agg);
        let new_status = if !cat.authenticated {
            "auth_error"
        } else {
            "active"
        };
        if prev_status != new_status {
            let _ = self.sse_tx.send(json!({
                "type": "account_health_changed",
                "account_id": account_id,
                "status": new_status,
                "tier": cat.tier,
                "reason": warn,
                "ts": unix_now() as i64,
            }));
        }
        let _ = self.sse_tx.send(json!({
            "type": "models_synced",
            "account_id": account_id,
            "tier": cat.tier,
            "count": cat.available_models.len(),
            "source": cat.source,
        }));
        Ok((cat, warn))
    }

    pub async fn verify_all_accounts(&self) -> Vec<Value> {
        let sessions = self.account_pool.list_sessions();
        let mut results = Vec::with_capacity(sessions.len());
        for acc in sessions {
            if !acc.enabled {
                results.push(json!({
                    "account_id": acc.id,
                    "label": acc.label,
                    "status": "disabled",
                    "skipped": true,
                }));
                continue;
            }
            match self.sync_account_by_id(&acc.id).await {
                Ok((cat, warn)) => {
                    results.push(json!({
                        "account_id": acc.id,
                        "label": acc.label,
                        "tier": cat.tier,
                        "authenticated": cat.authenticated,
                        "status": if cat.authenticated { "active" } else { "auth_error" },
                        "available_models_count": cat.available_models.len(),
                        "warning": warn,
                    }));
                }
                Err(e) => {
                    results.push(json!({
                        "account_id": acc.id,
                        "label": acc.label,
                        "authenticated": false,
                        "status": "auth_error",
                        "error": e,
                    }));
                }
            }
        }
        results
    }

    pub fn apply_routing_config(&self, strategy: &str, pinned_account_id: Option<String>) {
        self.web_client
            .set_routing(RoutingStrategy::from_str_lossy(strategy), pinned_account_id);
    }

    pub fn reload_accounts_from_db(&self) {
        if let Ok(g) = self.db.lock()
            && let Ok((sessions, catalogs)) = load_accounts_from_db(&g)
        {
            self.account_pool.replace_all(sessions);
            self.model_catalog.replace_all_accounts(catalogs);
            hydrate_pool_usage_from_db(&g, &self.account_pool);
        }
    }

    pub fn run_maintenance_compact(&self) -> (usize, usize) {
        let days = self
            .config
            .read()
            .map(|c| c.gateway.usage_retention_days)
            .unwrap_or(30)
            .clamp(1, 365);
        let now = unix_now() as i64;
        let cutoff = now - (days as i64 * 86_400);
        let ctx_cutoff = now - 86_400;
        if let Ok(mut cache) = self.executor.read_cache.lock() {
            cache.clear_and_shrink();
        }
        let (pruned_usage, compacted_rows) = if let Ok(g) = self.db.lock() {
            let deleted = g.prune_old_usage_events(cutoff).unwrap_or(0);
            let compacted = g.maintenance_compact(ctx_cutoff, 2_000).unwrap_or(0);
            (deleted, compacted)
        } else {
            (0, 0)
        };
        let _ = self.sse_tx.send(json!({
            "type": "maintenance_compacted",
            "pruned_usage": pruned_usage,
            "compacted_rows": compacted_rows,
            "ts": now,
        }));
        (pruned_usage, compacted_rows)
    }

    pub fn prune_usage_retention(&self) -> usize {
        self.run_maintenance_compact().0
    }

    pub async fn decide_approval(
        &self,
        id: &str,
        approve: bool,
        actor: &str,
    ) -> Result<bool, String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        let updated = {
            let g = self.db.lock().map_err(|_| "db lock".to_owned())?;
            ApprovalStore::decide(&g, id, approve, actor, now).map_err(|e| e.to_string())?
        };
        if let Some(tx) = self.approval_waiters.lock().await.remove(id) {
            let _ = tx.send(approve);
        }
        let _ = self.sse_tx.send(json!({
            "type": "approval_decided",
            "id": id,
            "approve": approve,
            "actor": actor,
        }));
        Ok(updated)
    }

    pub fn rotate_tokens_emergency(&self) {
        let new_mcp = random_hex_token(24);
        let new_adm = random_hex_token(24);
        let _ = std::fs::write(self.base_dir.join("secret-token.txt"), &new_mcp);
        let _ = std::fs::write(self.base_dir.join("admin-token.txt"), &new_adm);
        if let Ok(mut g) = self.mcp_token.write() {
            *g = new_mcp.clone();
        }
        if let Ok(mut g) = self.admin_token.write() {
            *g = new_adm;
        }
        self.tunnel.refresh_urls_for_token(&new_mcp, &self.base_dir);
        for job in self.supervisor.list_jobs() {
            self.supervisor.stop_job(&job.id);
        }
    }
}

fn load_persisted_catalog(db: &Arc<Mutex<OmniDb>>) -> AccountCatalog {
    let Ok(g) = db.lock() else {
        return AccountCatalog::minimal_fallback();
    };
    let raw: Option<String> = g
        .conn()
        .query_row(
            "SELECT value FROM meta WHERE key = 'model_catalog_json'",
            [],
            |r| r.get(0),
        )
        .ok();
    if let Some(s) = raw
        && let Ok(mut cat) = serde_json::from_str::<AccountCatalog>(&s)
    {
        if cat.source != "fallback" {
            cat.source = "cached".to_owned();
        }
        return cat;
    }
    let mut fb = AccountCatalog::minimal_fallback();
    if let Ok(sig) = g.conn().query_row::<String, _, _>(
        "SELECT value FROM meta WHERE key = 'bootstrap_query_sig'",
        [],
        |r| r.get(0),
    ) && !sig.trim().is_empty()
    {
        fb.query_signature = sig;
    }
    fb
}
