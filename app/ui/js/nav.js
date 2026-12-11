// Modular navigation controller:
// 1) Zero-jank scroll morph via IntersectionObserver on a 1px top sentinel.
// 2) GPU-composited sliding pill indicator behind the active view tab.

export function initNav({ navEl, sentinelEl, tabsEl }) {
  const noop = { syncIndicator: () => {} };
  if (!navEl || !tabsEl) return noop;

  const pillEl = tabsEl.querySelector(".view-tab-pill");

  // 1. Floating sticky pill state (no scroll listener on the main thread).
  if (sentinelEl && typeof IntersectionObserver !== "undefined") {
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (!entry) return;
        if (entry.isIntersecting) {
          delete navEl.dataset.scrolled;
        } else {
          navEl.dataset.scrolled = "true";
        }
      },
      { threshold: 0 }
    );
    observer.observe(sentinelEl);
  }

  // 2. Sliding pill indicator for Kotalar · İşler · Verim.
  let rafId = 0;
  let initialized = false;

  function positionPill(immediate = false) {
    if (!pillEl) return;
    const active = tabsEl.querySelector('.view-tab[aria-selected="true"]');
    if (!active) {
      pillEl.style.opacity = "0";
      return;
    }

    const left = active.offsetLeft;
    const width = active.offsetWidth;
    if (width <= 0) return;

    if (immediate || !initialized) {
      delete tabsEl.dataset.ready;
    }

    pillEl.style.opacity = "1";
    pillEl.style.width = `${width}px`;
    pillEl.style.transform = `translate3d(${left}px, 0, 0)`;

    if (!initialized || immediate) {
      initialized = true;
      // Enable transitions on the next frame so initial placement never glides in.
      requestAnimationFrame(() => {
        tabsEl.dataset.ready = "true";
      });
    }
  }

  function syncIndicator({ immediate = false } = {}) {
    cancelAnimationFrame(rafId);
    rafId = requestAnimationFrame(() => positionPill(immediate));
  }

  if (typeof ResizeObserver !== "undefined") {
    const ro = new ResizeObserver(() => syncIndicator({ immediate: true }));
    ro.observe(tabsEl);
    tabsEl.querySelectorAll(".view-tab").forEach((btn) => ro.observe(btn));
  }

  if (document.fonts?.ready) {
    document.fonts.ready.then(() => syncIndicator({ immediate: true })).catch(() => {});
  }

  syncIndicator({ immediate: true });

  return { syncIndicator };
}
