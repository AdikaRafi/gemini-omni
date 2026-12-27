const API_BASE = "http://127.0.0.1:8768";
const NEW_ACCOUNT_VALUE = "__new__";

const EXPORT_ORDER = [
  "SID", "HSID", "SSID", "APISID", "SAPISID", "SIDCC", "AEC", "NID",
  "OSID", "__Secure-OSID",
  "__Secure-1PAPISID", "__Secure-1PSID", "__Secure-1PSIDTS", "__Secure-1PSIDCC", "__Secure-1PSIDRTS",
  "__Secure-3PAPISID", "__Secure-3PSID", "__Secure-3PSIDTS", "__Secure-3PSIDCC", "__Secure-3PSIDRTS"
];

const LOOKUP_URLS = [
  "https://gemini.google.com/app",
  "https://www.google.com/",
  "https://google.com/",
  "http://www.google.com/",
  "http://google.com/"
];

const state = {
  tabs: [],
  accounts: [],
  busy: false
};

const tokenInput = document.getElementById("adminToken");
const refreshAccountsBtn = document.getElementById("refreshAccountsBtn");
const tabSelect = document.getElementById("tabSelect");
const tabMeta = document.getElementById("tabMeta");
const accountSelect = document.getElementById("accountSelect");
const accountCountMeta = document.getElementById("accountCountMeta");
const newLabelRow = document.getElementById("newLabelRow");
const accountLabelInput = document.getElementById("accountLabel");
const pushBtn = document.getElementById("pushBtn");
const syncAllTabsBtn = document.getElementById("syncAllTabsBtn");
const exportBtn = document.getElementById("exportBtn");
const connPill = document.getElementById("connPill");
const statusEl = document.getElementById("status");

function setStatus(text, tone = "") {
  statusEl.textContent = text;
  statusEl.className = tone;
}

function setConnPill(text, tone = "") {
  connPill.textContent = text;
  connPill.className = tone ? `conn-pill ${tone}` : "conn-pill";
}

function setBusy(busy) {
  state.busy = busy;
  pushBtn.disabled = busy;
  exportBtn.disabled = busy;
  refreshAccountsBtn.disabled = busy;
  updateSyncAllButton();
}

function parseAuthUserFromUrl(urlStr) {
  if (!urlStr) return null;
  try {
    const m = new URL(urlStr).pathname.match(/^\/u\/(\d+)(?:\/|$)/);
    return m ? m[1] : null;
  } catch {
    return null;
  }
}

function formatAuthUser(au) {
  return au != null && String(au).trim() !== "" ? `u/${au}` : "default";
}

function scoreCookie(c) {
  const domain = (c.domain || "").toLowerCase();
  let score = 0;
  if (domain === ".google.com") score += 120;
  else if (domain === "google.com") score += 110;
  else if (domain === ".gemini.google.com") score += 100;
  else if (domain === "gemini.google.com") score += 95;
  else if (domain === ".accounts.google.com") score += 80;
  else if (domain === "accounts.google.com") score += 75;
  else if (domain.endsWith(".google.com")) score += 40;
  if (c.path === "/") score += 10;
  if (c.secure) score += 3;
  if (c.httpOnly) score += 2;
  if (!c.partitionKey) score += 2;
  if (!c.session) score += 1;
  return score;
}

function getSelectedTab() {
  const val = tabSelect.value;
  if (!val || val === "__none__") return null;
  return state.tabs.find((t) => String(t.id) === val) || state.tabs[0] || null;
}

function normAuthUser(au) {
  const s = au != null ? String(au).trim() : "";
  return s === "" ? "0" : s;
}

function getDistinctTabs() {
  const seen = new Set();
  const out = [];
  for (const t of state.tabs) {
    const au = normAuthUser(parseAuthUserFromUrl(t.url));
    const storeKey = t.cookieStoreId || "0";
    const key = `${storeKey}::${au}`;
    if (!seen.has(key)) {
      seen.add(key);
      out.push(t);
    }
  }
  return out;
}

