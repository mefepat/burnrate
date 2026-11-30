// "Sıradaki işler": planned tasks and the ones worth starting right now.
// The backend owns matching (engine/queue.rs); this module only shows and edits.

import { reconcileKeyed } from "./dom.js";
import { prefersReducedMotion } from "./motion.js";

const SIZE_LABEL = { small: "Küçük", medium: "Orta", large: "Büyük" };
const REASON = {
  burn: { label: "Hak yanmadan", tone: "warn" },
  weekly: { label: "Haftalık kota bitmeden", tone: "warn" },
  fresh: { label: "Yeni pencere", tone: "ok" }
};
/** "Ertele" pushes a task past the current 5-hour window. */
const SNOOZE_MIN = 5 * 60;

const ICON = {
  copy: `<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="8" y="8" width="13" height="13" rx="2"/><path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/></svg>`,
  check: `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>`,
  snooze: `<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="13" r="8"/><path d="M12 9v4l2 2M5 3 2 6M22 6l-3-3"/></svg>`,
  edit: `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z"/></svg>`,
  trash: `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6h18M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/></svg>`,
  undo: `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 14 4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/></svg>`
};

const $ = (id) => document.getElementById(id);
const els = {
  now: $("queue-now"),
  list: $("task-list"),
  empty: $("queue-empty"),
  doneToggle: $("btn-show-done"),
  doneList: $("done-list"),
  addBtn: $("btn-add-task"),
  modal: $("task-modal"),
  modalBackdrop: $("task-modal-backdrop"),
  modalTitle: $("task-modal-title"),
  modalClose: $("btn-close-task-modal"),
  form: $("task-form"),
  title: $("task-title"),
  tool: $("task-tool"),
  toolSelect: $("task-tool-select"),
  toolTrigger: $("task-tool-trigger"),
  toolLabel: $("task-tool-label"),
  toolMenu: $("task-tool-menu"),
  note: $("task-note"),
  error: $("task-form-error"),
  cancel: $("btn-cancel-task"),
  save: $("btn-save-task")
};

let invoke = null;
let onSnapshot = () => {};
let last = null; // latest snapshot
let editingId = null;
let modalHideTimer = 0;

function toolName(id) {
  if (id === "any") return "Farketmez";
  const p = last?.providers?.find((x) => x.id === id) || last?.tools?.find((x) => x.id === id);
  return p?.name || id;
}

function pad2(n) {
  return String(n).padStart(2, "0");
}

function iconBtn(action, icon, tip, extra = "") {
  return `<button class="icon-btn sm" type="button" data-action="${action}" aria-label="${tip}" data-tip="${tip}" data-kbd="" ${extra}>${ICON[icon]}</button>`;
}

function metaLine(t, nowSec) {
  const parts = [toolName(t.tool)];
  if (t.note) parts.push("not var");
  if (t.snoozedUntil && t.snoozedUntil > nowSec) {
    const d = new Date(t.snoozedUntil * 1000);
    parts.push(`${pad2(d.getHours())}:${pad2(d.getMinutes())} sonrasına ertelendi`);
  }
  return parts.join(" · ");
}

// ---------- Rendering ----------

function createTaskRow() {
  const li = document.createElement("li");
  li.className = "task";
  li.innerHTML = `
    <span class="task-size"></span>
    <span class="task-main">
      <span class="task-title"></span>
      <span class="task-meta"></span>
    </span>
    <span class="task-actions"></span>`;
  return li;
}

function updateTaskRow(li, t, nowSec) {
  li.querySelector(".task-size").textContent = SIZE_LABEL[t.size] || "Orta";
  li.querySelector(".task-size").dataset.size = t.size;
  li.querySelector(".task-title").textContent = t.title;
  li.querySelector(".task-meta").textContent = t.doneAt ? toolName(t.tool) : metaLine(t, nowSec);
  li.classList.toggle("is-snoozed", Boolean(t.snoozedUntil && t.snoozedUntil > nowSec));
  // Rebuild the buttons only when their set changes, so hover/focus survive refreshes.
  const sig = t.doneAt ? "done" : `open:${t.note ? 1 : 0}:${t.snoozedUntil > nowSec ? 1 : 0}`;
  const actions = li.querySelector(".task-actions");
  if (actions.dataset.sig === sig) return;
  actions.dataset.sig = sig;
  actions.innerHTML = t.doneAt
    ? iconBtn("reopen", "undo", "Geri al") + iconBtn("delete", "trash", "Sil")
    : (t.note ? iconBtn("copy", "copy", "Notu kopyala") : "") +
      iconBtn("done", "check", "Bitti") +
      (t.snoozedUntil > nowSec ? iconBtn("unsnooze", "undo", "Ertelemeyi kaldır") : iconBtn("snooze", "snooze", "5 saat ertele")) +
      iconBtn("edit", "edit", "Düzenle") +
      iconBtn("delete", "trash", "Sil");
}

