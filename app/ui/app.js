import {
  installSpringTokens,
  animateNumber,
  setStaticText,
  withViewTransition,
  prefersReducedMotion,
  durations
} from "./js/motion.js";
import { readPrefs, windowTone, providerTone, shownUsage, toneFromUsage } from "./js/tone.js";
import { reconcileKeyed, setTone } from "./js/dom.js";
import { initTasks, renderTasks } from "./js/tasks.js";
import { applyStaticI18n, currencySymbol, dictFor } from "./js/i18n.js";
import { initNav } from "./js/nav.js";

installSpringTokens();

const T = window.__TAURI__;
const invoke = (cmd, args) => T.core.invoke(cmd, args);
const currentWin = T.window.getCurrentWindow();
const LABEL = currentWin.label;

const state = {
  snapshot: null,
  theme: "system",
  view: "quotas",
  compact: LABEL === "minibar" || new URLSearchParams(location.search).get("compact") === "1"
};

const els = {
  connPill: document.getElementById("connection-pill"),
  connText: document.getElementById("connection-text"),
  lastSync: document.getElementById("last-sync"),
  btnCompact: document.getElementById("btn-compact"),
  btnExpand: document.getElementById("btn-expand"),
  btnCloseMini: document.getElementById("btn-close-mini"),
  miniBar: document.getElementById("mini-bar"),
  miniBarItems: document.getElementById("mini-bar-items"),
  miniBarDots: document.getElementById("mini-bar-dots"),
  btnRefresh: document.getElementById("btn-refresh"),
  btnSettings: document.getElementById("btn-settings"),
  btnCloseDrawer: document.getElementById("btn-close-drawer"),
  drawer: document.getElementById("settings-drawer"),
  drawerBackdrop: document.getElementById("drawer-backdrop"),
  settingsForm: document.getElementById("settings-form"),
  settingsFeedback: document.getElementById("settings-feedback"),
  btnTestToast: document.getElementById("btn-test-toast"),
  actionBanner: document.getElementById("action-banner"),
  updateBanner: document.getElementById("update-banner"),
  updateText: document.getElementById("update-text"),
  updateLink: document.getElementById("update-link"),
  actionHeadline: document.getElementById("action-headline"),
  actionDetail: document.getElementById("action-detail"),
  actionBadge: document.getElementById("action-badge"),
  providersGrid: document.getElementById("providers-grid"),
  peakWindowLabel: document.getElementById("peak-window-label"),
  rhythmBars: document.getElementById("rhythm-bars"),
  effPct: document.getElementById("eff-pct"),
  effSummary: document.getElementById("eff-summary"),
  pnlProfitWeek: document.getElementById("pnl-profit-week"),
  pnlProfitMonth: document.getElementById("pnl-profit-month"),
  pnlLossWeek: document.getElementById("pnl-loss-week"),
  pnlLossMonth: document.getElementById("pnl-loss-month"),
  pnlBudgetSub: document.getElementById("pnl-budget-sub"),
  pnlBreakdownWrap: document.getElementById("pnl-breakdown-wrap"),
  pnlBreakdown: document.getElementById("pnl-breakdown"),
  pnlHistoryWrap: document.getElementById("pnl-history-wrap"),
  pnlHistory: document.getElementById("pnl-history"),
  tasksTabBadge: document.getElementById("tasks-tab-badge"),
  quotaTaskHint: document.getElementById("quota-task-hint"),
  quotaTaskHintText: document.getElementById("quota-task-hint-text"),
  thresholdSummary: document.getElementById("threshold-summary"),
  otherTools: document.getElementById("other-tools"),
  toolsList: document.getElementById("tools-list"),
  autostart: document.getElementById("set-autostart"),
  appVersion: document.getElementById("app-version"),
  numColorHelp: document.getElementById("numcolor-help"),
  numColorThresholds: document.getElementById("numcolor-thresholds"),
  warnInput: document.getElementById("set-numberWarnPct"),
  dangerInput: document.getElementById("set-numberDangerPct"),
  tonePreview: document.getElementById("tone-preview")
};
els.drawerPanel = els.drawer.querySelector(".drawer-panel");