function updateSyncAllButton() {
  const distinct = getDistinctTabs();
  if (distinct.length >= 2) {
    syncAllTabsBtn.textContent = `Sync All Tabs (${distinct.length})`;
    syncAllTabsBtn.disabled = state.busy;
  } else {
    syncAllTabsBtn.textContent = "Sync All Tabs";
    syncAllTabsBtn.disabled = true;
  }
}

function updateNewLabelVisibility() {
  const isNew = accountSelect.value === NEW_ACCOUNT_VALUE;
  newLabelRow.classList.toggle("hidden", !isNew);
  pushBtn.textContent = isNew ? "Add & Sync Account" : "Sync to Selected Account";
}

function updateTabMetaDisplay() {
  const tab = getSelectedTab();
  if (!tab) {
    tabMeta.textContent = "No tab open";
    return;
  }
  const au = parseAuthUserFromUrl(tab.url);
  const storeTxt = tab.cookieStoreId ? `store ${tab.cookieStoreId}` : "default store";
  tabMeta.textContent = `${formatAuthUser(au)} | ${storeTxt}`;
}

function autoMatchAccountForTab() {
  const tab = getSelectedTab();
  if (!tab || state.accounts.length === 0) {
    accountSelect.value = NEW_ACCOUNT_VALUE;
    updateNewLabelVisibility();
    return;
  }
  const au = normAuthUser(parseAuthUserFromUrl(tab.url));
  const matching = state.accounts.filter((a) => normAuthUser(a.auth_user) === au);
  const savedTarget = localStorage.getItem("omni_last_account_id");
  if (matching.length === 1) {
    accountSelect.value = matching[0].id;
  } else if (matching.length > 1) {
    const preferred = matching.find((a) => a.id === savedTarget);
    accountSelect.value = preferred ? preferred.id : matching[0].id;
  } else if (au === null && state.accounts.length === 1) {
    accountSelect.value = state.accounts[0].id;
  } else {
    accountSelect.value = NEW_ACCOUNT_VALUE;
  }
  updateNewLabelVisibility();
}

function renderTabs() {
  tabSelect.textContent = "";
  if (state.tabs.length === 0) {
    const opt = document.createElement("option");
    opt.value = "__none__";
    opt.textContent = "No gemini.google.com tab open (cookies only)";
    tabSelect.appendChild(opt);
  } else {
    state.tabs.forEach((tab, idx) => {
      const au = parseAuthUserFromUrl(tab.url);
      const opt = document.createElement("option");
      opt.value = String(tab.id);
      const activeTag = tab.active ? " (Active)" : "";
      const titleClean = (tab.title || "Gemini").replace(/\s+/g, " ").trim().slice(0, 28);
      opt.textContent = `#${idx + 1} [${formatAuthUser(au)}] ${titleClean}${activeTag}`;
      tabSelect.appendChild(opt);
    });
  }
  updateTabMetaDisplay();
  updateSyncAllButton();
}

function renderAccounts(preserveId = null) {
  accountSelect.textContent = "";

  const newOpt = document.createElement("option");
  newOpt.value = NEW_ACCOUNT_VALUE;
  newOpt.textContent = "+ Add as New Account";
  accountSelect.appendChild(newOpt);

  for (const acc of state.accounts) {
    const opt = document.createElement("option");
    opt.value = acc.id;
    const init = acc.initials || "AC";
    const tier = acc.tier || "unknown";
    const st = acc.status || "active";
    const auTxt = formatAuthUser(acc.auth_user);
    opt.textContent = `[${init}] ${acc.label} - ${tier} (${st}, ${auTxt})`;
    accountSelect.appendChild(opt);
  }

  accountCountMeta.textContent = `${state.accounts.length} in pool`;

  if (preserveId && (preserveId === NEW_ACCOUNT_VALUE || state.accounts.some((a) => a.id === preserveId))) {
    accountSelect.value = preserveId;
    updateNewLabelVisibility();
  } else {
    autoMatchAccountForTab();
  }
}