function renderNow(suggestions, tasks) {
  const byId = new Map(tasks.map((t) => [t.id, t]));
  const items = suggestions.filter((s) => byId.has(s.taskId));
  reconcileKeyed(els.now, items, {
    key: (s) => `${s.providerId}:${s.taskId}`,
    create: () => {
      const card = document.createElement("article");
      card.className = "now-card";
      card.innerHTML = `
        <div class="now-copy">
          <p class="sc-label now-label"></p>
          <h4 class="now-title"></h4>
          <p class="now-context"></p>
        </div>
        <div class="now-actions"></div>`;
      return card;
    },
    update: (card, s) => {
      const t = byId.get(s.taskId);
      const r = REASON[s.reason] || REASON.burn;
      card.dataset.id = t.id;
      card.dataset.tone = r.tone;
      card.querySelector(".now-label").textContent = r.label;
      card.querySelector(".now-title").textContent = t.title;
      card.querySelector(".now-context").textContent = s.context;
      const actions = card.querySelector(".now-actions");
      const sig = t.note ? "note" : "plain";
      if (actions.dataset.sig === sig) return;
      actions.dataset.sig = sig;
      actions.innerHTML =
        (t.note ? `<button class="btn" type="button" data-action="copy">${ICON.copy}<span>Notu kopyala</span></button>` : "") +
        `<button class="btn-text" type="button" data-action="done">${ICON.check}<span>Bitti</span></button>` +
        `<button class="btn-text" type="button" data-action="snooze">${ICON.snooze}<span>Ertele</span></button>`;
    }
  });
  els.now.hidden = items.length === 0;
  return new Set(items.map((s) => s.taskId));
}

function setToolValue(id) {
  const val = id || "any";
  els.tool.value = val;
  if (els.toolLabel) els.toolLabel.textContent = toolName(val);
  if (els.toolMenu) {
    els.toolMenu.querySelectorAll("[role='option']").forEach((opt) => {
      const selected = opt.dataset.value === val;
      opt.setAttribute("aria-selected", String(selected));
      opt.classList.toggle("is-selected", selected);
    });
  }
}

function toggleToolMenu(open) {
  if (!els.toolSelect || !els.toolMenu || !els.toolTrigger) return;
  const next = open ?? els.toolMenu.hidden;
  els.toolTrigger.setAttribute("aria-expanded", String(next));
  if (next) {
    els.toolMenu.hidden = false;
    void els.toolMenu.offsetWidth;
    els.toolSelect.dataset.open = "";
  } else {
    delete els.toolSelect.dataset.open;
    els.toolMenu.hidden = true;
  }
}

function fillToolSelect(selected) {
  const ids = new Set(["any", ...(last?.providers || []).map((p) => p.id)]);
  if (selected) ids.add(selected);
  const val = selected || "any";
  if (els.toolMenu) {
    els.toolMenu.innerHTML = [...ids]
      .map((id) => {
        const label = toolName(id).replace(/</g, "&lt;");
        const sel = id === val;
        return `<li role="option" class="custom-select-opt${sel ? " is-selected" : ""}" data-value="${id}" aria-selected="${sel}" tabindex="-1"><span>${label}</span><svg class="opt-check" viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5 6.5 11.5 12.5 5"/></svg></li>`;
      })
      .join("");
  }
  setToolValue(val);
  toggleToolMenu(false);
}

export function renderTasks(snapshot) {
  last = snapshot;
  const nowSec = Math.floor(Date.now() / 1000);
  const tasks = snapshot.tasks || [];
  const suggested = renderNow(snapshot.taskSuggestions || [], tasks);

  // Suggested tasks are shown in the card above, not twice.
  const open = tasks
    .filter((t) => !t.doneAt && !suggested.has(t.id))
    .sort((a, b) => (a.snoozedUntil > nowSec) - (b.snoozedUntil > nowSec) || a.createdAt - b.createdAt);
  const done = tasks.filter((t) => t.doneAt).sort((a, b) => b.doneAt - a.doneAt);

  const spec = { key: (t) => t.id, create: createTaskRow, update: (el, t) => updateTaskRow(el, t, nowSec) };
  reconcileKeyed(els.list, open, spec);
  reconcileKeyed(els.doneList, done, spec);

  els.empty.hidden = tasks.some((t) => !t.doneAt);
  els.doneToggle.hidden = done.length === 0;
  els.doneToggle.textContent = `${els.doneList.hidden ? "Bitenleri göster" : "Bitenleri gizle"} (${done.length})`;
  if (!done.length) els.doneList.hidden = true;
}

// ---------- Editing ----------

async function call(cmd, args) {
  const snap = await invoke(cmd, args);
  if (snap) onSnapshot(snap);
  return snap;
}

function isModalOpen() {
  return Boolean(els.modal && "open" in els.modal.dataset);
}