const PROVIDER_LOGO = {
  // Claude spark mark, drawn in currentColor to stay monochrome
  claude: `<svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="m4.7144 15.9555 4.7174-2.6471.079-.2307-.079-.1275h-.2307l-.7893-.0486-2.6956-.0729-2.3375-.0971-2.2646-.1214-.5707-.1215-.5343-.7042.0546-.3522.4797-.3218.6863.0607 1.5179.1032 2.2767.1578 1.6514.0972 2.4468.2549h.3886l.0546-.1579-.1336-.0971-.1032-.0972L6.973 9.8356l-2.55-1.6879-1.3356-.9714-.7225-.4918-.3643-.4614-.1578-1.0078.6557-.7225.8803.0607.2246.0607.8925.6861 1.9064 1.4754 2.4893 1.8336.3643.3035.1457-.1032.0182-.0728-.164-.2733-1.3539-2.4467-1.445-2.4893-.6435-1.032-.17-.6194c-.0607-.255-.1032-.4674-.1032-.7285L6.287.1335 6.6997 0l.9957.1336.419.3642.6192 1.4147 1.0018 2.2282 1.5543 3.0296.4553.8985.2429.8318.091.255h.1579v-.1457l.1275-1.706.2368-2.0947.2307-2.6957.0789-.7589.3764-.9107.7468-.4918.5828.2793.4797.6861-.0668.4433-.2853 1.8517-.5586 2.9021-.3643 1.9429h.2125l.2429-.2429.9835-1.3053 1.6514-2.0643.7286-.8196.85-.9046.5464-.4311h1.0321l.7589 1.1293-.34 1.1657-1.0625 1.3478-.8804 1.1414-1.2628 1.7-.7893 1.36.0729.1093.1882-.0183 2.8535-.6071 1.5421-.2794 1.8396-.3157.8318.3886.091.3946-.3278.8075-1.967.4857-2.3072.4614-3.4364.8136-.0425.0304.0486.0607 1.5482.1457.6618.0364h1.621l3.0175.2247.7892.522.4736.6376-.079.4857-1.2142.6193-1.6393-.3886-3.825-.9107-1.3113-.3279h-.1822v.1093l1.0929 1.0686 2.0035 1.8092 2.5075 2.3314.1275.5768-.3218.4554-.34-.0486-2.2039-1.6575-.85-.7468-1.9246-1.621h-.1275v.17l.4432.6496 2.3436 3.5214.1214 1.0807-.17.3521-.6071.2125-.6679-.1214-1.3721-1.9246L14.38 17.959l-1.1414-1.9428-.1397.079-.674 7.2552-.3156.3703-.7286.2793-.6071-.4614-.3218-.7468.3218-1.4753.3886-1.9246.3157-1.53.2853-1.9004.17-.6314-.0121-.0425-.1397.0182-1.4328 1.9672-2.1796 2.9446-1.7243 1.8456-.4128.164-.7164-.3704.0667-.6618.4008-.5889 2.386-3.0357 1.4389-1.882.929-1.0868-.0062-.1579h-.0546l-6.3385 4.1164-1.1293.1457-.4857-.4554.0608-.7467.2307-.2429 1.9064-1.3114Z"/>
  </svg>`,
  // Official OpenAI / Codex knot mark
  codex: `<svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M22.28 9.82a5.98 5.98 0 0 0-.52-4.91 6.05 6.05 0 0 0-6.51-2.9A6.07 6.07 0 0 0 4.98 4.18a5.98 5.98 0 0 0-4 2.9 6.05 6.05 0 0 0 .74 7.1 5.98 5.98 0 0 0 .51 4.91 6.05 6.05 0 0 0 6.51 2.9A5.98 5.98 0 0 0 13.26 24a6.06 6.06 0 0 0 5.77-4.2 5.99 5.99 0 0 0 4-2.9 6.06 6.06 0 0 0-.75-7.08zM13.26 22.43a4.48 4.48 0 0 1-2.88-1.04l.14-.08 4.78-2.76a.8.8 0 0 0 .39-.68v-6.74l2.02 1.17a.07.07 0 0 1 .04.05v5.58a4.5 4.5 0 0 1-4.49 4.5zm-9.66-4.13a4.47 4.47 0 0 1-.53-3.01l.14.08 4.78 2.76a.77.77 0 0 0 .78 0l5.84-3.37v2.33a.08.08 0 0 1-.03.06l-4.84 2.79a4.5 4.5 0 0 1-6.14-1.64zM2.34 7.9a4.49 4.49 0 0 1 2.37-1.97V11.6a.77.77 0 0 0 .39.68l5.81 3.35-2.02 1.17a.08.08 0 0 1-.07 0l-4.83-2.79A4.5 4.5 0 0 1 2.34 7.9zm16.6 3.86-5.84-3.38 2.02-1.16a.08.08 0 0 1 .07 0l4.83 2.79a4.49 4.49 0 0 1-.68 8.1v-5.67a.79.79 0 0 0-.4-.68zm2.01-3.02-.14-.09-4.77-2.78a.78.78 0 0 0-.79 0L9.41 9.23V6.9a.07.07 0 0 1 .03-.06l4.83-2.79a4.5 4.5 0 0 1 6.68 4.66zM8.31 12.86l-2.02-1.16a.08.08 0 0 1-.04-.06V6.07a4.5 4.5 0 0 1 7.38-3.45l-.14.08-4.78 2.76a.8.8 0 0 0-.39.68zm1.1-2.37 2.6-1.5 2.6 1.5v3l-2.6 1.5-2.6-1.5z"/>
  </svg>`,
  // Official Google Antigravity mark (LobeHub Icons)
  antigravity: `<svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" fill-rule="evenodd" aria-hidden="true">
    <path d="M21.751 22.607c1.34 1.005 3.35.335 1.508-1.508C17.73 15.74 18.904 1 12.037 1 5.17 1 6.342 15.74.815 21.1c-2.01 2.009.167 2.511 1.507 1.506 5.192-3.517 4.857-9.714 9.715-9.714 4.857 0 4.522 6.197 9.714 9.715z"/>
  </svg>`,
  // Official Google Gemini 4-point star (Simple Icons)
  "gemini-cli": `<svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81"/>
  </svg>`,
  // Official GitHub Copilot mark (Simple Icons)
  copilot: `<svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M23.922 16.997C23.061 18.492 18.063 22.02 12 22.02 5.937 22.02.939 18.492.078 16.997A.641.641 0 0 1 0 16.741v-2.869a.883.883 0 0 1 .053-.22c.372-.935 1.347-2.292 2.605-2.656.167-.429.414-1.055.644-1.517a10.098 10.098 0 0 1-.052-1.086c0-1.331.282-2.499 1.132-3.368.397-.406.89-.717 1.474-.952C7.255 2.937 9.248 1.98 11.978 1.98c2.731 0 4.767.957 6.166 2.093.584.235 1.077.546 1.474.952.85.869 1.132 2.037 1.132 3.368 0 .368-.014.733-.052 1.086.23.462.477 1.088.644 1.517 1.258.364 2.233 1.721 2.605 2.656a.841.841 0 0 1 .053.22v2.869a.641.641 0 0 1-.078.256Zm-11.75-5.992h-.344a4.359 4.359 0 0 1-.355.508c-.77.947-1.918 1.492-3.508 1.492-1.725 0-2.989-.359-3.782-1.259a2.137 2.137 0 0 1-.085-.104L4 11.746v6.585c1.435.779 4.514 2.179 8 2.179 3.486 0 6.565-1.4 8-2.179v-6.585l-.098-.104s-.033.045-.085.104c-.793.9-2.057 1.259-3.782 1.259-1.59 0-2.738-.545-3.508-1.492a4.359 4.359 0 0 1-.355-.508Zm2.328 3.25c.549 0 1 .451 1 1v2c0 .549-.451 1-1 1-.549 0-1-.451-1-1v-2c0-.549.451-1 1-1Zm-5 0c.549 0 1 .451 1 1v2c0 .549-.451 1-1 1-.549 0-1-.451-1-1v-2c0-.549.451-1 1-1Zm3.313-6.185c.136 1.057.403 1.913.878 2.497.442.544 1.134.938 2.344.938 1.573 0 2.292-.337 2.657-.751.384-.435.558-1.15.558-2.361 0-1.14-.243-1.847-.705-2.319-.477-.488-1.319-.862-2.824-1.025-1.487-.161-2.192.138-2.533.529-.269.307-.437.808-.438 1.578v.021c0 .265.021.562.063.893Zm-1.626 0c.042-.331.063-.628.063-.894v-.02c-.001-.77-.169-1.271-.438-1.578-.341-.391-1.046-.69-2.533-.529-1.505.163-2.347.537-2.824 1.025-.462.472-.705 1.179-.705 2.319 0 1.211.175 1.926.558 2.361.365.414 1.084.751 2.657.751 1.21 0 1.902-.394 2.344-.938.475-.584.742-1.44.878-2.497Z"/>
  </svg>`
};

function providerLogo(id) {
  if (PROVIDER_LOGO[id]) return PROVIDER_LOGO[id];
  if (String(id).startsWith("antigravity")) return PROVIDER_LOGO.antigravity;
  return "";
}

function pad2(n) {
  return String(n).padStart(2, "0");
}

function formatTokens(n) {
  if (!n || n <= 0) return null;
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M tok`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(0)}K tok`;
  return `${n} tok`;
}

function formatCountdown(resetsAtSec, nowSec) {
  if (!resetsAtSec) return "—";
  const diff = Math.max(0, resetsAtSec - nowSec);
  if (diff === 0) return "Sıfırlandı";
  const days = Math.floor(diff / 86400);
  const hours = Math.floor((diff % 86400) / 3600);
  const mins = Math.floor((diff % 3600) / 60);
  const secs = diff % 60;
  if (days > 0) return `${days}g ${hours}sa ${pad2(mins)}dk`;
  return `${pad2(hours)}:${pad2(mins)}:${pad2(secs)}`;
}

// Compact form for the mini bar: "2:32" (h:mm) so four tools fit on one strip.
function formatCountdownShort(resetsAtSec, nowSec) {
  if (!resetsAtSec) return "—";
  const diff = Math.max(0, resetsAtSec - nowSec);
  if (diff === 0) return "0:00";
  const hours = Math.floor(diff / 3600);
  const mins = Math.floor((diff % 3600) / 60);
  return `${hours}:${pad2(mins)}`;
}

function formatResetClock(resetsAtSec) {
  if (!resetsAtSec) return "";
  const d = new Date(resetsAtSec * 1000);
  const now = new Date();
  const sameDay =
    d.getFullYear() === now.getFullYear() &&
    d.getMonth() === now.getMonth() &&
    d.getDate() === now.getDate();
  const time = `${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
  return sameDay ? time : `${pad2(d.getDate())}.${pad2(d.getMonth() + 1)} ${time}`;
}

function formatStale(staleSec) {
  if (staleSec == null) return "kayıt yok";
  if (staleSec < 60) return `${staleSec}sn önce`;
  const mins = Math.floor(staleSec / 60);
  if (mins < 60) return `${mins}dk önce`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}sa önce`;
  return `${Math.floor(hours / 24)}g önce`;
}

