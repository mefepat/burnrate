// Motion primitives modelled on Apple's spring animations (WWDC23 "Animate with springs").
//
// A spring is described the way SwiftUI describes it: a perceptual `duration` and a
// `bounce` (0 = no overshoot, like `.smooth`; ~0.15 = `.snappy`). From that we derive
//   - a CSS `linear()` easing, so plain CSS transitions follow the spring curve and stay
//     interruptible (the browser retargets a running transition from its current value);
//   - a tiny simulator for values CSS cannot animate (numbers counting up), which keeps
//     its velocity when the target changes mid-flight, as springs should.
// Reduce Motion is honoured everywhere: movement is dropped, short fades remain.

const reducedQuery = window.matchMedia("(prefers-reduced-motion: reduce)");
export const prefersReducedMotion = () => reducedQuery.matches;

/** The spring presets the UI uses. Durations are in seconds, as in SwiftUI. */
export const SPRINGS = {
  smooth: { duration: 0.5, bounce: 0 },     // sheets, panels, layout
  snappy: { duration: 0.35, bounce: 0.15 }, // small controls, the mini bar
  gauge: { duration: 0.7, bounce: 0 }       // quota bars and their numbers
};

function springParams({ duration, bounce }) {
  const omega = (2 * Math.PI) / duration; // natural angular frequency
  const zeta = 1 - Math.max(0, Math.min(0.99, bounce)); // damping ratio
  return { omega, zeta };
}

/** Normalised step response x(t) of a spring released from 0 towards 1 at rest. */
function stepResponse(t, { omega, zeta }) {
  if (zeta >= 1) return 1 - (1 + omega * t) * Math.exp(-omega * t);
  const wd = omega * Math.sqrt(1 - zeta * zeta);
  const decay = Math.exp(-zeta * omega * t);
  return 1 - decay * (Math.cos(wd * t) + ((zeta * omega) / wd) * Math.sin(wd * t));
}

/** Time in seconds until the spring stays within `epsilon` of its target. */
function settleTime(params, epsilon = 0.001) {
  let last = 0;
  for (let t = 0; t <= 4; t += 0.004) {
    if (Math.abs(1 - stepResponse(t, params)) > epsilon) last = t;
  }
  return Math.max(0.1, last);
}

/** Builds `{ easing, ms }`: a CSS linear() curve and the transition length it needs. */
export function springEasing(spring, samples = 48) {
  const params = springParams(spring);
  const total = settleTime(params);
  const stops = [];
  for (let i = 0; i <= samples; i++) {
    const v = i === samples ? 1 : stepResponse((i / samples) * total, params);
    stops.push(Number(v.toFixed(4)));
  }
  return { easing: `linear(${stops.join(", ")})`, ms: Math.round(total * 1000) };
}

/** Durations (ms) the JS side needs to wait for, e.g. before hiding a closed panel. */
export const durations = {};

/**
 * Publishes every preset as CSS custom properties (`--spring-<name>` and
 * `--spring-<name>-dur`). styles.css carries cubic-bezier fallbacks for engines
 * without linear(), so this is a progressive enhancement.
 */
export function installSpringTokens(root = document.documentElement) {
  const supportsLinear = CSS.supports?.("transition-timing-function", "linear(0, 1)");
  for (const [name, spring] of Object.entries(SPRINGS)) {
    const { easing, ms } = springEasing(spring);
    durations[name] = ms;
    if (!supportsLinear) continue;
    root.style.setProperty(`--spring-${name}`, easing);
    root.style.setProperty(`--spring-${name}-dur`, `${ms}ms`);
  }
}

// ---------------------------------------------------------------------------
// Number springs: one shared rAF loop drives every animating number.

const active = new Set();
let frame = 0;
let lastTime = 0;

function tick(now) {
  // Real elapsed time, so a throttled or backgrounded window still lands on time.
  // Capped so a long pause costs at most a few hundred cheap sub-steps.
  const dt = Math.min(1, (now - lastTime) / 1000 || 0.016);
  lastTime = now;
  for (const s of active) {
    if (s.step(dt)) active.delete(s);
  }
  frame = active.size ? requestAnimationFrame(tick) : 0;
}

function schedule(spring) {
  active.add(spring);
  if (!frame) {
    lastTime = performance.now();
    frame = requestAnimationFrame(tick);
  }
}

class NumberSpring {
  constructor(el, value, format, preset) {
    this.el = el;
    this.x = value;
    this.v = 0;
    this.target = value;
    this.format = format;
    const { omega, zeta } = springParams(preset);
    this.k = omega * omega;
    this.c = 2 * zeta * omega;
  }

  retarget(target, format) {
    this.target = target;
    this.format = format;
    if (prefersReducedMotion()) {
      this.x = target;
      this.v = 0;
      active.delete(this);
      this.render();
      return;
    }
    schedule(this);
  }

  /** Advances the simulation; returns true once it has come to rest. */
  step(dt) {
    // Semi-implicit Euler with small sub-steps: stable and cheap for a few numbers.
    const h = 1 / 240;
    for (let t = 0; t < dt; t += h) {
      const step = Math.min(h, dt - t);
      const a = -this.k * (this.x - this.target) - this.c * this.v;
      this.v += a * step;
      this.x += this.v * step;
    }
    const done = Math.abs(this.x - this.target) < 0.01 && Math.abs(this.v) < 0.05;
    if (done) {
      this.x = this.target;
      this.v = 0;
    }
    this.render();
    return done;
  }

  render() {
    const text = this.format(Math.round(this.x));
    if (this.el.textContent !== text) this.el.textContent = text;
  }
}

const springs = new WeakMap();

/**
 * Shows `value` in `el`, counting from whatever the element shows now.
 * Interrupting a running count keeps its momentum. Pass `from` for a first appearance.
 */
export function animateNumber(el, value, format, { from, preset = SPRINGS.gauge } = {}) {
  let s = springs.get(el);
  if (!s) {
    s = new NumberSpring(el, from ?? value, format, preset);
    springs.set(el, s);
    s.render();
  }
  s.retarget(value, format);
}

/** Replaces an animated number with plain text (e.g. "—") and forgets its spring. */
export function setStaticText(el, text) {
  const s = springs.get(el);
  if (s) {
    active.delete(s);
    springs.delete(el);
  }
  if (el.textContent !== text) el.textContent = text;
}

/** Cross-fades a document-wide change (theme switch) when the engine supports it. */
export function withViewTransition(update) {
  if (!document.startViewTransition || prefersReducedMotion()) {
    update();
    return;
  }
  document.startViewTransition(update);
}