function openForm(task) {
  clearTimeout(modalHideTimer);
  editingId = task?.id || null;
  els.title.value = task?.title || "";
  els.note.value = task?.note || "";
  fillToolSelect(task?.tool);
  const size = task?.size || "medium";
  els.form.querySelector(`input[name="taskSize"][value="${size}"]`).checked = true;
  els.modalTitle.textContent = task ? "İşi düzenle" : "Yeni iş ekle";
  els.save.textContent = task ? "Kaydet" : "Ekle";
  els.error.textContent = "";
  els.modal.hidden = false;
  void els.modal.offsetWidth;
  els.modal.dataset.open = "";
  els.addBtn.setAttribute("aria-expanded", "true");
  requestAnimationFrame(() => els.title.focus({ preventScroll: true }));
}

function closeForm() {
  if (!els.modal || els.modal.hidden) return;
  clearTimeout(modalHideTimer);
  toggleToolMenu(false);
  editingId = null;
  delete els.modal.dataset.open;
  els.addBtn.setAttribute("aria-expanded", "false");
  const wait = prefersReducedMotion() ? 0 : 210;
  modalHideTimer = setTimeout(() => {
    if (!isModalOpen()) els.modal.hidden = true;
  }, wait);
  els.addBtn.focus({ preventScroll: true });
}

async function submitForm(ev) {
  ev.preventDefault();
  const title = els.title.value.trim();
  if (!title) {
    els.error.textContent = "İşin bir adı olmalı";
    els.title.focus();
    return;
  }
  const payload = {
    title,
    tool: els.tool.value,
    size: els.form.querySelector('input[name="taskSize"]:checked')?.value || "medium",
    note: els.note.value
  };
  els.save.disabled = true;
  try {
    if (editingId) await call("update_task", { id: editingId, payload });
    else await call("add_task", { payload });
    closeForm();
  } catch (err) {
    els.error.textContent = typeof err === "string" ? err : "Kaydedilemedi";
  } finally {
    els.save.disabled = false;
  }
}

async function copyNote(btn, task) {
  let ok = true;
  try {
    await navigator.clipboard.writeText(task.note);
  } catch {
    ok = false;
  }
  const label = btn.querySelector("span");
  const before = label ? label.textContent : btn.dataset.tip;
  const msg = ok ? "Kopyalandı" : "Kopyalanamadı";
  if (label) label.textContent = msg;
  else btn.dataset.tip = msg;
  setTimeout(() => {
    if (label) label.textContent = before;
    else btn.dataset.tip = before;
  }, 1400);
}

async function onAction(ev) {
  const btn = ev.target.closest("button[data-action]");
  if (!btn) return;
  const host = btn.closest("[data-key], .now-card");
  const id = host?.dataset.id || host?.getAttribute("data-key");
  const task = last?.tasks?.find((t) => t.id === id);
  if (!task) return;
  const action = btn.dataset.action;
  if (action === "copy") return copyNote(btn, task);
  if (action === "edit") return openForm(task);
  btn.disabled = true;
  try {
    if (action === "done") await call("update_task", { id, payload: { done: true } });
    else if (action === "reopen") await call("update_task", { id, payload: { done: false } });
    else if (action === "snooze") await call("update_task", { id, payload: { snoozeMinutes: SNOOZE_MIN } });
    else if (action === "unsnooze") await call("update_task", { id, payload: { snoozeMinutes: 0 } });
    else if (action === "delete") await call("delete_task", { id });
  } catch {
    btn.disabled = false;
  }
}

export function initTasks(opts) {
  invoke = opts.invoke;
  onSnapshot = opts.onSnapshot;
  els.addBtn.addEventListener("click", () => (isModalOpen() ? closeForm() : openForm(null)));
  els.cancel.addEventListener("click", closeForm);
  els.modalClose?.addEventListener("click", closeForm);
  els.modalBackdrop?.addEventListener("click", closeForm);
  els.toolTrigger?.addEventListener("click", () => toggleToolMenu());
  els.toolMenu?.addEventListener("click", (ev) => {
    const opt = ev.target.closest("[role='option']");
    if (!opt) return;
    setToolValue(opt.dataset.value);
    toggleToolMenu(false);
    els.toolTrigger?.focus({ preventScroll: true });
  });
  document.addEventListener("click", (ev) => {
    if (els.toolSelect && !els.toolSelect.contains(ev.target)) {
      toggleToolMenu(false);
    }
  });
  els.form.addEventListener("submit", submitForm);
  document.addEventListener("keydown", (ev) => {
    if (!isModalOpen()) return;
    if (ev.key === "Escape") {
      ev.stopPropagation();
      if (els.toolMenu && !els.toolMenu.hidden) {
        toggleToolMenu(false);
        els.toolTrigger?.focus({ preventScroll: true });
      } else {
        closeForm();
      }
    } else if (ev.key === "Enter" && ev.ctrlKey) {
      submitForm(ev);
    }
  });
  els.title.addEventListener("input", () => (els.error.textContent = ""));
  for (const host of [els.now, els.list, els.doneList]) host.addEventListener("click", onAction);
  els.doneToggle.addEventListener("click", () => {
    els.doneList.hidden = !els.doneList.hidden;
    els.doneToggle.setAttribute("aria-expanded", String(!els.doneList.hidden));
    if (last) renderTasks(last);
  });
}
