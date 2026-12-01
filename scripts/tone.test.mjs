import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const source = readFileSync(new URL("../app/ui/js/tone.js", import.meta.url));
const { providerTone, windowTone, shownUsage } = await import(`data:text/javascript;base64,${source.toString("base64")}`);
const prefs = { mode: "threshold", warnPct: 70, dangerPct: 90 };

test("stale readings stay neutral even when their cached percentage is high", () => {
  const window = { usedPct: 95, statusCode: "stale", severity: "muted", state: "active" };
  assert.equal(windowTone(window, prefs), "neutral");
  assert.equal(providerTone({ isStale: true, fiveHour: { usedPct: 95 }, sevenDay: { usedPct: 10 } }, prefs), "neutral");
});

test("an unconfirmed reset is unknown, while a confirmed unused window is zero", () => {
  assert.equal(shownUsage({ state: "awaiting_data", usedPct: null }), null);
  assert.equal(shownUsage({ state: "idle_reset", usedPct: null }), 0);
  assert.equal(windowTone({ usedPct: 95, state: "active" }, prefs), "danger");
});
