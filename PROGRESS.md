# PROGRESS — SpaceWise

> The AI agent updates this file at the end of every phase. The owner can read it any time.
> Status: ⬜ not started · 🟨 in progress · ✅ done

| Phase | Name | Status | Git commit |
|---|---|---|---|
| 0 | Environment check & project setup | ✅ | |
| 1 | App skeleton + UI shell (matches mockup) | ✅ | |
| 2 | Drives + scanner engine (read-only) | ✅ | |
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
- **Phase 0 (Environment check & setup — done):**
  - Git `2.51.0.windows.1`, Node.js `v22.19.0`, npm `10.9.3`, WebView2 Runtime `159.0.4402.55`.
  - Rust toolchain installed & verified: `rustc 1.100.1`, `cargo 1.100.1`, `clippy 0.1.100`, `rustfmt`, default `stable-x86_64-pc-windows-msvc`.
  - Visual Studio Build Tools 2022 (`17.14.47`, `Desktop development with C++` + Windows 11 SDK) installed & verified at `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools`.
  - End-to-end Rust + MSVC compile & link test passed in `%TEMP%\spacewise-sandbox\env-check` (`spacewise-env-ok`).
  - Git repository initialized on `main` with `.gitignore` and initial commit `docs: project kit`.
- **Phase 1 (App skeleton + UI shell — done):**
  - Scaffolded Tauri 2 + React 18 + TypeScript (strict) + Vite + Tailwind + Zustand + i18next (`en.json`, `bn.json`) in `app/`.
  - Implemented layout matching `design/ui-mockup.html`, dark/light theme tokens, EN/বাং toggle, zero pre-selection, InfoDrawer, SelectionCart, OverrideDialog, ReviewCleanPreviewModal, and all 10 screens with realistic mock data.
  - Added Rust `AppState` (`sandbox_mode: true` in debug), `AppError`, `commands::system::get_app_info`, generated Tauri app icons, and passed `npm run typecheck`, `npm run lint`, `npm run build`, `cargo test` (2/2), `cargo clippy -- -D warnings`, and `npm run tauri dev` smoke launch (`SpaceWise` window verified running).

- **Phase 2 (Drives + scanner engine — done):**
  - Added `ts-rs` Rust models (`models.rs`) exporting 14 TypeScript types into `app/src/types/generated/`.
  - Implemented `platform::windows` (`GetCompressedFileSizeW` size-on-disk, `GetFileAttributesW` reparse points & cloud placeholders, `GetFileInformationByHandle` hardlink dedupe, cloud root detection, `explorer.exe /select` reveal).
  - Implemented parallel read-only scanner (`scanner::walker`, `scanner::tree`, `scanner::categories`) using `jwalk` + arena tree, `list_drives` (`sysinfo`), `start_scan`/`cancel_scan` with `scan://progress`/`done`/`cancelled`/`error` events, `get_summary`, `get_tree_children`, `get_items`, `open_in_explorer`.
  - Wired Dashboard, TopBar, Sidebar, live ScanProgressModal, Explorer, Categories, and Large & Old pages to real scan data (all unknown items default to `Review`).
  - Verified: `cargo test` (20/20 passed incl. sandbox scan+cancel test), `cargo clippy -- -D warnings` (0 warnings), `npm run typecheck`, `npm run lint`, `npm run build`, and `npm run tauri dev` smoke launch.

## Known issues / TODO
- Phase 3 next: Rules engine (`cleanup-rules.json`), hard guard (`guard.rs`), sandbox fixture & golden test.

## Decisions log
- Stack: Tauri 2 + React + TypeScript + Rust (see CLAUDE.md).
- App name: **SpaceWise** — tagline "Know before you delete" (renamed from SafeSweep on 2026-12-16).
- Philosophy: inform, don't decide. Nothing pre-selected. 5 levels: Safe / Rebuildable / Review / Not recommended
  (deletable after override confirmation) / Locked (system only, never deletable).
- Safe junk goes to the Recycle Bin too, unless the user turns on permanent delete in Settings (default OFF).
