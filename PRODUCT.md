# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Developers and power users on Windows 10/11 (x64) who use multiple AI coding agents—specifically Claude Code, Codex, and Antigravity—and want to track their real 5-hour and weekly usage quotas without wasting paid capacity or hitting surprise rate limits.

## Product Purpose

Burnrate is a lightweight, free, open-source Windows system-tray application (developed by Patch / patchtr.com) that reads real quota usage directly from each installed AI agent's own service and alerts the user before unused 5-hour quota windows reset and go to waste. The website (`burnrate.patchtr.com`) exists to explain how Burnrate works, establish trust around local-only privacy and SmartScreen expectations, present Patch/Burnrate's background, and convert visitors into installers via a guided download chooser.

## Positioning

Reads real quota percentages directly from each agent's own service using the sign-in already on the user's machine—no estimation, no third-party telemetry, no cloud account, and an always-on-top mini bar plus tray summary.

## Operating Context

- Desktop app built with Tauri + Rust + vanilla HTML/CSS/JS; ships as Windows x64 `.exe` (NSIS per-user installer, no admin rights required) and `.msi` (enterprise/IT deployment) via GitHub Releases (`github.com/mefepat/burnrate`).
- Website hosted inside `patch-automation-main/web` (Next.js 16, React 19, Tailwind CSS, `motion`, `lucide-react`) and served at `https://burnrate.patchtr.com` via host rewrites in `next.config.ts`.
- Currently supports Windows 10/11 (x64); macOS and Linux builds are planned ("Coming soon").
- Trilingual website experience: English (default), Turkish, and German (`en` / `tr` / `de`) with instant client-side switching and `localStorage` persistence on a single URL.
- Dedicated legal subpages at `/kvkk`, `/gizlilik`, and `/lisans` (accessible on `burnrate.patchtr.com/...` and `/burnrate/...`).

## Capabilities and Constraints

- Auto-detects installed AI agents on launch: actively tracks real quotas for **Claude Code**, **Codex**, and **Antigravity**; detects and lists other tools (Cursor, Windsurf, Gemini CLI, GitHub Copilot, Kiro, Ollama, LM Studio) whose quotas are not yet readable.
- Warns before a 5-hour window resets with unused capacity via Windows notifications.
- Mini bar: slim always-on-top strip (600x52 px) at the edge of the screen showing every agent's usage in one line.
- System tray integration: sits next to the clock, hover for summary, click for full panel.
- Local settings in `~/.burnrate/` (agent toggles, warning thresholds, subscription costs for weekly efficiency, light/dark/system theme, start with Windows).
- Privacy: connects only to Anthropic (Claude Code), OpenAI (Codex), and the local Antigravity process; zero analytics, zero third-party servers.
- Unsigned installer caveat: Windows SmartScreen may show "Windows protected your PC" (More info -> Run anyway).
- Open source under Apache License 2.0 with NOTICE attribution to Patch (`patchtr.com`).
- Contact email: `info@patchtr.com`.

## Brand Commitments

- **Theme**: Dark theme (`#0e0e0e` ground, `#1a1a1a` surface, `#262626` elevated surface, `#ededed` ink, `#a8a8a8` muted, `#8f8f8f` faint, `#2a2a2a` soft border, `#4a4a4a` mid border) following Patch's monochrome identity.
- **Status accents (functional only)**: Muted earthy quota tones from the app (`--ok: #74b98c`, `--warn: #e3a344`, `--danger: #f97066`).
- **Logo**: Either the Patch Fell capital **B** mark (`/burnrate/burnrate-icon.svg`) or the "Burnrate" wordmark, never both side by side. The B goes only in square-ish spaces (app icon, favicon, tray, avatars, square social images); everywhere else (header, navbar, footer, banners, wide share images) uses the wordmark. The B replaces the Patch flower as the product mark; Patch (`patchtr.com`) attribution stays in About and Footer.
- **Typography**: Patch Fell (serif display/headings), Patch Fell SC (small-caps functional labels), Inter (UI/body), Fira Code (mono/versions/paths).

## Evidence on Hand

- Real app source and UI in `app/ui/` (`index.html`, `styles.css`, `app.js`).
- Real Burnrate `B` vector logo at `patch-automation-main/web/public/burnrate/burnrate-icon.svg` and `burnrate-icon-512.png`.
- Real GitHub repository (`https://github.com/mefepat/burnrate`), v0.1.0 release artifacts (`Burnrate_0.1.0_x64-setup.exe`, `Burnrate_0.1.0_x64_en-US.msi`), Apache-2.0 LICENSE and NOTICE.
- Real Patch founder/company copy in `patch-automation-main/web/src/content/about.ts` (Efe Muhsin Pat, Patch, `info@patchtr.com`).
- Absences (must not fabricate): no user count claims, no fake testimonials, no fake benchmarks, no fabricated macOS/Linux release dates.

## Product Principles

1. **Verifiable honesty over marketing hype**: Show real quota mechanics, exact supported agents, and upfront SmartScreen guidance rather than inflated claims.
2. **Patch monochrome discipline**: Let typography, proportion, hairlines, and functional quota color carry hierarchy—never neon SaaS gradients or decorative glow.
3. **Guided frictionless download**: Let users intentionally choose `.exe` vs `.msi` (with clear guidance and macOS/Linux coming-soon transparency) without dead links or guesswork.
4. **First-class trilingual & legal completeness**: Every section, modal, and legal notice (KVKK, Privacy, License) works cleanly in EN, TR, and DE.