async function loadGeminiTabs() {
  try {
    if (typeof chrome === "undefined" || !chrome.tabs?.query) {
      state.tabs = [];
      renderTabs();
      return;
    }
    const tabs = await chrome.tabs.query({ url: "https://gemini.google.com/*" });
    tabs.sort((a, b) => Number(Boolean(b.active)) - Number(Boolean(a.active)));
    state.tabs = tabs;
    renderTabs();
  } catch {
    state.tabs = [];
    renderTabs();
  }
}

async function loadAccounts(preserveId = null) {
  const token = tokenInput.value.trim();
  if (!token) {
    state.accounts = [];
    renderAccounts(NEW_ACCOUNT_VALUE);
    setConnPill("Token needed", "warn");
    return false;
  }
  setConnPill("Checking...", "");
  try {
    const resp = await fetch(`${API_BASE}/api/accounts`, {
      method: "GET",
      headers: { "X-Admin-Token": token }
    });
    if (resp.status === 401 || resp.status === 403) {
      state.accounts = [];
      renderAccounts(NEW_ACCOUNT_VALUE);
      setConnPill("Auth failed", "err");
      setStatus("Admin token rejected (HTTP " + resp.status + "). Check admin-token.txt.", "err");
      return false;
    }
    if (!resp.ok) {
      setConnPill(`HTTP ${resp.status}`, "err");
      return false;
    }
    const data = await resp.json().catch(() => ({}));
    state.accounts = Array.isArray(data.accounts) ? data.accounts : [];
    renderAccounts(preserveId);
    setConnPill(`Connected (${state.accounts.length})`, "ok");
    return true;
  } catch {
    setConnPill("Offline", "err");
    setStatus("Cannot reach Gemini Omni at 127.0.0.1:8768. Start the daemon first.", "err");
    return false;
  }
}

