# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Developers and power users who use multiple AI coding agents—Claude Code, Codex, Antigravity, Gemini CLI and GitHub Copilot—and want to track the quota periods each service exposes. Windows 10/11 x64 is the main target; Linux packaging is configured in CI.

## Product Purpose

Burnrate is a lightweight, free, open-source Windows system-tray application (developed by Patch / patchtr.com) that reads real quota usage directly from each installed AI agent's own service and alerts the user before unused 5-hour quota windows reset and go to waste. The website (`burnrate.patchtr.com`) exists to explain how Burnrate works, establish trust around local-only privacy and SmartScreen expectations, present Patch/Burnrate's background, and convert visitors into installers via a guided download chooser.

## Positioning

Reads real quota percentages directly from each agent's own service using the sign-in already on the user's machine—no estimation, no third-party telemetry, no cloud account, and an always-on-top mini bar plus tray summary.

## Operating Context

- Desktop app built with Tauri + Rust + vanilla HTML/CSS/JS; ships as Windows x64 `.exe` (NSIS per-user installer, no admin rights required) and `.msi` (enterprise/IT deployment) via GitHub Releases (`github.com/mefepat/burnrate`).
- Website hosted inside `patch-automation-main/web` (Next.js 16, React 19, Tailwind CSS, `motion`, `lucide-react`) and served at `https://burnrate.patchtr.com` via host rewrites in `next.config.ts`.
- Windows 10/11 x64 packages use NSIS/MSI. Linux AppImage/deb packaging is configured; verify published assets and runtime behavior before claiming release availability. macOS builds remain planned. Website download copy lives in the separate website repository and needs reconciliation there.
- Trilingual website experience: English (default), Turkish, and German (`en` / `tr` / `de`) with instant client-side switching and `localStorage` persistence on a single URL.
- Dedicated legal subpages at `/kvkk`, `/gizlilik`, and `/lisans` (accessible on `burnrate.patchtr.com/...` and `/burnrate/...`).

## Capabilities and Constraints

- Auto-detects installed agents. Quota collectors exist for **Claude Code**, **Codex**, **Antigravity**, **Gemini CLI** (daily) and **GitHub Copilot** (monthly). Reads depend on existing sessions and service responses. Cursor, Windsurf, Kiro, opencode, Qwen Code, Ollama and LM Studio are detected without quota collectors.
- Warns before a 5-hour window resets with unused capacity via Windows notifications.
- Mini bar: compact always-on-top strip at the screen edge; dimensions and paging are controlled by the desktop app.
- System tray integration: sits next to the clock, hover for summary, click for full panel.
- Local settings in `~/.burnrate/` (agent toggles, warning thresholds, subscription costs for weekly efficiency, light/dark/system theme, start with Windows).
- Privacy: quota requests go to Anthropic, OpenAI, Google, GitHub and the local Antigravity process. Version checks also contact GitHub Releases, without agent credentials. No analytics or central Burnrate usage collection. Settings, tasks, caches and weekly estimates remain in `~/.burnrate/`; these files are not additionally encrypted by the app. See `docs/PRIVACY.md`.
- Tasks are suggested when quota would expire or a new window opens. Financial figures are estimates of subscription cost allocated by fresh weekly quota usage, not measured earnings or savings. Missing/stale weekly data is omitted, rather than replaced with short-window usage or session counts. Weekly estimate history retains up to eight ISO weeks. Currency selection does not convert entered costs.
- Existing update checks link to the download page. There is no in-app update installation yet. Windows Authenticode signing and Tauri updater signing are separate future requirements.
- Release workflow validates versions, locked dependencies, tests and packages, produces SHA-256 checksums and creates a draft after both platform jobs pass. A disposable Windows runner checks the NSIS process lifecycle; manual older-version upgrade, MSI and interactive UI checks remain required (`docs/RELEASE.md`).
- Unsigned installer caveat: Windows SmartScreen may show "Windows protected your PC" (More info -> Run anyway).
- Open source under Apache License 2.0 with NOTICE attribution to Patch (`patchtr.com`).
- Contact email: `info@patchtr.com`.

## Brand Commitments

- **Theme**: Dark theme (`#0e0e0e` ground, `#1a1a1a` surface, `#262626` elevated surface, `#ededed` ink, `#a8a8a8` muted, `#8f8f8f` faint, `#2a2a2a` soft border, `#4a4a4a` mid border) following Patch's monochrome identity.
- **Status accents (functional only)**: Muted earthy quota tones from the app (`--ok: #74b98c`, `--warn: #e3a344`, `--danger: #f97066`).
- **Logo**: Either the Patch Fell capital **B** mark (`/burnrate/burnrate-icon.svg`) or the "Burnrate" wordmark, never both side by side. The B goes only in square-ish spaces (app icon, favicon, tray, avatars, square social images); everywhere else (header, navbar, footer, banners, wide share images) uses the wordmark. The B replaces the Patch flower as the product mark; Patch (`patchtr.com`) attribution stays in About and Footer.
- **Desktop typography**: Patch Fell is reserved for the wordmark and large headings. Navigation, small headings, labels and controls use the sans-serif UI stack; functional labels do not use Patch Fell SC. Numeric fallback remains defined by the desktop CSS.

## Evidence on Hand

- Real app source and UI in `app/ui/` (`index.html`, `styles.css`, `app.js`).
- Real Burnrate `B` vector logo at `patch-automation-main/web/public/burnrate/burnrate-icon.svg` and `burnrate-icon-512.png`.
- Real GitHub repository (`https://github.com/mefepat/burnrate`), Apache-2.0 LICENSE and NOTICE. Current source version is in `app/src-tauri/tauri.conf.json` and `Cargo.toml`; do not infer live release availability from the local version or old v0.1.0 artifact examples.
- Real Patch founder/company copy in `patch-automation-main/web/src/content/about.ts` (Efe Muhsin Pat, Patch, `info@patchtr.com`).
- Absences (must not fabricate): no user count claims, no fake testimonials, no fake benchmarks, no fabricated macOS/Linux release dates.

## Product Principles

1. **Verifiable honesty over marketing hype**: Show real quota mechanics, exact supported agents, and upfront SmartScreen guidance rather than inflated claims.
2. **Patch monochrome discipline**: Let typography, proportion, hairlines, and functional quota color carry hierarchy—never neon SaaS gradients or decorative glow.
3. **Guided frictionless download**: Let users intentionally choose `.exe` vs `.msi` (with clear guidance and macOS/Linux coming-soon transparency) without dead links or guesswork.
4. **First-class trilingual & legal completeness**: Every section, modal, and legal notice (KVKK, Privacy, License) works cleanly in EN, TR, and DE.
