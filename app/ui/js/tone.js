// Colour tone for quota numbers and bars. Pure functions, no DOM: easy to test and to
// extend with new modes.
//
// Modes (Settings > Görünüm > Yüzde renkleri):
//   threshold  colour by how much of the quota is used (user-set warn/danger thresholds)
//   status     colour by the row's pace status (Bol alan / Hızlı tükeniyor / Limite yakın)
//   off        no colour on numbers; bars keep their status colour
//
// A tone is one of: "ok" | "warn" | "danger" | "neutral", mapped to --ok, --warn,
// --danger and the default ink colour in styles.css.

export const COLOR_MODES = ["threshold", "status", "off"];

export const DEFAULT_PREFS = Object.freeze({
  mode: "threshold",
  warnPct: 70,
  dangerPct: 90
});

const STATUS_TONE = {
  surplus: "ok",
  ok: "ok",
  info: "ok",
  caution: "warn",
  burn: "warn",
  danger: "danger",
  critical_burn: "danger"
};

const TONE_RANK = { neutral: 0, ok: 1, warn: 2, danger: 3 };

/** Reads tone preferences from the backend settings, falling back to safe defaults. */
export function readPrefs(settings = {}) {
  const mode = COLOR_MODES.includes(settings.numberColorMode)
    ? settings.numberColorMode
    : DEFAULT_PREFS.mode;
  const warnPct = Number.isFinite(settings.numberWarnPct) ? settings.numberWarnPct : DEFAULT_PREFS.warnPct;
  let dangerPct = Number.isFinite(settings.numberDangerPct) ? settings.numberDangerPct : DEFAULT_PREFS.dangerPct;
  if (dangerPct <= warnPct) dangerPct = Math.min(100, warnPct + 1);
  return { mode, warnPct, dangerPct };
}

export function toneFromStatus(severity) {
  return STATUS_TONE[severity] || "neutral";
}

export function toneFromUsage(usedPct, { warnPct, dangerPct }) {
  if (usedPct == null || Number.isNaN(usedPct)) return "neutral";
  if (usedPct >= dangerPct) return "danger";
  if (usedPct >= warnPct) return "warn";
  return "ok";
}

/** Usage shown for a window: a fresh, unused window counts as 0%. */
export function shownUsage(win) {
  if (!win) return null;
  if (win.usedPct != null) return win.usedPct;
  return win.state === "idle_reset" ? 0 : null;
}

/** Tone of one quota window (a 5-hour or weekly meter). */
export function windowTone(win, prefs) {
  if (!win || win.statusCode === "stale" || prefs.mode === "off") return "neutral";
  if (prefs.mode === "status") return toneFromStatus(win.severity);
  return toneFromUsage(shownUsage(win), prefs);
}

/**
 * Tone of a whole tool, for the mini bar: the worse of its two windows, so a tool
 * whose weekly quota is spent does not look fine because its 5-hour window is empty.
 */
export function providerTone(provider, prefs) {
  if (provider.isStale) return "neutral";
  const a = windowTone(provider.fiveHour, prefs);
  const b = windowTone(provider.sevenDay, prefs);
  return TONE_RANK[a] >= TONE_RANK[b] ? a : b;
}
