// Keyed list reconciliation: updates elements in place instead of rebuilding them with
// innerHTML, so CSS transitions (bar widths, colours) run from the previous value and
// focus/hover state survives a refresh.

/**
 * @param {Element} container
 * @param {Array} items
 * @param {{ key: (item) => string, create: (item) => Element,
 *           update: (el: Element, item, info: { isNew: boolean }) => void,
 *           attr?: string }} spec
 */
export function reconcileKeyed(container, items, { key, create, update, attr = "data-key" }) {
  const existing = new Map();
  for (const child of [...container.children]) {
    if (child.hasAttribute(attr)) existing.set(child.getAttribute(attr), child);
    else child.remove(); // skeletons, empty-state text
  }

  const fresh = [];
  let cursor = container.firstElementChild;
  for (const item of items) {
    const k = String(key(item));
    let el = existing.get(k);
    if (el) {
      existing.delete(k);
      update(el, item, { isNew: false });
    } else {
      el = create(item);
      el.setAttribute(attr, k);
      fresh.push([el, item]);
    }
    // Move only when out of order: re-inserting a node restarts its transitions.
    if (el === cursor) cursor = cursor.nextElementSibling;
    else container.insertBefore(el, cursor);
  }
  for (const el of existing.values()) el.remove();

  if (fresh.length) {
    // New elements are inserted in their "from" pose; one layout pass later the update
    // moves them to their real values, so they animate in.
    void container.offsetWidth;
    for (const [el, item] of fresh) update(el, item, { isNew: true });
  }
}

const TONES = ["tone-ok", "tone-warn", "tone-danger", "tone-neutral"];

/** Swaps the element's tone class (see tone.js) without touching its other classes. */
export function setTone(el, tone) {
  const cls = `tone-${tone}`;
  if (el.classList.contains(cls)) return;
  el.classList.remove(...TONES);
  el.classList.add(cls);
}
