use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rand::Rng;
use sha1::{Digest, Sha1};

pub use crate::types::{AccountCatalog, PageTokens};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutingStrategy {
    PriorityFailover,
    RoundRobin,
    Pinned,
}

impl RoutingStrategy {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "round_robin" => Self::RoundRobin,
            "pinned" => Self::Pinned,
            _ => Self::PriorityFailover,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PriorityFailover => "priority_failover",
            Self::RoundRobin => "round_robin",
            Self::Pinned => "pinned",
        }
    }
}

pub fn compute_cookie_hash(cookie_str: &str, auth_user: Option<&str>) -> String {
    let mut hasher = Sha1::new();
    hasher.update(cookie_str.trim().as_bytes());
    hasher.update(b"\nauth_user=");
    hasher.update(auth_user.unwrap_or("0").trim().as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(40);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn compute_initials(label: &str) -> String {
    let words: Vec<&str> = label
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if words.len() >= 2 {
        let a = words[0].chars().next().unwrap_or('A');
        let b = words[1].chars().next().unwrap_or('1');
        return format!("{}{}", a.to_ascii_uppercase(), b.to_ascii_uppercase());
    }
    let single: String = label
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(2)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if single.is_empty() {
        "AC".to_owned()
    } else {
        single
    }
}

// PageTokens moved to crate::types

#[derive(Debug, Clone)]
pub struct AccountSession {
    pub id: String,
    pub label: String,
    pub cookie_str: String,
    pub cookie_hash: String,
    pub sapisid: Option<String>,
    pub sapisid_1p: Option<String>,
    pub sapisid_3p: Option<String>,
    pub auth_user: Option<String>,
    pub xsrf_token: Option<String>,
    pub gemini_bl: Option<String>,
    pub push_id: Option<String>,
    pub pctx: Option<String>,
    pub tier: String,
    pub status: String,
    pub enabled: bool,
    pub priority: i32,
    pub max_concurrency: usize,
    pub soft_limit_hourly: u32,
    pub soft_limit_daily: u32,
    pub auto_switch_soft: bool,
    pub consecutive_429: u32,
    pub cooldown_until_epoch: Option<i64>,
    pub last_synced_at: Option<i64>,
    pub last_health_check_at: Option<i64>,
    pub last_error: Option<String>,
    pub tokens_fetched_at: Option<Instant>,
    pub cooldown_until: Option<Instant>,
}

pub fn sanitize_gemini_cookie_str(cookie_str: &str) -> String {
    cookie_str
        .split(';')
        .map(str::trim)
        .filter(|part| {
            let Some((name, val)) = part.split_once('=') else {
                return false;
            };
            let n = name.trim();
            if n.is_empty() || val.trim().is_empty() {
                return false;
            }
            !matches!(
                n.to_ascii_uppercase().as_str(),
                "LSID" | "COMPASS" | "__HOST-1PLSID" | "__HOST-3PLSID"
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

impl AccountSession {
    pub fn from_cookie_str(cookie_str: &str, auth_user: Option<String>) -> Self {
        let trimmed = sanitize_gemini_cookie_str(cookie_str);
        let sapisid = extract_sapisid(&trimmed);
        let sapisid_1p = extract_cookie_value(&trimmed, "__Secure-1PAPISID");
        let sapisid_3p = extract_cookie_value(&trimmed, "__Secure-3PAPISID");
        let cookie_hash = compute_cookie_hash(&trimmed, auth_user.as_deref());
        let short_id = format!("acc-{}", &cookie_hash[..12]);
        Self {
            id: short_id,
            label: "Default Account".to_owned(),
            cookie_str: trimmed,
            cookie_hash,
            sapisid,
            sapisid_1p,
            sapisid_3p,
            auth_user,
            xsrf_token: None,
            gemini_bl: None,
            push_id: None,
            pctx: None,
            tier: "unknown".to_owned(),
            status: "active".to_owned(),
            enabled: true,
            priority: 100,
            max_concurrency: 2,
            soft_limit_hourly: 0,
            soft_limit_daily: 0,
            auto_switch_soft: true,
            consecutive_429: 0,
            cooldown_until_epoch: None,
            last_synced_at: None,
            last_health_check_at: None,
            last_error: None,
            tokens_fetched_at: None,
            cooldown_until: None,
        }
    }

    pub fn from_json_or_raw(raw: &str, auth_user: Option<String>) -> Vec<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Vec::new();
        }
        if trimmed.starts_with('{')
            && let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed)
        {
            let cookie = val
                .get("cookie")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let sapisid = val
                .get("sapisid")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .or_else(|| extract_sapisid(cookie));
            let au = val
                .get("auth_user")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .or(auth_user);
            let mut acc = Self::from_cookie_str(cookie, au);
            acc.sapisid = sapisid;
            acc.xsrf_token = val
                .get("xsrf_token")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty());
            acc.gemini_bl = val
                .get("gemini_bl")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty());
            return vec![acc];
        }

        trimmed
            .split('|')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|c| Self::from_cookie_str(c, auth_user.clone()))
            .collect()
    }
}

pub fn extract_cookie_value(cookie_str: &str, name: &str) -> Option<String> {
    for part in cookie_str.split(';') {
        let p = part.trim();
        if let Some((k, v)) = p.split_once('=')
            && k.trim() == name
        {
            let val = v.trim();
            if !val.is_empty() {
                return Some(val.to_owned());
            }
        }
    }
    None
}

pub fn extract_sapisid(cookie_str: &str) -> Option<String> {
    extract_cookie_value(cookie_str, "SAPISID")
}

