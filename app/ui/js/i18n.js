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
    quotaStaleLabel: "Son değer",
    quotaPendingLabel: "Veri bekleniyor",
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
    pnlTitle: "Tahmini abonelik kullanımı",
    pnlMethod: "Tutarlar, aylık abonelik bedelinin güncel haftalık kota kullanımına oranlanmasıyla hesaplanır. Haftalık tutar için ay 4,33 haftaya bölünür. Yalnızca güncel haftalık verisi olan araçlar dahildir; bunlar ölçülmüş kazanç, tasarruf veya iade tutarı değildir.",
    pnlProfitLabel: "Kullanılan pay (tahmini)",
    pnlLossLabel: "Kullanılmayan pay (tahmini)",
    pnlEffLabel: "Haftalık kota kullanımı",
    pnlColTool: "Araç",
    pnlColUsage: "Kullanım",
    pnlColProfit: "Kullanılan pay",
    pnlColLoss: "Kullanılmayan pay",
    historyTitle: "Haftalık tahmin geçmişi",
    currencyHelp: "Tüm tutarları seçtiğin para biriminde gir. Para birimini değiştirmek mevcut tutarları dönüştürmez.",
    privacySummary: "Kotalar mevcut araç oturumlarıyla Anthropic, OpenAI, Google, GitHub veya yerel Antigravity sürecinden okunur. Sürüm kontrolü için GitHub Releases API'sine bağlanılır. Analitik gönderilmez; araç oturum anahtarları sürüm kontrolü isteğine eklenmez.",
    rhythmTitle: "En yoğun saatlerin",
    settingsTitle: "Ayarlar",
    currencyLabel: "Para birimi",
    languageLabel: "Dil",
    perMonth: "/ay",
    perWeek: "/hf",
    monthlyEst: "Aylık tahmini",
    budgetFmt: (sym, w, m) => `Haftalık ${sym}${w} · Aylık ${sym}${m} bütçe`,
    effSummaryFmt: (sym, pct, unused) =>
      `Güncel haftalık verisi olan aboneliklerde kullanım %${pct}. Kullanılmayan payın haftalık tahmini karşılığı ~${sym}${unused}.`,
    effEmpty: "Tahmin için aylık abonelik tutarını gir ve güncel haftalık kota verisini bekle.",
    goToTasks: "İşlere git →",
    madeByPatch: "Patch tarafından yapıldı",
    updateBtn: "Güncelle",
    resetCreditsTitle: "Sıfırlama hakları",
    resetCreditsHelp: "Codex sıfırlama hakları otomatik okunmaya çalışılır. Otomatik veri yoksa ya da diğer araçlar için buradan elle girebilirsin.",
    resetCreditCountLabel: "hak",
    resetCreditAuto: "Otomatik",
    resetCreditManual: "Elle girildi",
    resetCreditPillFmt: (n) => `${n} sıfırlama`,
    resetCreditExpFmt: (days, hours, dateStr) =>
      days >= 2 ? `Son ${dateStr} · ${days}g` : `${hours}sa kaldı · ${dateStr}`
  },
  en: {
    quotaStaleLabel: "Last reading",
    quotaPendingLabel: "Awaiting data",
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
    pnlTitle: "Estimated subscription utilization",
    pnlMethod: "Amounts allocate your monthly subscription cost by current weekly quota usage. Weekly amounts divide the month by 4.33. Only agents with fresh weekly data are included; these are not measured earnings, savings or refunds.",
    pnlProfitLabel: "Used share (est.)",
    pnlLossLabel: "Unused share (est.)",
    pnlEffLabel: "Weekly quota usage",
    pnlColTool: "Agent",
    pnlColUsage: "Used",
    pnlColProfit: "Used share",
    pnlColLoss: "Unused share",
    historyTitle: "Weekly estimate history",
    currencyHelp: "Enter all costs in the selected currency. Changing the currency does not convert existing amounts.",
    privacySummary: "Quotas are read using existing agent sessions from Anthropic, OpenAI, Google, GitHub or the local Antigravity process. Version checks contact the GitHub Releases API. No analytics are sent; agent credentials are not included in version-check requests.",
    rhythmTitle: "Peak working hours",
    settingsTitle: "Settings",
    currencyLabel: "Currency",
    languageLabel: "Language",
    perMonth: "/mo",
    perWeek: "/wk",
    monthlyEst: "Monthly est.",
    budgetFmt: (sym, w, m) => `Weekly ${sym}${w} · Monthly ${sym}${m} budget`,
    effSummaryFmt: (sym, pct, unused) =>
      `Usage is ${pct}% for subscriptions with fresh weekly data. The unused share is estimated at ~${sym}${unused}/week.`,
    effEmpty: "Enter a monthly subscription cost and wait for fresh weekly quota data to see estimates.",
    goToTasks: "Open tasks →",
    madeByPatch: "Made by Patch",
    updateBtn: "Update",
    resetCreditsTitle: "Reset rights",
    resetCreditsHelp: "Codex reset rights are fetched automatically when available. Enter them manually here for other agents or as a fallback.",
    resetCreditCountLabel: "left",
    resetCreditAuto: "Auto",
    resetCreditManual: "Manual",
    resetCreditPillFmt: (n) => `${n} reset${n === 1 ? "" : "s"}`,
    resetCreditExpFmt: (days, hours, dateStr) =>
      days >= 2 ? `Exp ${dateStr} · ${days}d` : `${hours}h left · ${dateStr}`
  },
  de: {
    quotaStaleLabel: "Letzter Wert",
    quotaPendingLabel: "Daten ausstehend",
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
    pnlTitle: "Geschätzte Abo-Nutzung",
    pnlMethod: "Die Beträge verteilen die monatlichen Abo-Kosten nach der aktuellen wöchentlichen Kontingentnutzung. Für Wochenbeträge wird durch 4,33 geteilt. Nur Agenten mit aktuellen Wochendaten zählen; dies sind keine gemessenen Einnahmen, Einsparungen oder Erstattungen.",
    pnlProfitLabel: "Genutzter Anteil (ca.)",
    pnlLossLabel: "Ungenutzter Anteil (ca.)",
    pnlEffLabel: "Wöchentliche Kontingentnutzung",
    pnlColTool: "Agent",
    pnlColUsage: "Nutzung",
    pnlColProfit: "Genutzter Anteil",
    pnlColLoss: "Ungenutzter Anteil",
    historyTitle: "Wöchentliche Schätzungen",
    currencyHelp: "Alle Kosten in der gewählten Währung eingeben. Ein Währungswechsel rechnet vorhandene Beträge nicht um.",
    privacySummary: "Kontingente werden über bestehende Agent-Sitzungen von Anthropic, OpenAI, Google, GitHub oder dem lokalen Antigravity-Prozess gelesen. Versionsprüfungen nutzen die GitHub Releases API. Es werden keine Analysedaten gesendet; Agent-Zugangsdaten sind nicht Teil der Versionsanfragen.",
    rhythmTitle: "Aktivste Stunden",
    settingsTitle: "Einstellungen",
    currencyLabel: "Währung",
    languageLabel: "Sprache",
    perMonth: "/Mo.",
    perWeek: "/Wo.",
    monthlyEst: "Monatl. ca.",
    budgetFmt: (sym, w, m) => `Woche ${sym}${w} · Monat ${sym}${m} Budget`,
    effSummaryFmt: (sym, pct, unused) =>
      `Nutzung bei Abos mit aktuellen Wochendaten: ${pct} %. Der ungenutzte Anteil entspricht geschätzt ~${sym}${unused}/Woche.`,
    effEmpty: "Monatliche Abo-Kosten eingeben und aktuelle wöchentliche Kontingentdaten abwarten, um Schätzungen zu sehen.",
    goToTasks: "Zu Aufgaben →",
    madeByPatch: "Entwickelt von Patch",
    updateBtn: "Aktualisieren",
    resetCreditsTitle: "Reset-Kontingente",
    resetCreditsHelp: "Codex-Resets werden nach Möglichkeit automatisch gelesen. Für andere Agenten oder als Fallback hier manuell eintragen.",
    resetCreditCountLabel: "Stk.",
    resetCreditAuto: "Auto",
    resetCreditManual: "Manuell",
    resetCreditPillFmt: (n) => `${n} Reset${n === 1 ? "" : "s"}`,
    resetCreditExpFmt: (days, hours, dateStr) =>
      days >= 2 ? `Bis ${dateStr} · ${days}T` : `Noch ${hours}h · ${dateStr}`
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