async function collectPayloadForTab(tab) {
  const candidates = [];
  if (typeof chrome !== "undefined" && chrome.cookies) {
    let storeIds = [];
    if (tab?.cookieStoreId) {
      storeIds = [tab.cookieStoreId];
    } else {
      const stores = await chrome.cookies.getAllCookieStores();
      storeIds = stores.map((s) => s.id);
    }

    const lookupUrls = tab?.url && tab.url.startsWith("https://gemini.google.com/")
      ? [tab.url, ...LOOKUP_URLS]
      : LOOKUP_URLS;

    for (const storeId of storeIds) {
      const queries = [
        ...lookupUrls.map((url) => chrome.cookies.getAll({ storeId, url })),
        chrome.cookies.getAll({ storeId })
      ];
      const results = await Promise.allSettled(queries);
      for (const r of results) {
        if (r.status !== "fulfilled") continue;
        for (const c of r.value) {
          const d = (c.domain || "").toLowerCase();
          const isGeminiHost = d === ".gemini.google.com" || d === "gemini.google.com";
          const allowedDomain =
            d === ".google.com" ||
            d === "google.com" ||
            isGeminiHost;
          if (!allowedDomain || !c.value) continue;
          const upName = (c.name || "").toUpperCase();
          if ((upName === "OSID" || upName === "__SECURE-OSID") && !isGeminiHost) {
            continue;
          }
          candidates.push(c);
        }
      }
    }
  }

  const map = new Map();
  for (const name of EXPORT_ORDER) {
    const best = candidates
      .filter((c) => c.name === name)
      .sort((a, b) => scoreCookie(b) - scoreCookie(a))[0];
    if (best) map.set(name, best.value);
  }

  const cookieList = EXPORT_ORDER.filter((n) => map.has(n)).map((n) => `${n}=${map.get(n)}`);
  const cookie = cookieList.join("; ");
  const sapisid = map.get("SAPISID") || "";
  const sessionCookie = ["__Secure-1PSID", "__Secure-3PSID", "SID"].find((n) => map.has(n)) || null;

  let xsrfToken = null;
  let geminiBl = null;
  let authUser = tab ? parseAuthUserFromUrl(tab.url) : null;
  let viewerStatus = null;

  if (tab?.id && typeof chrome !== "undefined" && chrome.scripting?.executeScript) {
    try {
      const res = await chrome.scripting.executeScript({
        target: { tabId: tab.id },
        world: "MAIN",
        args: [authUser],
        func: async (au) => {
          const wiz = globalThis.WIZ_global_data || {};
          const html = document.documentElement?.innerHTML || "";
          const decode = (v) => {
            if (!v) return null;
            try { return JSON.parse(`"${v.replace(/"/g, '\\"')}"`); }
            catch { return v.replace(/\\u003d/gi, "=").replace(/\\u0026/gi, "&"); }
          };
          const regexValue = (name) => {
            for (const p of [
              new RegExp(`"${name}"\\s*:\\s*"([^"\\n]+)"`),
              new RegExp(`\\\\"${name}\\\\"\\s*:\\s*\\\\"([^"\\n]+)\\\\"`)
            ]) {
              const hit = html.match(p);
              if (hit?.[1]) return decode(hit[1]);
            }
            return null;
          };
          let resourceBl = null;
          try {
            for (const entry of performance.getEntriesByType("resource")) {
              if (!entry?.name?.includes("gemini.google.com")) continue;
              const bl = new URL(entry.name).searchParams.get("bl");
              if (bl) { resourceBl = bl; break; }
            }
          } catch {}

          let sanitizedStatus = null;
          try {
            const sig = "2/tmvevqdAxelr8hcgL/jN1RAohnQj9GCMPnPdlU9ZvAo=";
            const prefix = au ? `/u/${au}` : "";
            const url = `${prefix}/_/BardChatUi/graphql/schemas/GEMINI_WEB_GRAPHQL/executeQuery?query_signature=${encodeURIComponent(sig)}`;
            const resp = await fetch(url, {
              credentials: "same-origin",
              headers: { Accept: "application/json" }
            });
            if (resp.ok) {
              const raw = (await resp.text()).replace(/^\)\]\}'\s*/, "");
              const parsed = JSON.parse(raw);
              const findStatus = (obj) => {
                if (!obj || typeof obj !== "object") return null;
                if (obj.geminiModePolicy || obj.bardModeConfigs) return obj;
                if (obj.data?.viewer?.status) return obj.data.viewer.status;
                const vals = Array.isArray(obj) ? obj : Object.values(obj);
                for (const v of vals) {
                  const hit = findStatus(v);
                  if (hit) return hit;
                }
                return null;
              };
              const st = findStatus(parsed);
              if (st) {
                sanitizedStatus = {
                  rejectionReason: st.rejectionReason ?? null,
                  accountAttributes: st.accountAttributes ?? null,
                  featureGates: st.featureGates ?? null,
                  geminiModePolicy: st.geminiModePolicy ?? null,
                  bardModeConfigs: st.bardModeConfigs ?? null
                };
              }
            }
          } catch {}

          return {
            xsrfToken: wiz.SNlM0e || regexValue("SNlM0e"),
            geminiBl: wiz.cfb2h || resourceBl || regexValue("cfb2h"),
            viewerStatus: sanitizedStatus
          };
        }
      });
      xsrfToken = res?.[0]?.result?.xsrfToken || null;
      geminiBl = res?.[0]?.result?.geminiBl || null;
      viewerStatus = res?.[0]?.result?.viewerStatus || null;
    } catch {}
  }

  return {
    payload: {
      cookie,
      sapisid,
      xsrf_token: xsrfToken,
      gemini_bl: geminiBl,
      auth_user: authUser,
      viewer_status: viewerStatus
    },
    meta: {
      cookieCount: cookieList.length,
      sessionCookie,
      xsrfToken: Boolean(xsrfToken),
      authUser
    },
    warnings: [
      !sapisid ? "SAPISID missing" : null,
      !sessionCookie ? "Session cookie (__Secure-1PSID/__Secure-3PSID/SID) missing" : null,
      !map.has("SID") || !map.has("HSID") ? "Non-secure Google cookies (SID/HSID) missing: reload extension in chrome://extensions" : null,
      !map.has("OSID") && !map.has("__Secure-OSID") ? "Gemini OSID cookie missing: refresh gemini.google.com tab and retry" : null,
      !xsrfToken ? "XSRF (SNlM0e) missing: open and refresh gemini.google.com" : null
    ].filter(Boolean)
  };
}

