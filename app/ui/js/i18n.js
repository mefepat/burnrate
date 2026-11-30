// Lightweight trilingual (TR / EN / DE) + currency helper for Burnrate desktop UI.

export const CURRENCY_SYMBOL = {
  TRY: "₺",
  USD: "$",
  EUR: "€"
};

export function currencySymbol(code) {
  return CURRENCY_SYMBOL[code] || "₺";
}

export const STRINGS = {
  tr: {
    tabQuotas: "Kotalar",
    tabTasks: "İşler",
    tabEfficiency: "Verim",
    colTool: "Araç",
    col5h: "5 saatlik",
    col7d: "Haftalık",
    colStatus: "Durum",
    tasksTitle: "Sıradaki işler",
    tasksSub: "Kota boşa gidecekken ya da yeni pencere açılınca sana hatırlatılır.",
    addTask: "İş ekle",
    pnlTitle: "Abonelik kâr ve zararı",
    pnlProfitLabel: "Değerlendirilen (Kâr)",
    pnlLossLabel: "Boşa giden (Zarar)",
    pnlEffLabel: "Haftalık verim",
    pnlColTool: "Araç",
    pnlColUsage: "Kullanım",
    pnlColProfit: "Değerlendirilen",
    pnlColLoss: "Boşa giden",
    historyTitle: "Haftalık geçmiş",
    rhythmTitle: "En yoğun saatlerin",
    settingsTitle: "Ayarlar",
    currencyLabel: "Para birimi",
    languageLabel: "Dil",
    perMonth: "/ay",
    perWeek: "/hf",
    monthlyEst: "Aylık tahmini",
    budgetFmt: (sym, w, m) => `Haftalık ${sym}${w} · Aylık ${sym}${m} bütçe`,
    effSummaryFmt: (sym, pct, unused) =>
      `Abonelik bütçenin %${pct} kısmı değerlendirildi; kullanılmayan kısım haftalık ~${sym}${unused} zarara karşılık geliyor.`,
    effEmpty: "Ayarlardan aylık abonelik tutarlarını girersen kâr/zarar hesabı burada görünür.",
    goToTasks: "İşlere git →",
    madeByPatch: "Patch tarafından yapıldı",
    updateBtn: "Güncelle"
  },
  en: {
    tabQuotas: "Quotas",
    tabTasks: "Tasks",
    tabEfficiency: "Efficiency",
    colTool: "Agent",
    col5h: "5-hour",
    col7d: "Weekly",
    colStatus: "Status",
    tasksTitle: "Planned tasks",
    tasksSub: "Surfaced automatically when unused quota is about to expire or a fresh window opens.",
    addTask: "Add task",
    pnlTitle: "Subscription value & waste",
    pnlProfitLabel: "Utilized (Value)",
    pnlLossLabel: "Unused (Waste)",
    pnlEffLabel: "Weekly efficiency",
    pnlColTool: "Agent",
    pnlColUsage: "Used",
    pnlColProfit: "Utilized",
    pnlColLoss: "Unused",
    historyTitle: "Weekly history",
    rhythmTitle: "Peak working hours",
    settingsTitle: "Settings",
    currencyLabel: "Currency",
    languageLabel: "Language",
    perMonth: "/mo",
    perWeek: "/wk",
    monthlyEst: "Monthly est.",
    budgetFmt: (sym, w, m) => `Weekly ${sym}${w} · Monthly ${sym}${m} budget`,
    effSummaryFmt: (sym, pct, unused) =>
      `You utilized ${pct}% of your subscription budget; unused capacity equals ~${sym}${unused}/week.`,
    effEmpty: "Enter your monthly subscription costs in Settings to see value & waste here.",
    goToTasks: "Open tasks →",
    madeByPatch: "Made by Patch",
    updateBtn: "Update"
  },
  de: {
    tabQuotas: "Kontingente",
    tabTasks: "Aufgaben",
    tabEfficiency: "Effizienz",
    colTool: "Agent",
    col5h: "5 Std.",
    col7d: "Wöchentlich",
    colStatus: "Status",
    tasksTitle: "Geplante Aufgaben",
    tasksSub: "Wird vorgeschlagen, bevor ungenutztes Kontingent verfällt oder ein neues Fenster startet.",
    addTask: "Aufgabe hinzufügen",
    pnlTitle: "Abo-Nutzen & Verlust",
    pnlProfitLabel: "Genutzt (Wert)",
    pnlLossLabel: "Ungenutzt (Verlust)",
    pnlEffLabel: "Wocheneffizienz",
    pnlColTool: "Agent",
    pnlColUsage: "Nutzung",
    pnlColProfit: "Genutzt",
    pnlColLoss: "Ungenutzt",
    historyTitle: "Wochenverlauf",
    rhythmTitle: "Aktivste Stunden",
    settingsTitle: "Einstellungen",
    currencyLabel: "Währung",
    languageLabel: "Sprache",
    perMonth: "/Mo.",
    perWeek: "/Wo.",
    monthlyEst: "Monatl. ca.",
    budgetFmt: (sym, w, m) => `Woche ${sym}${w} · Monat ${sym}${m} Budget`,
    effSummaryFmt: (sym, pct, unused) =>
      `${pct} % deines Abo-Budgets wurden genutzt; ungenutzt verfallen ca. ${sym}${unused}/Woche.`,
    effEmpty: "Trage deine monatlichen Abo-Kosten in den Einstellungen ein, um Nutzen & Verlust zu sehen.",
    goToTasks: "Zu Aufgaben →",
    madeByPatch: "Entwickelt von Patch",
    updateBtn: "Aktualisieren"
  }
};

export function dictFor(lang) {
  return STRINGS[lang] || STRINGS.tr;
}

export function applyStaticI18n(lang, currency) {
  const d = dictFor(lang);
  const sym = currencySymbol(currency);
  document.documentElement.lang = lang || "tr";

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key && typeof d[key] === "string") {
      el.textContent = d[key];
    }
  });

  document.querySelectorAll(".currency-unit").forEach((el) => {
    el.textContent = `${sym}${d.perMonth}`;
  });
}