pub fn extract_sapisid_variants(
    cookie_str: &str,
) -> (Option<String>, Option<String>, Option<String>) {
    (
        extract_cookie_value(cookie_str, "SAPISID"),
        extract_cookie_value(cookie_str, "__Secure-1PAPISID"),
        extract_cookie_value(cookie_str, "__Secure-3PAPISID"),
    )
}

fn make_origin_hash(scheme: &str, secret: &str, unix_secs: u64) -> String {
    let mut hasher = Sha1::new();
    hasher.update(format!("{unix_secs} {secret} https://gemini.google.com").as_bytes());
    let digest = hasher.finalize();
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    format!("{scheme} {unix_secs}_{hex}")
}

pub fn make_sapisidhash(sapisid: &str, unix_secs: u64) -> String {
    make_origin_hash("SAPISIDHASH", sapisid, unix_secs)
}

pub fn make_google_auth_header(
    sapisid: Option<&str>,
    sapisid_1p: Option<&str>,
    sapisid_3p: Option<&str>,
    unix_secs: u64,
) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(s) = sapisid.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(make_origin_hash("SAPISIDHASH", s, unix_secs));
    }
    if let Some(s) = sapisid_1p.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(make_origin_hash("SAPISID1PHASH", s, unix_secs));
    }
    if let Some(s) = sapisid_3p.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(make_origin_hash("SAPISID3PHASH", s, unix_secs));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

pub fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub struct AccountLease {
    pool: Arc<AccountPool>,
    pub idx: usize,
    pub session: AccountSession,
}

impl Drop for AccountLease {
    fn drop(&mut self) {
        self.pool.release_in_flight(&self.session.id);
    }
}

pub struct AccountPool {
    accounts: Mutex<Vec<AccountSession>>,
    cursor: Mutex<usize>,
    last_auth_warning: Mutex<Option<String>>,
    in_flight: Mutex<HashMap<String, usize>>,
    usage_24h: Mutex<HashMap<String, VecDeque<i64>>>,
    realtime_quotas: Mutex<HashMap<String, crate::catalog::RealtimeUsageQuota>>,
}

const ADAPTIVE_COOLDOWN_SECS: &[u64] = &[120, 300, 900, 1800];
const MAX_USAGE_RING_PER_ACCOUNT: usize = 5000;
const REALTIME_QUOTA_ROUTING_MAX_AGE_SECS: u64 = 1800;

fn tier_allows_mode(tier: &str, model_id: &str, mode_id: i64) -> bool {
    let t = tier.trim().to_ascii_lowercase();
    if t.is_empty() || t == "unknown" || t == "anonymous" {
        return true;
    }
    let m = model_id.split('@').next().unwrap_or(model_id).to_ascii_lowercase();
    if mode_id == 8 || m.contains("carbon") {
        return t == "ultra";
    }
    if mode_id == 3 || m.contains("neon") || m.contains("3.1-pro") {
        return matches!(t.as_str(), "pro" | "ultra");
    }
    if mode_id == 1 || m.contains("hydrogen") || m.contains("flash") {
        return matches!(t.as_str(), "plus" | "pro" | "ultra");
    }
    true
}

fn catalog_allows_model(cat: &AccountCatalog, model_id: &str, mode_id: i64) -> bool {
    if !cat.authenticated {
        return mode_id == 4 || model_id.starts_with("gemini-auto");
    }
    let base = model_id.split('@').next().unwrap_or(model_id);
    if cat
        .locked_models
        .iter()
        .any(|m| m.id.eq_ignore_ascii_case(base) || (mode_id > 0 && m.mode_id == mode_id))
    {
        return false;
    }
    if cat
        .available_models
        .iter()
        .any(|m| !m.locked && (m.id.eq_ignore_ascii_case(base) || (mode_id > 0 && m.mode_id == mode_id)))
    {
        return true;
    }
    tier_allows_mode(&cat.tier, model_id, mode_id)
}

impl AccountPool {
    pub fn new(accounts: Vec<AccountSession>) -> Self {
        Self {
            accounts: Mutex::new(accounts),
            cursor: Mutex::new(0),
            last_auth_warning: Mutex::new(None),
            in_flight: Mutex::new(HashMap::new()),
            usage_24h: Mutex::new(HashMap::new()),
            realtime_quotas: Mutex::new(HashMap::new()),
        }
    }

    pub fn set_auth_warning(&self, msg: Option<String>) {
        if let Ok(mut guard) = self.last_auth_warning.lock() {
            *guard = msg;
        }
    }

    pub fn auth_warning(&self) -> Option<String> {
        self.last_auth_warning.lock().ok().and_then(|g| g.clone())
    }