function escapeHtml(str) {
  return String(str ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

const fmtPct = (n) => `${n}%`;
const clampPct = (v) => Math.min(100, Math.max(0, v));

// ---------------------------------------------------------------------------
// Theme: chosen in Settings only. Cached in localStorage so the inline script in
// index.html can paint the right theme before this module loads.

const THEMES = ["system", "light", "dark"];
const THEME_KEY = "tt-theme";
const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");

const resolveTheme = (t) => (t === "dark" || (t === "system" && darkQuery.matches) ? "dark" : "light");

function applyTheme(theme, { animate = false } = {}) {
  state.theme = THEMES.includes(theme) ? theme : "system";
  try {
    localStorage.setItem(THEME_KEY, state.theme);
  } catch {
    // storage unavailable: the inline script falls back to the system theme
  }
  document.querySelectorAll('input[name="theme"]').forEach((r) => {
    r.checked = r.value === state.theme;
  });
  const next = resolveTheme(state.theme);
  if (document.documentElement.getAttribute("data-theme") === next) return;
  const swap = () => document.documentElement.setAttribute("data-theme", next);
  if (animate) withViewTransition(swap);
  else swap();
}

darkQuery.addEventListener("change", () => {
  if (state.theme === "system") applyTheme("system", { animate: true });
});

// ---------------------------------------------------------------------------
// Settings are applied locally first, then saved, so controls react instantly.

function patchSettings(partial) {
  if (!state.snapshot) return;
  renderSnapshot({ ...state.snapshot, settings: { ...state.snapshot.settings, ...partial } });
}

async function saveSettingsPatch(partial) {
  patchSettings(partial);
  try {
    const snap = await invoke("update_settings", { payload: partial });
    if (snap) renderSnapshot(snap);
    return true;
  } catch {
    return false;
  }
}

function applyCompact(isCompact) {
  state.compact = Boolean(isCompact);
  document.documentElement.classList.toggle("is-compact", state.compact);
  document.body.classList.toggle("is-compact", state.compact);
  els.miniBar.hidden = !state.compact;
}

// ---------------------------------------------------------------------------
// Quota meters (one per window, two per tool row)

function createMeter(short) {
  const el = document.createElement("div");
  el.className = "col-meter";
  el.innerHTML = `
    <span class="meter-label"></span>
    <div class="meter-top">
      <span class="meter-value tone-neutral">—</span>
      <span class="meter-countdown"></span>
    </div>
    <div class="bar-track" role="progressbar" aria-valuemin="0" aria-valuemax="100">
      <div class="bar-fill" style="transform: scaleX(0)"></div>
    </div>
    <div class="meter-foot" hidden></div>`;
  el.querySelector(".meter-label").textContent = short;
  return el;
}

function updateMeter(el, win = {}, { label, nowSec, prefs, isNew }) {
  const valueEl = el.querySelector(".meter-value");
  const usage = shownUsage(win);
  const tone = windowTone(win, prefs);
  setTone(valueEl, tone);
  if (usage != null) animateNumber(valueEl, Math.round(usage), fmtPct, { from: isNew ? 0 : undefined });
  else setStaticText(valueEl, "—");

  const cd = el.querySelector(".meter-countdown");
  if (win.resetsAt) {
    let span = cd.querySelector(".countdown");
    if (!span) {
      cd.textContent = "";
      span = document.createElement("span");
      span.className = "countdown";
      cd.append(span);
    }
    span.dataset.resetsAt = win.resetsAt;
    span.textContent = formatCountdown(win.resetsAt, nowSec);
  } else {
    cd.textContent = win.state === "idle_reset" ? "Hazır" : "—";
  }

  const fill = clampPct(win.usedPct ?? win.elapsedPct ?? 0);
  const track = el.querySelector(".bar-track");
  const bar = el.querySelector(".bar-fill");
  // With colours off, bars keep the pace-status colour they always had.
  bar.className = `bar-fill ${prefs.mode === "off" ? `sev-${win.severity || "muted"}` : `tone-${tone}`}`;
  bar.style.transform = `scaleX(${fill / 100})`;
  track.setAttribute("aria-label", label);
  track.setAttribute("aria-valuenow", String(Math.round(fill)));

  const foot = el.querySelector(".meter-foot");
  foot.hidden = !win.resetsAt;
  foot.textContent = win.resetsAt ? `Sıfırlama ${formatResetClock(win.resetsAt)}` : "";
}

function buildTelemetrySummary(p) {
  const parts = [];
  if (p.meta?.sessions5h != null) parts.push(`5s: ${p.meta.sessions5h} oturum`);
  if (p.meta?.sessions7d != null) parts.push(`7g: ${p.meta.sessions7d} oturum`);
  if (p.meta?.recentSessions5h != null) parts.push(`5s: ${p.meta.recentSessions5h} oturum`);
  if (p.meta?.recentSessions7d != null) parts.push(`7g: ${p.meta.recentSessions7d} oturum`);
  const tok = formatTokens(p.meta?.tokens7d || p.meta?.recentTokens || p.meta?.totalTokens);
  if (tok) parts.push(tok);
  return parts.join(" · ");
}

function pickRowSeverity(p) {
  const order = ["critical_burn", "burn", "danger", "caution", "surplus", "ok", "info", "neutral", "muted"];
  const s5 = p.fiveHour?.severity || "muted";
  const s7 = p.sevenDay?.severity || "muted";
  const win = order.indexOf(s5) <= order.indexOf(s7) ? p.fiveHour : p.sevenDay;
  return { severity: win?.severity || "muted", label: win?.statusLabel || "—" };
}

const STATUS_LABEL = {
  critical_burn: "Hemen harca",
  burn: "Harca",
  danger: "Limite yakın",
  caution: "Hızlı tükeniyor",
  surplus: "Bol alan"
};

function statusLabelFor(p, severity, isProtectedIdle) {
  const d = dictFor(state.snapshot?.settings?.language);
  if (p.sourceType === "awaiting") return d.quotaPendingLabel;
  if (p.isStale) return d.quotaStaleLabel;
  if (isProtectedIdle) return "Boşa yakma";
  if (STATUS_LABEL[severity]) return STATUS_LABEL[severity];
  if (p.fiveHour?.state === "awaiting_data") return d.quotaPendingLabel;
  return p.fiveHour?.state === "idle_reset" ? "Hazır" : "Dengede";
}

// ---------------------------------------------------------------------------
// Tool rows

function createRow(p) {
  const el = document.createElement("article");
  el.className = "provider-row";
  el.innerHTML = `
    <div class="col-id">
      <div class="tool-logo" aria-hidden="true"></div>
      <div class="id-copy">
        <h3 class="provider-name"></h3>
        <div class="provider-meta"></div>
      </div>
    </div>`;
  el.querySelector(".tool-logo").innerHTML = providerLogo(p.id) || "•";
  const status = document.createElement("div");
  status.className = "col-status";
  status.innerHTML = `<span class="state"></span><span class="reset-credit-pill" hidden></span><span class="reset-credit-exp" hidden></span>`;
  const primaryLabel = p.meta?.primaryLabel || "5 saatlik";
  const secondaryLabel = p.meta?.secondaryLabel || "Haftalık";
  el.append(createMeter(primaryLabel), createMeter(secondaryLabel), status);
  return el;
}

function updateRow(el, p, { isNew }, ctx) {
  el.querySelector(".provider-name").textContent = p.name;
  el.querySelector(".provider-meta").textContent = [
    p.updatedAt ? formatStale(p.staleSec) : "Veri bekleniyor",
    p.model && !p.name.includes(p.model) ? p.model : null,
    p.meta?.syncHint || null
  ]
    .filter(Boolean)
    .join(" · ");

  const primaryLabel = p.meta?.primaryLabel || "5 saatlik";
  const secondaryLabel = p.meta?.secondaryLabel || "Haftalık";
  const [m5, m7] = el.querySelectorAll(".col-meter");
  m5.querySelector(".meter-label").textContent = primaryLabel;
  m7.querySelector(".meter-label").textContent = secondaryLabel;
  updateMeter(m5, p.fiveHour, { label: `${p.name} ${primaryLabel.toLowerCase()} kota`, isNew, ...ctx });
  updateMeter(m7, p.sevenDay, { label: `${p.name} ${secondaryLabel.toLowerCase()} kota`, isNew, ...ctx });

  const badge = pickRowSeverity(p);
  const stateEl = el.querySelector(".state");
  stateEl.className = `state sev-${badge.severity}`;
  stateEl.textContent = statusLabelFor(p, badge.severity, ctx.protectedIdleIds.includes(p.id));

  const rcEl = el.querySelector(".reset-credit-pill");
  const rcExpEl = el.querySelector(".reset-credit-exp");
  const rc = p.resetCredits;
  if (rcEl && rc && rc.available > 0) {
    const d = dictFor(state.snapshot?.settings?.language);
    const alert = p.resetCreditAlert;
    rcEl.hidden = false;
    rcEl.textContent = `↻ ${d.resetCreditPillFmt(rc.available)}`;
    rcEl.className = `reset-credit-pill${
      alert?.level === "critical" ? " is-danger" : alert ? " is-warn" : ""
    }`;
    const src = rc.source === "auto" ? d.resetCreditAuto : d.resetCreditManual;
    const expClock = rc.earliestExpiresAt ? formatResetClock(rc.earliestExpiresAt) : "";
    rcEl.title = expClock ? `${src} · ${expClock}` : src;

    if (rcExpEl && rc.earliestExpiresAt) {
      const remSec = Math.max(0, rc.earliestExpiresAt - ctx.nowSec);
      const remDays = Math.floor(remSec / 86400);
      const remHours = Math.max(1, Math.ceil(remSec / 3600));
      const dt = new Date(rc.earliestExpiresAt * 1000);
      const dateStr = remDays >= 2 ? `${pad2(dt.getDate())}.${pad2(dt.getMonth() + 1)}` : expClock;
      rcExpEl.hidden = false;
      rcExpEl.textContent = d.resetCreditExpFmt(remDays, remHours, dateStr);
      rcExpEl.className = `reset-credit-exp${
        alert?.level === "critical" ? " is-danger" : alert ? " is-warn" : ""
      }`;
      rcExpEl.title = `${src} · ${expClock}`;
    } else if (rcExpEl) {
      rcExpEl.hidden = true;
    }
  } else {
    if (rcEl) rcEl.hidden = true;
    if (rcExpEl) rcExpEl.hidden = true;
  }
}

// ---------------------------------------------------------------------------
// Mini bar

function createChip(p) {
  const el = document.createElement("span");
  el.className = "mini-chip tone-neutral";
  el.innerHTML = `
    <span class="mini-logo" aria-hidden="true"></span>
    <span class="mini-chip-name" hidden></span>
    <span class="mini-chip-val">
      <span class="mini-pct"></span><span class="mini-sep" aria-hidden="true">·</span><span class="countdown" data-short="1"></span><span class="mini-text"></span>
    </span>`;
  el.querySelector(".mini-logo").innerHTML = providerLogo(p.id);
  return el;
}

function updateChip(el, p, { isNew }, { nowSec, prefs }) {
  const d = dictFor(state.snapshot?.settings?.language);
  el.title = p.isStale ? `${p.name} · ${d.quotaStaleLabel}` : p.name;
  const name = p.id.startsWith("antigravity-") && p.model ? p.model.charAt(0) : "";
  const nameEl = el.querySelector(".mini-chip-name");
  nameEl.hidden = !name;
  nameEl.textContent = name;
  setTone(el, providerTone(p, prefs));

  const w5 = p.fiveHour || {};
  const pctEl = el.querySelector(".mini-pct");
  const sepEl = el.querySelector(".mini-sep");
  const cdEl = el.querySelector(".countdown");
  const textEl = el.querySelector(".mini-text");

  const showCountdown = !p.isStale && w5.state !== "idle_reset" && Boolean(w5.resetsAt);
  const showPct = showCountdown && w5.usedPct != null;
  pctEl.hidden = !showPct;
  sepEl.hidden = !showPct;
  cdEl.hidden = !showCountdown;
  textEl.hidden = showCountdown;

  if (showPct) animateNumber(pctEl, Math.round(w5.usedPct), fmtPct, { from: isNew ? 0 : undefined });
  else setStaticText(pctEl, "");
  if (showCountdown) {
    cdEl.dataset.resetsAt = w5.resetsAt;
    cdEl.textContent = formatCountdownShort(w5.resetsAt, nowSec);
  } else {
    delete cdEl.dataset.resetsAt;
    textEl.textContent = p.sourceType === "awaiting" ? d.quotaPendingLabel
      : p.isStale ? d.quotaStaleLabel : w5.state === "idle_reset" ? "Hazır" : d.quotaPendingLabel;
  }
}

// The mini bar window is exactly as wide as its content. A ResizeObserver catches
// every change (tools added, digits growing) and the backend resizes the window,
// keeping its right edge fixed.
let lastMiniWidth = 0;
let miniResizeFrame = 0;
function syncMiniWidth() {
  miniResizeFrame = 0;
  if (!state.compact || LABEL !== "minibar") return;
  const width = Math.ceil(els.miniBar.offsetWidth); // layout width, ignores transforms
  if (!width || width === lastMiniWidth) return;
  lastMiniWidth = width;
  invoke("resize_minibar", { width }).catch(() => {});
}
new ResizeObserver(() => {
  if (!miniResizeFrame) miniResizeFrame = requestAnimationFrame(syncMiniWidth);
}).observe(els.miniBar);

// Mini bar pagination: keeps the strip compact by showing 2 tools at a time and
// rotating smoothly on an interval (pausing while hovered).
const MINI_PAGE_SIZE = 2;
const MINI_ROTATE_MS = 4500;
const MINI_SWAP_MS = 170;
const miniPager = {
  providers: [],
  page: 0,
  hovered: false,
  timer: 0,
  swapTimer: 0,
  nowSec: 0,
  prefs: null
};

function renderMiniPage(animate = false) {
  const list = miniPager.providers;
  const pageCount = Math.max(1, Math.ceil(list.length / MINI_PAGE_SIZE));
  miniPager.page = miniPager.page % pageCount;
  const start = miniPager.page * MINI_PAGE_SIZE;
  const slice = list.slice(start, start + MINI_PAGE_SIZE);

  const commit = () => {
    reconcileKeyed(els.miniBarItems, slice, {
      key: (p) => p.id,
      create: createChip,
      update: (el, p, info) => updateChip(el, p, info, { nowSec: miniPager.nowSec, prefs: miniPager.prefs })
    });
    if (els.miniBarDots) {
      els.miniBarDots.hidden = pageCount <= 1;
      if (pageCount > 1) {
        if (els.miniBarDots.childElementCount !== pageCount) {
          els.miniBarDots.innerHTML = Array.from(
            { length: pageCount },
            (_, idx) => `<button type="button" class="mini-dot" data-page="${idx}" aria-label="Sayfa ${idx + 1}"></button>`
          ).join("");
        }
        [...els.miniBarDots.children].forEach((dot, idx) => {
          dot.classList.toggle("is-active", idx === miniPager.page);
        });
      }
    }
    syncMiniWidth();
  };

  if (!animate || prefersReducedMotion()) {
    els.miniBarItems.dataset.slide = "in";
    commit();
    return;
  }

  clearTimeout(miniPager.swapTimer);
  els.miniBarItems.dataset.slide = "out";
  miniPager.swapTimer = setTimeout(() => {
    commit();
    els.miniBarItems.dataset.slide = "enter";
    void els.miniBarItems.offsetWidth;
    requestAnimationFrame(() => {
      els.miniBarItems.dataset.slide = "in";
    });
  }, MINI_SWAP_MS);
}

function scheduleMiniRotate() {
  clearInterval(miniPager.timer);
  const pageCount = Math.ceil(miniPager.providers.length / MINI_PAGE_SIZE);
  if (pageCount <= 1) return;
  miniPager.timer = setInterval(() => {
    if (!state.compact || miniPager.hovered || document.hidden) return;
    const count = Math.ceil(miniPager.providers.length / MINI_PAGE_SIZE);
    if (count <= 1) return;
    miniPager.page = (miniPager.page + 1) % count;
    renderMiniPage(true);
  }, MINI_ROTATE_MS);
}

els.miniBar.addEventListener("mouseenter", () => {
  miniPager.hovered = true;
});
els.miniBar.addEventListener("mouseleave", () => {
  miniPager.hovered = false;
});
els.miniBar.addEventListener(
  "wheel",
  (ev) => {
    const count = Math.ceil(miniPager.providers.length / MINI_PAGE_SIZE);
    if (count <= 1) return;
    ev.preventDefault();
    const dir = ev.deltaY >= 0 ? 1 : -1;
    miniPager.page = (miniPager.page + dir + count) % count;
    renderMiniPage(true);
    scheduleMiniRotate();
  },
  { passive: false }
);
els.miniBarDots?.addEventListener("click", (ev) => {
  const btn = ev.target.closest("button[data-page]");
  if (!btn) return;
  const target = Number(btn.dataset.page);
  if (Number.isNaN(target) || target === miniPager.page) return;
  miniPager.page = target;
  renderMiniPage(true);
  scheduleMiniRotate();
});

// Enter/exit: the OS window shows and hides instantly, so the content scales and
// fades in once it is on screen, and fades out before the window is hidden.
const MINI_EXIT_MS = 160;
function setMiniPose(pose) {
  els.miniBar.dataset.state = pose;
}
function enterMini() {
  setMiniPose("out");
  void els.miniBar.offsetWidth;
  requestAnimationFrame(() => setMiniPose("in"));
}
function exitMiniThen(action) {
  setMiniPose("out");
  setTimeout(action, prefersReducedMotion() ? 0 : MINI_EXIT_MS);
}

// ---------------------------------------------------------------------------

function renderInsights(insights, cfg = {}) {
  if (!insights) return;
  const { hourlyBuckets = [], peakWindow, efficiency, history = [] } = insights;
  const lang = cfg.language || "tr";
  const cur = cfg.currency || "TRY";
  const sym = currencySymbol(cur);
  const d = dictFor(lang);

  const maxVal = Math.max(1, ...hourlyBuckets);
  const inPeak = (h) => {
    if (peakWindow?.startHour == null) return false;
    for (let o = 0; o < 5; o++) {
      if ((peakWindow.startHour + o) % 24 === h) return true;
    }
    return false;
  };

  els.rhythmBars.innerHTML = hourlyBuckets
    .map((val, h) => {
      const pct = val > 0 ? Math.max(16, Math.round((val / maxVal) * 100)) : 8;
      return `<div class="rhythm-bar ${inPeak(h) ? "in-peak" : ""}" style="height:${pct}%" title="${pad2(h)}:00 · ${val} kayıt"></div>`;
    })
    .join("");

  if (peakWindow?.startHour != null) {
    els.peakWindowLabel.textContent = `En verimli 5s blok: ${pad2(peakWindow.startHour)}:00–${pad2(peakWindow.endHour)}:00 (%${peakWindow.sharePct} yoğunluk)`;
  } else {
    els.peakWindowLabel.textContent = "Yeterli 7 günlük kayıt yok";
  }

  if (efficiency?.efficiencyPct != null) {
    animateNumber(els.effPct, Math.round(efficiency.efficiencyPct), (n) => `%${n}`);
    if (els.pnlProfitWeek) {
      els.pnlProfitWeek.textContent = `~${sym}${efficiency.weeklyUtilizedTry}`;
      els.pnlProfitMonth.textContent = `${d.monthlyEst} ${sym}${efficiency.monthlyUtilizedTry ?? Math.round(efficiency.weeklyUtilizedTry * 4.33)}`;
    }
    if (els.pnlLossWeek) {
      els.pnlLossWeek.textContent = `~${sym}${efficiency.weeklyUnusedTry}`;
      els.pnlLossMonth.textContent = `${d.monthlyEst} ${sym}${efficiency.monthlyUnusedTry ?? Math.round(efficiency.weeklyUnusedTry * 4.33)}`;
    }
    if (els.pnlBudgetSub) {
      els.pnlBudgetSub.textContent = d.budgetFmt(
        sym,
        efficiency.weeklyTotalTry,
        efficiency.monthlyTotalTry ?? Math.round(efficiency.weeklyTotalTry * 4.33)
      );
    }
    els.effSummary.textContent = d.effSummaryFmt(sym, efficiency.efficiencyPct, efficiency.weeklyUnusedTry);
  } else {
    setStaticText(els.effPct, "—");
    if (els.pnlProfitWeek) {
      els.pnlProfitWeek.textContent = "—";
      els.pnlProfitMonth.textContent = "";
    }
    if (els.pnlLossWeek) {
      els.pnlLossWeek.textContent = "—";
      els.pnlLossMonth.textContent = "";
    }
    if (els.pnlBudgetSub) els.pnlBudgetSub.textContent = "";
    els.effSummary.textContent = d.effEmpty;
  }

  const perTool = efficiency?.perTool || [];
  if (els.pnlBreakdownWrap && els.pnlBreakdown) {
    els.pnlBreakdownWrap.hidden = perTool.length === 0;
    els.pnlBreakdown.innerHTML = perTool
      .map(
        (row) => `
      <div class="pnl-row">
        <div class="pnl-row-id">
          <span class="pnl-row-logo" aria-hidden="true">${providerLogo(row.id) || "•"}</span>
          <div>
            <div class="pnl-row-name">${escapeHtml(row.name)}</div>
            <div class="pnl-row-meta">${sym}${row.monthlyCostTry}${d.perMonth} · ${sym}${row.weeklyCostTry}${d.perWeek}</div>
          </div>
        </div>
        <div class="pnl-row-pct">%${row.usedPct}</div>
        <div class="pnl-row-val tone-ok">
          <div>~${sym}${row.weeklyUtilizedTry}<span class="pnl-unit">${d.perWeek}</span></div>
          <div class="pnl-row-sub">~${sym}${row.monthlyUtilizedTry}${d.perMonth}</div>
        </div>
        <div class="pnl-row-val tone-danger">
          <div>~${sym}${row.weeklyUnusedTry}<span class="pnl-unit">${d.perWeek}</span></div>
          <div class="pnl-row-sub">~${sym}${row.monthlyUnusedTry}${d.perMonth}</div>
        </div>
      </div>`
      )
      .join("");
  }

  if (els.pnlHistoryWrap && els.pnlHistory) {
    els.pnlHistoryWrap.hidden = history.length === 0;
    els.pnlHistory.innerHTML = history
      .map((item) => {
        const hs = currencySymbol(item.currency || cur);
        const pct = Math.max(0, Math.min(100, item.efficiencyPct || 0));
        return `
        <div class="hist-col" title="${escapeHtml(item.weekKey)} · %${pct} (${d.pnlColProfit}: ~${hs}${item.weeklyUtilized} / ${d.pnlColLoss}: ~${hs}${item.weeklyUnused})">
          <div class="hist-pct">%${pct}</div>
          <div class="hist-track">
            <div class="hist-fill" style="height:${Math.max(8, pct)}%"></div>
          </div>
          <div class="hist-week">${escapeHtml(item.weekKey.replace(/^\d{4}-/, ""))}</div>
        </div>`;
      })
      .join("");
  }
}

function renderSnapshot(snapshot) {
  const isFirst = !state.snapshot;
  state.snapshot = snapshot;
  const nowSec = Math.floor(Date.now() / 1000);
  const cfg = snapshot.settings || {};
  const prefs = readPrefs(cfg);

  applyTheme(cfg.theme || "system", { animate: !isFirst });
  applyStaticI18n(cfg.language || "tr", cfg.currency || "TRY");
  document.querySelectorAll('input[name="language"]').forEach((r) => {
    r.checked = r.value === (cfg.language || "tr");
  });
  document.querySelectorAll('input[name="currency"]').forEach((r) => {
    r.checked = r.value === (cfg.currency || "TRY");
  });
  applyCompact(state.compact);

  state.syncedAt = snapshot.generatedAt * 1000;
  renderLastSync();
  els.thresholdSummary.textContent = `Uyarı: pencere bitmeden ${cfg.burnAlertMinutes ?? 75} dk önce, kullanım %${cfg.burnUnderuseMaxPct ?? 60} altındaysa · Bildirim ${cfg.toastEnabled ? "açık" : "kapalı"}`;

  const rec = snapshot.recommendation;
  els.actionBanner.className = `verdict tone-${rec.tone || "ok"}`;
  els.actionBadge.textContent =
    rec.alertCount > 0 ? `${rec.alertCount} uyarı` : rec.tone === "ok" ? "Dengede" : "Öneri";

  const activeMini = snapshot.providers.filter((p) => p.sourceType !== "awaiting");
  miniPager.providers = activeMini.length ? activeMini : snapshot.providers;
  miniPager.nowSec = nowSec;
  miniPager.prefs = prefs;
  renderMiniPage(false);
  scheduleMiniRotate();
  renderTools(snapshot.tools || [], cfg.disabledTools || []);
  renderUpdateBanner(snapshot.updateAvailable);
  renderTasksTabSummary(snapshot);
  nav.syncIndicator({ immediate: true });
  if (!state.compact) renderTasks(snapshot);
  syncAppearanceControls(cfg, prefs);

  if (!snapshot.providers.length) {
    els.actionHeadline.textContent = "Takip edilecek araç bulunamadı.";
    els.actionDetail.textContent =
      "Claude Code, Codex veya Antigravity kurulunca burada kendiliğinden görünür. Kapattığın araçları Ayarlar > Araçlar bölümünden yeniden açabilirsin.";
    els.providersGrid.innerHTML = `<p class="empty-tools">Şu an kotası okunan bir araç yok.</p>`;
    renderInsights(snapshot.insights, cfg);
    populateSettingsForm(cfg);
    return;
  }
  els.actionHeadline.textContent = rec.headline;
  els.actionDetail.textContent = rec.action;

  const rowCtx = { nowSec, prefs, protectedIdleIds: rec.protectedIdleIds || [] };
  reconcileKeyed(els.providersGrid, snapshot.providers, {
    key: (p) => p.id,
    attr: "data-provider",
    create: createRow,
    update: (el, p, info) => updateRow(el, p, info, rowCtx)
  });

  renderInsights(snapshot.insights, cfg);
  populateSettingsForm(cfg);
}

const nav = initNav({
  navEl: document.getElementById("top-nav"),
  sentinelEl: document.getElementById("nav-sentinel"),
  tabsEl: document.getElementById("view-tabs")
});

function setView(view) {
  if (!["quotas", "tasks", "efficiency"].includes(view)) return;
  state.view = view;
  document.querySelectorAll(".view-tab").forEach((btn) => {
    const active = btn.dataset.view === view;
    btn.setAttribute("aria-selected", String(active));
  });
  document.querySelectorAll(".view-panel").forEach((panel) => {
    panel.hidden = panel.dataset.viewPanel !== view;
  });
  nav.syncIndicator();
}

document.querySelectorAll(".view-tab").forEach((btn) => {
  btn.addEventListener("click", () => setView(btn.dataset.view));
});
els.quotaTaskHint?.addEventListener("click", () => setView("tasks"));

function renderTasksTabSummary(snapshot) {
  const openTasks = (snapshot.tasks || []).filter((t) => !t.doneAt);
  const suggestions = snapshot.taskSuggestions || [];
  if (els.tasksTabBadge) {
    const count = suggestions.length || openTasks.length;
    els.tasksTabBadge.hidden = count === 0;
    els.tasksTabBadge.textContent = String(count);
    els.tasksTabBadge.classList.toggle("is-alert", suggestions.length > 0);
  }
  if (els.quotaTaskHint && els.quotaTaskHintText) {
    const top = suggestions[0];
    const matched = top && (snapshot.tasks || []).find((t) => t.id === top.taskId);
    if (top && matched) {
      els.quotaTaskHint.hidden = false;
      els.quotaTaskHintText.textContent = `Şimdi başlanabilir: ${matched.title} (${top.context})`;
    } else {
      els.quotaTaskHint.hidden = true;
    }
  }
}

function renderUpdateBanner(upd) {
  if (!els.updateBanner) return;
  if (!upd || !upd.version) {
    els.updateBanner.hidden = true;
    return;
  }
  els.updateBanner.hidden = false;
  els.updateText.textContent = `Yeni sürüm hazır: Burnrate v${upd.version}`;
  if (upd.url) els.updateLink.dataset.href = upd.url;
}

function renderTools(tools, disabled) {
  const tracked = tools.filter((t) => t.tracked);
  const others = tools.filter((t) => !t.tracked && t.installed);

  els.otherTools.hidden = others.length === 0;
  els.otherTools.textContent = others.length
    ? `Bilgisayarında ayrıca bulundu: ${others.map((t) => t.name).join(", ")}. Bunların kotası henüz okunamıyor.`
    : "";

  // Don't rebuild while the user is clicking a switch inside the list.
  if (els.toolsList.contains(document.activeElement)) return;
  const row = (t) => {
    const on = t.installed && !disabled.includes(t.id);
    const note = t.tracked
      ? t.installed
        ? `Bulundu · ${t.foundAt || ""}`
        : "Bu bilgisayarda bulunamadı"
      : "Bulundu · kota takibi henüz yok";
    const control = t.tracked
      ? `<input type="checkbox" class="switch" data-tool="${escapeHtml(t.id)}" aria-label="${escapeHtml(t.name)} takibi" ${on ? "checked" : ""} ${t.installed ? "" : "disabled"} />`
      : "";
    return `
      <li class="${t.installed ? "" : "is-missing"}">
        <span class="tool-logo" aria-hidden="true">${providerLogo(t.id)}</span>
        <span class="tl-copy">
          <span class="tl-name">${escapeHtml(t.name)}</span>
          <span class="tl-note">${escapeHtml(note)}</span>
        </span>
        ${control}
      </li>`;
  };
  els.toolsList.innerHTML = [...tracked, ...others].map(row).join("");
}

const RESET_CREDIT_TOOLS = [
  ["claude", "Claude"],
  ["codex", "Codex"],
  ["antigravity", "Antigravity"]
];

function unixToDateInput(ts) {
  if (!ts) return "";
  const d = new Date(ts * 1000);
  if (Number.isNaN(d.getTime())) return "";
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

function dateInputToEndOfDayUnix(val) {
  if (!val || typeof val !== "string") return null;
  const parts = val.split("-").map(Number);
  if (parts.length !== 3 || parts.some(Number.isNaN)) return null;
  const d = new Date(parts[0], parts[1] - 1, parts[2], 23, 59, 59);
  const ts = Math.floor(d.getTime() / 1000);
  return Number.isFinite(ts) && ts > 0 ? ts : null;
}

function populateSettingsForm(settings) {
  if (!settings) return;
  for (const [key, val] of Object.entries(settings)) {
    const input = document.getElementById(`set-${key}`);
    if (!input) continue;
    if (input.type === "checkbox") {
      input.checked = Boolean(val);
    } else if (document.activeElement !== input) {
      input.value = val;
    }
  }
  const manual = settings.manualResetCredits || {};
  for (const [id] of RESET_CREDIT_TOOLS) {
    const entry = manual[id];
    const countEl = document.getElementById(`set-resetCount-${id}`);
    const expEl = document.getElementById(`set-resetExp-${id}`);
    if (countEl && document.activeElement !== countEl) {
      countEl.value = entry?.count ?? 0;
    }
    if (expEl && document.activeElement !== expEl) {
      expEl.value = unixToDateInput(entry?.expiresAt);
    }
  }
}

// ---------------------------------------------------------------------------
// Settings > Görünüm > Yüzde renkleri

const COLOR_HELP = {
  threshold: "Kullanılan yüzde eşiği geçince renk değişir; altında yeşil kalır.",
  status: "Satırdaki Durum ile aynı renk: kullanım hızına bakar, az kullanım yeşildir.",
  off: "Yüzdeler renksiz gösterilir; çubuklar durum rengini korur."
};

function renderTonePreview(prefs) {
  let samples;
  if (prefs.mode === "status") {
    samples = [["Bol alan", "ok"], ["Hızlı tükeniyor", "warn"], ["Limite yakın", "danger"]];
  } else {
    samples = [Math.max(0, prefs.warnPct - 30), prefs.warnPct, prefs.dangerPct].map((v) => [
      `${v}%`,
      prefs.mode === "off" ? "neutral" : toneFromUsage(v, prefs)
    ]);
  }
  els.tonePreview.innerHTML = samples
    .map(([text, tone]) => `<span class="tone-${tone}">${escapeHtml(text)}</span>`)
    .join("");
}

function syncAppearanceControls(cfg, prefs) {
  document.querySelectorAll('input[name="numberColorMode"]').forEach((r) => {
    r.checked = r.value === prefs.mode;
  });
  els.numColorThresholds.hidden = prefs.mode !== "threshold";
  els.numColorHelp.textContent = COLOR_HELP[prefs.mode];
  renderTonePreview(prefs);
}

// Live preview while typing a threshold, before it is saved.
[els.warnInput, els.dangerInput].forEach((input) =>
  input.addEventListener("input", () => {
    const prefs = readPrefs({
      numberColorMode: "threshold",
      numberWarnPct: Number(els.warnInput.value),
      numberDangerPct: Number(els.dangerInput.value)
    });
    renderTonePreview(prefs);
  })
);

function tickCountdowns() {
  const nowSec = Math.floor(Date.now() / 1000);
  document.querySelectorAll(".countdown[data-resets-at]").forEach((el) => {
    const target = Number(el.getAttribute("data-resets-at"));
    const text = el.dataset.short ? formatCountdownShort(target, nowSec) : formatCountdown(target, nowSec);
    if (el.textContent !== text) el.textContent = text;
  });
}

function setConnection(status, label) {
  els.connPill.className = `conn ${status}`;
  els.connText.textContent = label;
}

// "şimdi", "3 dk önce"; past an hour, the clock time. The exact time sits in the tooltip.
function renderLastSync() {
  if (!state.syncedAt) return;
  const d = new Date(state.syncedAt);
  const mins = Math.floor((Date.now() - state.syncedAt) / 60_000);
  const clock = `${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
  els.lastSync.textContent = mins < 1 ? "şimdi" : mins < 60 ? `${mins} dk önce` : clock;
  els.connPill.title = `Son yenileme ${clock}:${pad2(d.getSeconds())}`;
}
setInterval(renderLastSync, 15_000);

async function initRealtime() {
  applyCompact(state.compact);
  if (LABEL === "minibar") {
    T.event
      .listen("minibar-visibility", ({ payload }) => (payload ? enterMini() : setMiniPose("out")))
      .catch(() => {});
    currentWin
      .isVisible()
      .then((visible) => visible && enterMini())
      .catch(() => enterMini());
  }
  try {
    await T.event.listen("snapshot", (ev) => {
      setConnection("live", "Canlı");
      if (ev.payload) renderSnapshot(ev.payload);
    });
    const initial = await invoke("get_snapshot");
    if (initial) {
      setConnection("live", "Canlı");
      renderSnapshot(initial);
    }
  } catch {
    setConnection("error", "Bağlantı hatası");
  }
}

// Exact data on open: whenever a window gains focus, ask the backend for a forced
// refresh (the backend rate-limits forced refreshes, so this is safe to call often).
let lastFocusRefresh = 0;
function refreshOnFocus() {
  const now = Date.now();
  if (now - lastFocusRefresh < 30_000) return;
  lastFocusRefresh = now;
  invoke("refresh")
    .then((snap) => snap && renderSnapshot(snap))
    .catch(() => {});
}
currentWin.onFocusChanged(({ payload: focused }) => {
  if (focused) refreshOnFocus();
}).catch(() => {});
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible") refreshOnFocus();
});

// Controls
els.btnCompact.addEventListener("click", () => {
  invoke("show_minibar").catch(() => {});
});
els.btnExpand.addEventListener("click", () => {
  invoke("show_main").catch(() => {});
});
els.btnCloseMini?.addEventListener("click", () => {
  exitMiniThen(() => invoke("hide_minibar").catch(() => {}));
});
// Drag to move; double-click opens the panel. Dragging swallows dblclick on Windows,
// so the second press of a double-click is detected on mousedown instead.
els.miniBar.addEventListener("mousedown", (ev) => {
  if (ev.button !== 0 || ev.target.closest("button")) return;
  if (ev.detail === 2) {
    invoke("show_main").catch(() => {});
    return;
  }
  currentWin.startDragging().catch(() => {});
});

async function manualRefresh() {
  if (els.btnRefresh.disabled) return;
  els.btnRefresh.disabled = true;
  els.btnRefresh.classList.add("is-spinning");
  // Keep the spin on screen for at least one turn so a fast refresh still reads as one.
  const minSpin = new Promise((r) => setTimeout(r, 700));
  try {
    const snap = await invoke("refresh");
    setConnection("live", "Canlı");
    if (snap) renderSnapshot(snap);
  } catch {
    setConnection("error", "Yenilenemedi");
  } finally {
    await minSpin;
    els.btnRefresh.classList.remove("is-spinning");
    els.btnRefresh.disabled = false;
  }
}
els.btnRefresh.addEventListener("click", manualRefresh);

document.querySelectorAll('input[name="theme"]').forEach((radio) => {
  radio.addEventListener("change", () => {
    if (!radio.checked) return;
    applyTheme(radio.value, { animate: true });
    saveSettingsPatch({ theme: radio.value });
  });
});

els.toolsList.addEventListener("change", async (ev) => {
  const input = ev.target.closest("input[data-tool]");
  if (!input) return;
  const current = state.snapshot?.settings?.disabledTools || [];
  const id = input.dataset.tool;
  const next = input.checked ? current.filter((x) => x !== id) : [...new Set([...current, id])];
  input.disabled = true;
  try {
    const snap = await invoke("update_settings", { payload: { disabledTools: next } });
    input.blur();
    if (snap) renderSnapshot(snap);
  } finally {
    input.disabled = false;
  }
});

els.autostart.addEventListener("change", async () => {
  try {
    els.autostart.checked = await invoke("set_autostart", { enabled: els.autostart.checked });
  } catch {
    els.autostart.checked = !els.autostart.checked;
  }
});

document.addEventListener("click", (ev) => {
  const link = ev.target.closest("[data-href]");
  if (link) invoke("open_url", { url: link.dataset.href }).catch(() => {});
});

// Settings drawer: slides in on a spring, slides out a little faster (Apple dismisses
// faster than it presents). Opening again mid-close simply reverses the transition.
let drawerHideTimer = 0;
function toggleDrawer(open) {
  clearTimeout(drawerHideTimer);
  els.btnSettings.setAttribute("aria-expanded", String(open));
  if (open) {
    els.drawer.hidden = false;
    void els.drawer.offsetWidth;
    els.drawer.dataset.open = "";
    els.settingsFeedback.textContent = "";
    invoke("get_autostart").then((on) => (els.autostart.checked = Boolean(on))).catch(() => {});
    els.btnCloseDrawer.focus({ preventScroll: true });
    return;
  }
  if (els.drawer.hidden) return;
  delete els.drawer.dataset.open;
  els.btnSettings.focus({ preventScroll: true });
  const wait = prefersReducedMotion() ? 200 : Math.round((durations.smooth || 500) * 0.8);
  drawerHideTimer = setTimeout(() => {
    if (!("open" in els.drawer.dataset)) els.drawer.hidden = true;
  }, wait);
}

els.btnSettings.addEventListener("click", () => toggleDrawer(true));
els.btnCloseDrawer.addEventListener("click", () => toggleDrawer(false));
els.drawerBackdrop.addEventListener("click", () => toggleDrawer(false));
document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && "open" in els.drawer.dataset) {
    toggleDrawer(false);
    return;
  }
  if (
    !state.compact &&
    !ev.ctrlKey &&
    !ev.altKey &&
    !ev.metaKey &&
    !ev.target.closest("input, textarea, select, [contenteditable]")
  ) {
    if (ev.key === "1") return setView("quotas");
    if (ev.key === "2") return setView("tasks");
    if (ev.key === "3") return setView("efficiency");
  }
  if (state.compact || !ev.ctrlKey || ev.altKey || ev.metaKey) return;
  const key = ev.key.toLowerCase();
  // Ctrl+R also stops the webview from reloading the whole page.
  if (key === "r") {
    ev.preventDefault();
    manualRefresh();
  } else if (key === ",") {
    ev.preventDefault();
    toggleDrawer(!("open" in els.drawer.dataset));
  } else if (key === "m") {
    ev.preventDefault();
    invoke("show_minibar").catch(() => {});
  }
});

let saveTimer = null;
els.settingsForm.addEventListener("submit", (ev) => ev.preventDefault());
// Numbers, switches and the colour mode save themselves; tool, theme and autostart
// controls have their own handlers.
els.settingsForm.addEventListener("change", (ev) => {
  const t = ev.target;
  if (t.matches("[data-tool], [name=theme], #set-autostart")) return;
  if (t.type === "number" && !t.checkValidity()) {
    els.settingsFeedback.textContent = "Geçersiz değer";
    return;
  }
  clearTimeout(saveTimer);
  saveTimer = setTimeout(saveSettings, t.type === "radio" ? 0 : 250);
});

async function saveSettings() {
  const fd = new FormData(els.settingsForm);
  const manualResetCredits = {};
  for (const [id, cap] of RESET_CREDIT_TOOLS) {
    const count = Math.max(0, Math.min(99, Math.round(Number(fd.get(`resetCount${cap}`)) || 0)));
    const expiresAt = dateInputToEndOfDayUnix(fd.get(`resetExp${cap}`));
    manualResetCredits[id] = count > 0 ? { count, expiresAt } : null;
  }
  const payload = {
    burnAlertMinutes: Number(fd.get("burnAlertMinutes")),
    burnCriticalMinutes: Number(fd.get("burnCriticalMinutes")),
    burnUnderuseMaxPct: Number(fd.get("burnUnderuseMaxPct")),
    weeklyAlertHours: Number(fd.get("weeklyAlertHours")),
    toastCooldownMinutes: Number(fd.get("toastCooldownMinutes")),
    monthlyCostTryClaude: Number(fd.get("monthlyCostTryClaude")),
    monthlyCostTryCodex: Number(fd.get("monthlyCostTryCodex")),
    monthlyCostTryAntigravity: Number(fd.get("monthlyCostTryAntigravity")),
    toastEnabled: document.getElementById("set-toastEnabled").checked,
    language: fd.get("language") || "tr",
    currency: fd.get("currency") || "TRY",
    numberColorMode: fd.get("numberColorMode") || "threshold",
    numberWarnPct: Number(fd.get("numberWarnPct")),
    numberDangerPct: Number(fd.get("numberDangerPct")),
    manualResetCredits
  };
  if (payload.numberDangerPct <= payload.numberWarnPct) {
    els.settingsFeedback.textContent = "Kırmızı eşik turuncudan büyük olmalı";
    return;
  }
  const ok = await saveSettingsPatch(payload);
  els.settingsFeedback.textContent = ok ? "Kaydedildi" : "Kaydedilemedi";
}

els.btnTestToast.addEventListener("click", async () => {
  els.btnTestToast.disabled = true;
  els.settingsFeedback.textContent = "Gönderiliyor…";
  try {
    const data = await invoke("test_toast");
    els.settingsFeedback.textContent = data?.ok
      ? "Windows bildirimi gönderildi."
      : `Gönderilemedi (${data?.reason || "hata"}).`;
  } catch (err) {
    els.settingsFeedback.textContent = `Gönderilemedi (${err?.message || "hata"}).`;
  } finally {
    els.btnTestToast.disabled = false;
  }
});

T.app?.getVersion?.().then((v) => (els.appVersion.textContent = v)).catch(() => {});
initTasks({ invoke, onSnapshot: renderSnapshot });
initRealtime();
setInterval(tickCountdowns, 1000);