async function pushTabPayload(tab, targetAccountId, customLabel, token) {
  const { payload, meta, warnings } = await collectPayloadForTab(tab);
  const body = { ...payload };
  if (targetAccountId && targetAccountId !== NEW_ACCOUNT_VALUE) {
    body.mode = "upsert";
    body.account_id = targetAccountId;
  } else {
    body.mode = "add";
    if (customLabel) body.label = customLabel;
  }

  const resp = await fetch(`${API_BASE}/api/gateway/cookies`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "X-Admin-Token": token
    },
    body: JSON.stringify(body)
  });

  if (!resp.ok) {
    const errText = await resp.text().catch(() => "");
    return { ok: false, status: resp.status, error: errText.slice(0, 200), meta, warnings };
  }
  const resJson = await resp.json().catch(() => ({}));
  return { ok: true, resJson, meta, warnings };
}

function formatSyncLine(res) {
  const { resJson, meta, warnings } = res;
  const saved = Array.isArray(resJson.saved_accounts) ? resJson.saved_accounts[0] : null;
  const tag = saved
    ? `[${saved.initials || "AC"}] ${saved.label} (${saved.deduplicated ? "dedup" : saved.updated ? "updated" : "added"})`
    : "Account synced";
  const tier = saved?.tier || resJson.tier || "unknown";
  const models = saved?.available_models_count ?? resJson.available_models_count ?? 0;
  const line = `${tag} | ${formatAuthUser(meta.authUser)} | tier=${tier}, models=${models}, cookies=${meta.cookieCount}, XSRF=${meta.xsrfToken ? "ok" : "missing"}`;
  if (warnings.length) {
    return `${line}\nWarnings: ${warnings.join(", ")}`;
  }
  return line;
}

const savedTok = localStorage.getItem("omni_admin_token");
if (savedTok) tokenInput.value = savedTok;

tokenInput.addEventListener("input", () => {
  localStorage.setItem("omni_admin_token", tokenInput.value.trim());
});

tokenInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") {
    e.preventDefault();
    loadAccounts();
  }
});

refreshAccountsBtn.addEventListener("click", async () => {
  setBusy(true);
  await loadGeminiTabs();
  const ok = await loadAccounts();
  if (ok) setStatus(`Loaded ${state.accounts.length} account(s) from Gemini Omni.`, "ok");
  setBusy(false);
});

tabSelect.addEventListener("change", () => {
  updateTabMetaDisplay();
  autoMatchAccountForTab();
});

accountSelect.addEventListener("change", () => {
  if (accountSelect.value !== NEW_ACCOUNT_VALUE) {
    localStorage.setItem("omni_last_account_id", accountSelect.value);
  }
  updateNewLabelVisibility();
});