    pub fn len(&self) -> usize {
        self.accounts.lock().map(|g| g.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn list_sessions(&self) -> Vec<AccountSession> {
        self.accounts.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn get_by_id(&self, account_id: &str) -> Option<AccountSession> {
        self.accounts
            .lock()
            .ok()?
            .iter()
            .find(|a| a.id == account_id)
            .cloned()
    }

    pub fn upsert_account(&self, acc: AccountSession) {
        if let Ok(mut guard) = self.accounts.lock() {
            if let Some(existing) = guard.iter_mut().find(|a| a.id == acc.id) {
                *existing = acc;
            } else {
                guard.push(acc);
            }
        }
    }

    pub fn remove_account(&self, account_id: &str) -> bool {
        let removed = if let Ok(mut guard) = self.accounts.lock() {
            let before = guard.len();
            guard.retain(|a| a.id != account_id);
            guard.len() < before
        } else {
            false
        };
        if removed {
            if let Ok(mut inf) = self.in_flight.lock() {
                inf.remove(account_id);
            }
            if let Ok(mut u) = self.usage_24h.lock() {
                u.remove(account_id);
            }
        }
        removed
    }

    pub fn in_flight_count(&self, account_id: &str) -> usize {
        self.in_flight
            .lock()
            .ok()
            .and_then(|m| m.get(account_id).copied())
            .unwrap_or(0)
    }

    fn acquire_in_flight(&self, account_id: &str) {
        if let Ok(mut m) = self.in_flight.lock() {
            *m.entry(account_id.to_owned()).or_insert(0) += 1;
        }
    }

    fn release_in_flight(&self, account_id: &str) {
        if let Ok(mut m) = self.in_flight.lock()
            && let Some(c) = m.get_mut(account_id)
        {
            if *c <= 1 {
                m.remove(account_id);
            } else {
                *c -= 1;
            }
        }
    }

    pub fn hydrate_usage_timestamps(&self, account_id: &str, timestamps: Vec<i64>) {
        if let Ok(mut map) = self.usage_24h.lock() {
            let now = unix_now_secs() as i64;
            let cutoff = now - 86_400;
            let mut q: VecDeque<i64> = timestamps.into_iter().filter(|&t| t >= cutoff).collect();
            while q.len() > MAX_USAGE_RING_PER_ACCOUNT {
                q.pop_front();
            }
            map.insert(account_id.to_owned(), q);
        }
    }

    pub fn record_usage_timestamp(&self, account_id: &str, ts: i64) {
        if let Ok(mut map) = self.usage_24h.lock() {
            let q = map.entry(account_id.to_owned()).or_default();
            let cutoff = ts - 86_400;
            while let Some(&front) = q.front() {
                if front < cutoff {
                    q.pop_front();
                } else {
                    break;
                }
            }
            if q.len() >= MAX_USAGE_RING_PER_ACCOUNT {
                q.pop_front();
            }
            q.push_back(ts);
        }
    }

    pub fn set_realtime_quota(&self, account_id: &str, quota: crate::catalog::RealtimeUsageQuota) {
        if let Ok(mut map) = self.realtime_quotas.lock() {
            map.insert(account_id.to_owned(), quota);
        }
    }

    pub fn get_realtime_quota(&self, account_id: &str) -> Option<crate::catalog::RealtimeUsageQuota> {
        self.realtime_quotas
            .lock()
            .ok()
            .and_then(|map| map.get(account_id).cloned())
    }

    pub fn usage_counts(&self, account_id: &str, now_epoch: i64) -> (u32, u32) {
        let Ok(mut map) = self.usage_24h.lock() else {
            return (0, 0);
        };
        let Some(q) = map.get_mut(account_id) else {
            return (0, 0);
        };
        let cutoff_24h = now_epoch - 86_400;
        let cutoff_1h = now_epoch - 3_600;
        while let Some(&front) = q.front() {
            if front < cutoff_24h {
                q.pop_front();
            } else {
                break;
            }
        }
        let daily = q.len() as u32;
        let hourly = q.iter().filter(|&&t| t >= cutoff_1h).count() as u32;
        (hourly, daily)
    }

    pub fn is_near_soft_limit(&self, acc: &AccountSession, now_epoch: i64) -> bool {
        if !acc.auto_switch_soft {
            return false;
        }
        if let Some(rq) = self.get_realtime_quota(&acc.id) {
            let now_u64 = now_epoch.max(0) as u64;
            let fresh = rq.synced_at > 0
                && now_u64.saturating_sub(rq.synced_at) <= REALTIME_QUOTA_ROUTING_MAX_AGE_SECS;
            if fresh && rq.max_pct().is_some_and(|p| p >= 90) {
                return true;
            }
        }
        if acc.soft_limit_hourly == 0 && acc.soft_limit_daily == 0 {
            return false;
        }
        let (hourly, daily) = self.usage_counts(&acc.id, now_epoch);
        let h_hit = acc.soft_limit_hourly > 0 && hourly * 100 >= acc.soft_limit_hourly * 90;
        let d_hit = acc.soft_limit_daily > 0 && daily * 100 >= acc.soft_limit_daily * 90;
        h_hit || d_hit
    }

    pub fn cooldown_remaining_secs(acc: &AccountSession, now: Instant, now_epoch: i64) -> u64 {
        if let Some(until) = acc.cooldown_until
            && until > now
        {
            return until.duration_since(now).as_secs();
        }
        if let Some(ep) = acc.cooldown_until_epoch
            && ep > now_epoch
        {
            return (ep - now_epoch) as u64;
        }
        0
    }

    pub fn select(&self) -> Option<(usize, AccountSession)> {
        self.select_at(Instant::now())
    }

    pub fn select_at(&self, now: Instant) -> Option<(usize, AccountSession)> {
        let guard = self.accounts.lock().ok()?;
        if guard.is_empty() {
            return None;
        }
        let mut cur = self.cursor.lock().ok()?;
        let n = guard.len();
        let now_epoch = unix_now_secs() as i64;
        for offset in 0..n {
            let idx = (*cur + offset) % n;
            let acc = &guard[idx];
            if acc.enabled
                && acc.status != "disabled"
                && acc.status != "auth_error"
                && Self::cooldown_remaining_secs(acc, now, now_epoch) == 0
            {
                *cur = (idx + 1) % n;
                return Some((idx, acc.clone()));
            }
        }
        // Fallback: first enabled account or cursor
        for offset in 0..n {
            let idx = (*cur + offset) % n;
            if guard[idx].enabled {
                *cur = (idx + 1) % n;
                return Some((idx, guard[idx].clone()));
            }
        }
        let idx = *cur % n;
        *cur = (idx + 1) % n;
        Some((idx, guard[idx].clone()))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn acquire_for_request(
        self: &Arc<Self>,
        model_id: &str,
        mode_id: i64,
        requested_account_id: Option<&str>,
        strategy: RoutingStrategy,
        pinned_account_id: Option<&str>,
        catalogs: Option<&HashMap<String, AccountCatalog>>,
        exclude_ids: &[String],
    ) -> Option<AccountLease> {
        self.acquire_for_request_at(
            model_id,
            mode_id,
            requested_account_id,
            strategy,
            pinned_account_id,
            catalogs,
            exclude_ids,
            Instant::now(),
            unix_now_secs() as i64,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn acquire_for_request_at(
        self: &Arc<Self>,
        model_id: &str,
        mode_id: i64,
        requested_account_id: Option<&str>,
        strategy: RoutingStrategy,
        pinned_account_id: Option<&str>,
        catalogs: Option<&HashMap<String, AccountCatalog>>,
        exclude_ids: &[String],
        now: Instant,
        now_epoch: i64,
    ) -> Option<AccountLease> {
        let guard = self.accounts.lock().ok()?;
        if guard.is_empty() {
            return None;
        }

        // Explicit account override from caller
        if let Some(req_id) = requested_account_id
            && !req_id.trim().is_empty()
        {
            if let Some((idx, acc)) = guard
                .iter()
                .enumerate()
                .find(|(_, a)| a.id == req_id && a.enabled && !exclude_ids.contains(&a.id))
            {
                let session = acc.clone();
                drop(guard);
                self.acquire_in_flight(&session.id);
                return Some(AccountLease {
                    pool: Arc::clone(self),
                    idx,
                    session,
                });
            }
            return None;
        }

        // Collect all enabled, non-excluded, non-auth-error, non-cooled-down accounts
        let mut eligible: Vec<(usize, &AccountSession, bool, bool, usize)> = Vec::new();
        for (idx, acc) in guard.iter().enumerate() {
            if !acc.enabled
                || acc.status == "disabled"
                || acc.status == "auth_error"
                || exclude_ids.contains(&acc.id)
                || Self::cooldown_remaining_secs(acc, now, now_epoch) > 0
            {
                continue;
            }
            let model_ok = if let Some(cat) = catalogs.and_then(|c| c.get(&acc.id)) {
                catalog_allows_model(cat, model_id, mode_id)
            } else {
                tier_allows_mode(&acc.tier, model_id, mode_id)
            };
            let inf = self.in_flight_count(&acc.id);
            let near_soft = self.is_near_soft_limit(acc, now_epoch);
            eligible.push((idx, acc, model_ok, near_soft, inf));
        }

        if eligible.is_empty() {
            return None;
        }

        // Tier/model-aware filtering: if any eligible account supports the model, strictly prefer those
        let compatible: Vec<_> = eligible.iter().copied().filter(|x| x.2).collect();
        let mut pool_view = if !compatible.is_empty() {
            compatible
        } else {
            eligible
        };

        // Concurrency-aware filtering: prefer accounts under their max_concurrency
        let under_cap: Vec<_> = pool_view
            .iter()
            .copied()
            .filter(|(_, acc, _, _, inf)| *inf < acc.max_concurrency.max(1))
            .collect();
        if !under_cap.is_empty() {
            pool_view = under_cap;
        }

        // Soft-limit auto-switch: prefer accounts below 90% soft limit when alternatives exist
        let below_soft: Vec<_> = pool_view
            .iter()
            .copied()
            .filter(|(_, _, _, near_soft, _)| !*near_soft)
            .collect();
        if !below_soft.is_empty() {
            pool_view = below_soft;
        }

        let chosen = match strategy {
            RoutingStrategy::Pinned => {
                if let Some(pin_id) = pinned_account_id
                    && let Some(found) = pool_view.iter().find(|(_, a, _, _, _)| a.id == pin_id)
                {
                    *found
                } else {
                    pool_view.sort_by_key(|(idx, acc, _, _, inf)| (acc.priority, *inf, *idx));
                    pool_view[0]
                }
            }
            RoutingStrategy::PriorityFailover => {
                pool_view.sort_by_key(|(idx, acc, _, _, inf)| (acc.priority, *inf, *idx));
                pool_view[0]
            }
            RoutingStrategy::RoundRobin => {
                let mut cur = self.cursor.lock().ok()?;
                let n = guard.len();
                let mut best = None;
                for offset in 0..n {
                    let target_idx = (*cur + offset) % n;
                    if let Some(found) = pool_view.iter().find(|(i, _, _, _, _)| *i == target_idx) {
                        *cur = (target_idx + 1) % n;
                        best = Some(*found);
                        break;
                    }
                }
                best.unwrap_or(pool_view[0])
            }
        };

        let (idx, acc_ref, _, _, _) = chosen;
        let session = acc_ref.clone();
        drop(guard);
        self.acquire_in_flight(&session.id);
        Some(AccountLease {
            pool: Arc::clone(self),
            idx,
            session,
        })
    }

    /// Non-mutating check: returns true if at least one enabled, non-excluded,
    /// non-cooled-down, non-auth-error account exists (does NOT advance RoundRobin cursor
    /// or touch in_flight counts).
    pub fn has_eligible_account(
        &self,
        requested_account_id: Option<&str>,
        exclude_ids: &[String],
    ) -> bool {
        let Ok(guard) = self.accounts.lock() else {
            return false;
        };
        if let Some(req_id) = requested_account_id
            && !req_id.trim().is_empty()
        {
            return guard
                .iter()
                .any(|a| a.id == req_id && a.enabled && !exclude_ids.contains(&a.id));
        }
        let now = Instant::now();
        let now_epoch = unix_now_secs() as i64;
        guard.iter().any(|acc| {
            acc.enabled
                && acc.status != "disabled"
                && acc.status != "auth_error"
                && !exclude_ids.contains(&acc.id)
                && Self::cooldown_remaining_secs(acc, now, now_epoch) == 0
        })
    }

    pub fn mark_rate_limited(&self, idx: usize, duration: Duration) {
        self.mark_rate_limited_at(idx, Instant::now() + duration);
    }

    pub fn mark_rate_limited_at(&self, idx: usize, until: Instant) {
        if let Ok(mut guard) = self.accounts.lock()
            && let Some(acc) = guard.get_mut(idx)
        {
            acc.cooldown_until = Some(until);
            acc.status = "cooldown".to_owned();
        }
    }

    pub fn mark_rate_limited_adaptive(&self, account_id: &str) -> Option<(u64, i64, u32)> {
        let now = Instant::now();
        let now_epoch = unix_now_secs() as i64;
        let mut guard = self.accounts.lock().ok()?;
        let acc = guard.iter_mut().find(|a| a.id == account_id)?;
        acc.consecutive_429 = acc.consecutive_429.saturating_add(1);
        let step_idx = (acc.consecutive_429 as usize)
            .saturating_sub(1)
            .min(ADAPTIVE_COOLDOWN_SECS.len() - 1);
        let secs = ADAPTIVE_COOLDOWN_SECS[step_idx];
        let until_epoch = now_epoch + secs as i64;
        acc.cooldown_until = Some(now + Duration::from_secs(secs));
        acc.cooldown_until_epoch = Some(until_epoch);
        acc.status = "cooldown".to_owned();
        acc.last_error = Some(format!("HTTP 429 rate limited (cooldown {secs}s)"));
        Some((secs, until_epoch, acc.consecutive_429))
    }

    pub fn record_success(&self, account_id: &str, ts: i64) {
        if let Ok(mut guard) = self.accounts.lock()
            && let Some(acc) = guard.iter_mut().find(|a| a.id == account_id)
        {
            acc.consecutive_429 = 0;
            acc.cooldown_until = None;
            acc.cooldown_until_epoch = None;
            if acc.enabled {
                acc.status = "active".to_owned();
            }
            acc.last_error = None;
        }
        self.record_usage_timestamp(account_id, ts);
    }

    pub fn mark_auth_error(&self, account_id: &str, err: String) {
        if let Ok(mut guard) = self.accounts.lock()
            && let Some(acc) = guard.iter_mut().find(|a| a.id == account_id)
        {
            acc.status = "auth_error".to_owned();
            acc.last_error = Some(err);
        }
    }

    pub fn clear_cooldown(&self, account_id: &str) -> bool {
        if let Ok(mut guard) = self.accounts.lock()
            && let Some(acc) = guard.iter_mut().find(|a| a.id == account_id)
        {
            acc.cooldown_until = None;
            acc.cooldown_until_epoch = None;
            acc.consecutive_429 = 0;
            if acc.enabled && acc.status == "cooldown" {
                acc.status = "active".to_owned();
            }
            acc.last_error = None;
            return true;
        }
        false
    }

    pub fn update_tier_and_sync(
        &self,
        account_id: &str,
        tier: &str,
        authenticated: bool,
        synced_at: i64,
        err: Option<String>,
    ) {
        if let Ok(mut guard) = self.accounts.lock()
            && let Some(acc) = guard.iter_mut().find(|a| a.id == account_id)
        {
            acc.tier = tier.to_owned();
            acc.last_synced_at = Some(synced_at);
            acc.last_health_check_at = Some(synced_at);
            if !authenticated {
                acc.status = "auth_error".to_owned();
                acc.last_error = err.or_else(|| Some("Session cookies unauthenticated or expired".to_owned()));
            } else if acc.enabled && acc.status == "auth_error" {
                acc.status = "active".to_owned();
                acc.last_error = None;
            } else if err.is_none() {
                acc.last_error = None;
            }
        }
    }

    pub fn update_page_tokens(&self, idx: usize, tokens: &PageTokens) {
        if let Ok(mut guard) = self.accounts.lock()
            && let Some(acc) = guard.get_mut(idx)
        {
            if let Some(ref x) = tokens.xsrf_token {
                acc.xsrf_token = Some(x.clone());
            }
            if let Some(ref bl) = tokens.gemini_bl {
                acc.gemini_bl = Some(bl.clone());
            }
            if let Some(ref pid) = tokens.push_id {
                acc.push_id = Some(pid.clone());
            }
            if let Some(ref pctx) = tokens.pctx {
                acc.pctx = Some(pctx.clone());
            }
            acc.tokens_fetched_at = Some(Instant::now());
        }
    }

    pub fn update_cookies_by_id(&self, account_id: &str, raw_cookie_str: &str) -> bool {
        let clean = sanitize_gemini_cookie_str(raw_cookie_str);
        if clean.trim().is_empty() {
            return false;
        }
        let (sapisid, sapisid_1p, sapisid_3p) = extract_sapisid_variants(&clean);
        let hash = compute_cookie_hash(&clean, None);
        if let Ok(mut guard) = self.accounts.lock()
            && let Some(acc) = guard.iter_mut().find(|a| a.id == account_id)
        {
            acc.cookie_str = clean;
            acc.cookie_hash = hash;
            acc.auth_user = None;
            acc.sapisid = sapisid;
            acc.sapisid_1p = sapisid_1p;
            acc.sapisid_3p = sapisid_3p;
            acc.xsrf_token = None;
            acc.tokens_fetched_at = None;
            if acc.enabled {
                acc.status = "active".to_owned();
            }
            acc.last_error = None;
            if let Ok(mut qmap) = self.realtime_quotas.lock() {
                qmap.remove(account_id);
            }
            return true;
        }
        false
    }

    pub fn update_page_tokens_by_id(&self, account_id: &str, tokens: &PageTokens) {
        if let Ok(mut guard) = self.accounts.lock()
            && let Some(acc) = guard.iter_mut().find(|a| a.id == account_id)
        {
            if let Some(ref x) = tokens.xsrf_token {
                acc.xsrf_token = Some(x.clone());
            }
            if let Some(ref bl) = tokens.gemini_bl {
                acc.gemini_bl = Some(bl.clone());
            }
            if let Some(ref pid) = tokens.push_id {
                acc.push_id = Some(pid.clone());
            }
            if let Some(ref pctx) = tokens.pctx {
                acc.pctx = Some(pctx.clone());
            }
            acc.tokens_fetched_at = Some(Instant::now());
        }
    }

    pub fn replace_all(&self, new_accounts: Vec<AccountSession>) {
        let valid_ids: std::collections::HashSet<String> =
            new_accounts.iter().map(|a| a.id.clone()).collect();
        if let Ok(mut guard) = self.accounts.lock() {
            *guard = new_accounts;
        }
        if let Ok(mut qmap) = self.realtime_quotas.lock() {
            qmap.retain(|id, q| valid_ids.contains(id) && q.error.is_none());
        }
        self.set_auth_warning(None);
    }
}

#[derive(Debug, Clone)]
pub struct Fingerprint {
    pub user_agent: &'static str,
    pub accept_language: &'static str,
    pub sec_ch_ua: Option<&'static str>,
    pub sec_ch_ua_platform: Option<&'static str>,
}

const UA_ENTRIES: &[(u32, Fingerprint)] = &[
    (
        35,
        Fingerprint {
            user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/127.0.0.0 Safari/537.36",
            accept_language: "en-US,en;q=0.9",
            sec_ch_ua: Some(
                "\"Not)A;Brand\";v=\"99\", \"Google Chrome\";v=\"127\", \"Chromium\";v=\"127\"",
            ),
            sec_ch_ua_platform: Some("\"Windows\""),
        },
    ),
    (
        30,
        Fingerprint {
            user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36",
            accept_language: "en-US,en;q=0.9",
            sec_ch_ua: Some(
                "\"Not/A)Brand\";v=\"8\", \"Chromium\";v=\"126\", \"Google Chrome\";v=\"126\"",
            ),
            sec_ch_ua_platform: Some("\"Windows\""),
        },
    ),
    (
        8,
        Fingerprint {
            user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Safari/605.1.15",
            accept_language: "en-US,en;q=0.9",
            sec_ch_ua: None,
            sec_ch_ua_platform: None,
        },
    ),
    (
        10,
        Fingerprint {
            user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/127.0.0.0 Safari/537.36",
            accept_language: "en-US,en;q=0.9",
            sec_ch_ua: Some(
                "\"Not)A;Brand\";v=\"99\", \"Google Chrome\";v=\"127\", \"Chromium\";v=\"127\"",
            ),
            sec_ch_ua_platform: Some("\"macOS\""),
        },
    ),
    (
        7,
        Fingerprint {
            user_agent: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/127.0.0.0 Safari/537.36",
            accept_language: "en-US,en;q=0.9",
            sec_ch_ua: Some(
                "\"Not)A;Brand\";v=\"99\", \"Google Chrome\";v=\"127\", \"Chromium\";v=\"127\"",
            ),
            sec_ch_ua_platform: Some("\"Linux\""),
        },
    ),
    (
        10,
        Fingerprint {
            user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:128.0) Gecko/20100101 Firefox/128.0",
            accept_language: "en-US,en;q=0.5",
            sec_ch_ua: None,
            sec_ch_ua_platform: None,
        },
    ),
];

pub fn pick_fingerprint() -> &'static Fingerprint {
    let total: u32 = UA_ENTRIES.iter().map(|(w, _)| *w).sum();
    let mut roll = rand::thread_rng().gen_range(0..total);
    for (w, fp) in UA_ENTRIES {
        if roll < *w {
            return fp;
        }
        roll -= *w;
    }
    &UA_ENTRIES[0].1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sapisidhash_and_multi_cookie_rotation() {
        let h = make_sapisidhash("my_sapisid", 1_700_000_000);
        assert!(h.starts_with("SAPISIDHASH 1700000000_"));
        assert_eq!(h.len(), "SAPISIDHASH 1700000000_".len() + 40);

        let accounts =
            AccountSession::from_json_or_raw("SID=a; SAPISID=s1 | SID=b; SAPISID=s2", None);
        assert_eq!(accounts.len(), 2);
        let pool = AccountPool::new(accounts);

        let now = Instant::now();
        let (i0, _) = pool.select_at(now).unwrap();
        assert_eq!(i0, 0);
        pool.mark_rate_limited_at(0, now + Duration::from_secs(60));
        let (i1, a1) = pool.select_at(now + Duration::from_secs(1)).unwrap();
        assert_eq!(i1, 1);
        assert_eq!(a1.sapisid.as_deref(), Some("s2"));

        let parsed = AccountSession::from_json_or_raw(
            r#"{"cookie":"SID=x; SAPISID=s3","auth_user":"  ","xsrf_token":"","gemini_bl":"  "}"#,
            None,
        );
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].auth_user, None);
        assert_eq!(parsed[0].xsrf_token, None);
        assert_eq!(parsed[0].gemini_bl, None);

        pool.set_auth_warning(Some("401".to_owned()));
        assert_eq!(pool.auth_warning().as_deref(), Some("401"));
        pool.replace_all(parsed);
        assert_eq!(pool.auth_warning(), None);

        let hdr = make_google_auth_header(
            Some("s0"),
            Some("s1p"),
            Some("s3p"),
            1_700_000_000,
        )
        .unwrap();
        assert!(hdr.contains("SAPISIDHASH 1700000000_"));
        assert!(hdr.contains("SAPISID1PHASH 1700000000_"));
        assert!(hdr.contains("SAPISID3PHASH 1700000000_"));
    }

    #[test]
    fn test_sanitize_gemini_cookie_str_strips_cross_origin_poison() {
        let raw = "SAPISID=s1; OSID=gem_osid; __Secure-OSID=gem_sosid; LSID=bad3; __Host-1PLSID=bad4; __Host-3PLSID=bad5; COMPASS=bad6; __Secure-1PSID=ok1; __Secure-1PSIDTS=ok2; __Secure-1PSIDCC=ok3; __Secure-3PSID=ok4";
        let clean = sanitize_gemini_cookie_str(raw);
        assert_eq!(
            clean,
            "SAPISID=s1; OSID=gem_osid; __Secure-OSID=gem_sosid; __Secure-1PSID=ok1; __Secure-1PSIDTS=ok2; __Secure-1PSIDCC=ok3; __Secure-3PSID=ok4"
        );
    }

    #[test]
    fn test_tier_aware_routing_concurrency_soft_limit_and_adaptive_cooldown() {
        let mut acc_free = AccountSession::from_cookie_str("SAPISID=free1; __Secure-1PSID=f", Some("0".to_owned()));
        acc_free.id = "acc-free".to_owned();
        acc_free.label = "Free User".to_owned();
        acc_free.tier = "free".to_owned();
        acc_free.priority = 10;

        let mut acc_pro1 = AccountSession::from_cookie_str("SAPISID=pro1; __Secure-1PSID=p1", Some("1".to_owned()));
        acc_pro1.id = "acc-pro-1".to_owned();
        acc_pro1.label = "Pro Utama".to_owned();
        acc_pro1.tier = "pro".to_owned();
        acc_pro1.priority = 20;
        acc_pro1.max_concurrency = 1;
        acc_pro1.soft_limit_hourly = 10;
        acc_pro1.auto_switch_soft = true;

        let mut acc_pro2 = AccountSession::from_cookie_str("SAPISID=pro2; __Secure-1PSID=p2", Some("2".to_owned()));
        acc_pro2.id = "acc-pro-2".to_owned();
        acc_pro2.label = "Pro Cadangan".to_owned();
        acc_pro2.tier = "pro".to_owned();
        acc_pro2.priority = 30;
        acc_pro2.max_concurrency = 2;

        // Distinct cookie hash per auth_user
        assert_ne!(
            compute_cookie_hash("SAPISID=same", Some("0")),
            compute_cookie_hash("SAPISID=same", Some("1"))
        );
        assert_eq!(compute_initials("Pro Utama"), "PU");
        assert_eq!(compute_initials("Backup"), "BA");

        let pool = Arc::new(AccountPool::new(vec![acc_free, acc_pro1, acc_pro2]));

        // 1. Tier-aware routing: Neon (mode_id=3) skips Free (priority 10) and picks Pro 1 (priority 20)
        let lease1 = pool
            .acquire_for_request(
                "gemini-4-neon",
                3,
                None,
                RoutingStrategy::PriorityFailover,
                None,
                None,
                &[],
            )
            .expect("lease1");
        assert_eq!(lease1.session.id, "acc-pro-1");
        assert_eq!(pool.in_flight_count("acc-pro-1"), 1);

        // 2. Concurrency guard: while Pro 1 holds 1/1 in-flight, parallel request spills to Pro 2
        let lease2 = pool
            .acquire_for_request(
                "gemini-4-neon",
                3,
                None,
                RoutingStrategy::PriorityFailover,
                None,
                None,
                &[],
            )
            .expect("lease2");
        assert_eq!(lease2.session.id, "acc-pro-2");
        drop(lease1);
        drop(lease2);
        assert_eq!(pool.in_flight_count("acc-pro-1"), 0);
        assert_eq!(pool.in_flight_count("acc-pro-2"), 0);

        // 3. Soft-limit auto-switch: after 9/10 requests (90%) on Pro 1, traffic shifts to Pro 2
        let now_ep = unix_now_secs() as i64;
        for i in 0..9 {
            pool.record_usage_timestamp("acc-pro-1", now_ep - i);
        }
        let lease3 = pool
            .acquire_for_request(
                "gemini-4-neon",
                3,
                None,
                RoutingStrategy::PriorityFailover,
                None,
                None,
                &[],
            )
            .expect("lease3");
        assert_eq!(lease3.session.id, "acc-pro-2");
        drop(lease3);

        // 4. Adaptive cooldown escalation: 120 -> 300 -> 900 -> 1800
        let (s1, _, c1) = pool.mark_rate_limited_adaptive("acc-pro-2").unwrap();
        let (s2, _, c2) = pool.mark_rate_limited_adaptive("acc-pro-2").unwrap();
        let (s3, _, c3) = pool.mark_rate_limited_adaptive("acc-pro-2").unwrap();
        let (s4, _, c4) = pool.mark_rate_limited_adaptive("acc-pro-2").unwrap();
        assert_eq!((s1, c1), (120, 1));
        assert_eq!((s2, c2), (300, 2));
        assert_eq!((s3, c3), (900, 3));
        assert_eq!((s4, c4), (1800, 4));

        // 5. Clear cooldown restores active state
        assert!(pool.clear_cooldown("acc-pro-2"));
        let acc2 = pool.get_by_id("acc-pro-2").unwrap();
        assert_eq!(acc2.status, "active");
        assert_eq!(acc2.consecutive_429, 0);

        // 6. has_eligible_account is read-only: does not advance RoundRobin cursor or touch in_flight
        assert!(pool.has_eligible_account(None, &["acc-pro-1".to_owned()]));
        assert_eq!(pool.in_flight_count("acc-pro-2"), 0);
        assert!(!pool.has_eligible_account(Some("acc-pro-1"), &["acc-pro-1".to_owned()]));
    }

    #[test]
    fn test_realtime_quota_auto_switch_routing() {
        let now_u64 = unix_now_secs();
        let mut a1 = AccountSession::from_cookie_str("SAPISID=a1; __Secure-1PSID=1", Some("0".to_owned()));
        a1.id = "acc-primary".to_owned();
        a1.tier = "pro".to_owned();
        a1.priority = 10;
        a1.soft_limit_hourly = 0;
        a1.soft_limit_daily = 0;
        a1.auto_switch_soft = true;

        let mut a2 = AccountSession::from_cookie_str("SAPISID=a2; __Secure-1PSID=2", Some("1".to_owned()));
        a2.id = "acc-backup".to_owned();
        a2.tier = "pro".to_owned();
        a2.priority = 20;
        a2.soft_limit_hourly = 0;
        a2.soft_limit_daily = 0;
        a2.auto_switch_soft = true;

        let pool = Arc::new(AccountPool::new(vec![a1.clone(), a2]));

        // Fresh 95% five-hourly quota on primary triggers auto-switch to backup
        pool.set_realtime_quota(
            "acc-primary",
            crate::catalog::RealtimeUsageQuota {
                subscription_tier: Some("TIER1".to_owned()),
                five_hourly_pct: Some(95),
                five_hourly_remaining: Some("117".to_owned()),
                five_hourly_resets_at: None,
                weekly_pct: Some(19),
                weekly_remaining: Some("39357".to_owned()),
                weekly_resets_at: None,
                synced_at: now_u64,
                error: None,
            },
        );
        pool.set_realtime_quota(
            "acc-backup",
            crate::catalog::RealtimeUsageQuota {
                subscription_tier: Some("TIER1".to_owned()),
                five_hourly_pct: Some(0),
                five_hourly_remaining: Some("2400".to_owned()),
                five_hourly_resets_at: None,
                weekly_pct: Some(5),
                weekly_remaining: Some("45939".to_owned()),
                weekly_resets_at: None,
                synced_at: now_u64,
                error: None,
            },
        );

        let lease = pool
            .acquire_for_request(
                "gemini-4-neon",
                3,
                None,
                RoutingStrategy::PriorityFailover,
                None,
                None,
                &[],
            )
            .expect("should pick backup");
        assert_eq!(lease.session.id, "acc-backup");
        drop(lease);

        // Stale (>30m old) realtime quota must not permanently block primary
        pool.set_realtime_quota(
            "acc-primary",
            crate::catalog::RealtimeUsageQuota {
                subscription_tier: Some("TIER1".to_owned()),
                five_hourly_pct: Some(95),
                five_hourly_remaining: Some("117".to_owned()),
                five_hourly_resets_at: None,
                weekly_pct: Some(19),
                weekly_remaining: Some("39357".to_owned()),
                weekly_resets_at: None,
                synced_at: now_u64.saturating_sub(3600),
                error: None,
            },
        );
        let lease2 = pool
            .acquire_for_request(
                "gemini-4-neon",
                3,
                None,
                RoutingStrategy::PriorityFailover,
                None,
                None,
                &[],
            )
            .expect("stale quota should fall back to primary");
        assert_eq!(lease2.session.id, "acc-primary");

        // CDP cookie update clears stale auth_user, recomputes cookie_hash, and drops cached quota
        let mut acc_u2 = AccountSession::from_cookie_str("SAPISID=old; __Secure-1PSID=o", Some("2".to_owned()));
        acc_u2.id = "acc-u2".to_owned();
        let pool_cdp = AccountPool::new(vec![acc_u2]);
        pool_cdp.set_realtime_quota("acc-u2", crate::catalog::RealtimeUsageQuota::from_error("HTTP 401", now_u64));
        assert!(pool_cdp.update_cookies_by_id("acc-u2", "SAPISID=new; __Secure-1PSID=n"));
        let refreshed = pool_cdp.get_by_id("acc-u2").unwrap();
        assert_eq!(refreshed.auth_user, None);
        assert_eq!(refreshed.cookie_hash, compute_cookie_hash("SAPISID=new; __Secure-1PSID=n", None));
        assert!(pool_cdp.get_realtime_quota("acc-u2").is_none());
    }
}
