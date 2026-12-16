# PROGRESS — SpaceWise

> The AI agent updates this file at the end of every phase. The owner can read it any time.
> Status: ⬜ not started · 🟨 in progress · ✅ done

| Phase | Name | Status | Git commit |
|---|---|---|---|
| 0 | Environment check & project setup | ⬜ | |
| 1 | App skeleton + UI shell (matches mockup) | ⬜ | |
| 2 | Drives + scanner engine (read-only) | ⬜ | |
| 3 | Rules engine + hard guard + sandbox | ⬜ | |
| 4 | Smart Clean screen (safety groups, explanations, selection cart) | ⬜ | |
| 5 | Categories, Large & Old files, Big folders, Treemap explorer | ⬜ | |
| 6 | Dev Projects + AI Tools views (git status, running-app checks) | ⬜ | |
| 7 | Cleaning pipeline (preflight, Recycle Bin, history, results) | ⬜ | |
| 8 | Duplicate finder | ⬜ | |
| 9 | Settings, Bangla language, admin mode, exclusions | ⬜ | |
| 10 | Polish, performance, real-disk dry run, installer | ⬜ | |
| 11 | Final QA checklist | ⬜ | |

## Current phase notes
_(agent writes here: what was done, decisions made, how to test)_

## Known issues / TODO
_(agent writes here)_

## Decisions log
- Stack: Tauri 2 + React + TypeScript + Rust (see CLAUDE.md).
- App name: **SpaceWise** — tagline "Know before you delete" (renamed from SafeSweep on 2026-12-16).
- Philosophy: inform, don't decide. Nothing pre-selected. 5 levels: Safe / Rebuildable / Review / Not recommended
  (deletable after override confirmation) / Locked (system only, never deletable).
- Safe junk goes to the Recycle Bin too, unless the user turns on permanent delete in Settings (default OFF).