pushBtn.addEventListener("click", async () => {
  const token = tokenInput.value.trim();
  if (!token) {
    setStatus("Admin token is required. Copy it from admin-token.txt.", "warn");
    tokenInput.focus();
    return;
  }
  localStorage.setItem("omni_admin_token", token);

  const tab = getSelectedTab();
  const targetAccountId = accountSelect.value;
  const customLabel = targetAccountId === NEW_ACCOUNT_VALUE ? accountLabelInput.value.trim() : "";

  setBusy(true);
  setStatus("Reading cookies and session tokens...", "");
  try {
    const result = await pushTabPayload(tab, targetAccountId, customLabel, token);
    if (result.ok) {
      const savedId = result.resJson?.saved_ids?.[0] || null;
      if (savedId) localStorage.setItem("omni_last_account_id", savedId);
      accountLabelInput.value = "";
      await loadAccounts(savedId);
      setStatus(formatSyncLine(result), result.warnings.length ? "warn" : "ok");
    } else {
      setStatus(`HTTP ${result.status}: ${result.error || "Sync failed"}`, "err");
      if (result.status === 401 || result.status === 403) setConnPill("Auth failed", "err");
    }
  } catch (e) {
    setStatus(`Error: ${e.message}`, "err");
    setConnPill("Offline", "err");
  } finally {
    setBusy(false);
  }
});

syncAllTabsBtn.addEventListener("click", async () => {
  const token = tokenInput.value.trim();
  if (!token) {
    setStatus("Admin token is required. Copy it from admin-token.txt.", "warn");
    tokenInput.focus();
    return;
  }
  localStorage.setItem("omni_admin_token", token);

  const tabs = getDistinctTabs();
  if (tabs.length === 0) {
    setStatus("No open gemini.google.com tabs found.", "warn");
    return;
  }

  setBusy(true);
  setStatus(`Syncing ${tabs.length} open Gemini tabs...`, "");
  const lines = [];
  let hasErr = false;
  let hasWarn = false;

  try {
    for (const tab of tabs) {
      const au = parseAuthUserFromUrl(tab.url);
      const matched = state.accounts.filter((a) => {
        const aAu = a.auth_user != null && String(a.auth_user).trim() !== "" ? String(a.auth_user) : null;
        return aAu === au;
      });
      const targetId = matched.length === 1 ? matched[0].id : NEW_ACCOUNT_VALUE;
      const res = await pushTabPayload(tab, targetId, "", token);
      if (res.ok) {
        if (res.warnings.length) hasWarn = true;
        lines.push(formatSyncLine(res));
      } else {
        hasErr = true;
        lines.push(`[${formatAuthUser(au)}] HTTP ${res.status}: ${res.error || "failed"}`);
      }
    }
    await loadAccounts();
    setStatus(lines.join("\n"), hasErr ? "err" : hasWarn ? "warn" : "ok");
  } catch (e) {
    setStatus(`Error: ${e.message}`, "err");
    setConnPill("Offline", "err");
  } finally {
    setBusy(false);
  }
});

exportBtn.addEventListener("click", async () => {
  const tab = getSelectedTab();
  setBusy(true);
  setStatus("Preparing JSON export...", "");
  try {
    const { payload, meta, warnings } = await collectPayloadForTab(tab);
    const blob = new Blob([JSON.stringify(payload, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const suffix = meta.authUser != null ? `-u${meta.authUser}` : "";
    const filename = `gemini-omni-cookies${suffix}.json`;
    if (typeof chrome !== "undefined" && chrome.downloads?.download) {
      await chrome.downloads.download({ url, filename, saveAs: true });
    }
    const msg = `Exported ${filename} (${meta.cookieCount} cookies, XSRF=${meta.xsrfToken ? "ok" : "missing"}).`;
    setStatus(warnings.length ? `${msg}\nWarnings: ${warnings.join(", ")}` : msg, warnings.length ? "warn" : "ok");
  } catch (e) {
    setStatus(`Export error: ${e.message}`, "err");
  } finally {
    setBusy(false);
  }
});

async function init() {
  await loadGeminiTabs();
  if (tokenInput.value.trim()) {
    await loadAccounts();
  } else {
    renderAccounts(NEW_ACCOUNT_VALUE);
    setConnPill("Token needed", "warn");
  }
}

init();
