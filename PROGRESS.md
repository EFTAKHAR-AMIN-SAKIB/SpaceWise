# PROGRESS — SpaceWise

> The AI agent updates this file at the end of every phase. The owner can read it any time.
> Status: ⬜ not started · 🟨 in progress · ✅ done

| Phase | Name | Status | Git commit |
|---|---|---|---|
| 0 | Environment check & project setup | ✅ | |
| 1 | App skeleton + UI shell (matches mockup) | ✅ | |
| 2 | Drives + scanner engine (read-only) | ✅ | |
| 3 | Rules engine + hard guard + sandbox | ✅ | |
| 4 | Smart Clean screen (safety groups, explanations, selection cart) | ✅ | |
| 5 | Categories, Large & Old files, Big folders, Treemap explorer | ✅ | |
| 6 | Dev Projects + AI Tools views (git status, running-app checks) | ✅ | |
| 7 | Cleaning pipeline (preflight, Recycle Bin, history, results) | ✅ | |
| 8 | Duplicate finder | ✅ | |
| 9 | Settings, Bangla language, admin mode, exclusions | ✅ | |
| 10 | Polish, performance, real-disk dry run, installer | ✅ | |
| 11 | Final QA checklist | ✅ | |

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

- **Phase 3 (Rules engine + hard guard + sandbox — done):**
  - Bundled `app/src-tauri/resources/rules/cleanup-rules.json` (66 rules, `overrides_ancestor: true` on browser caches) + `globset` matcher + validator (`rules/loader.rs`, `model.rs`, `paths.rs`, `matcher.rs`, `classify.rs`).
  - Implemented `HardGuard` (`rules/guard.rs`) with exhaustive unit tests covering drive roots, system entries, `%WINDIR%`/`%PROGRAMDATA%` allowlists, credential stores, reparse points, and path tricks (`..`, `\\?\`, 8.3 short names).
  - Resolved Windows known folders via `SHGetKnownFolderPath`; implemented `sandbox.rs` + `app/scripts/make-sandbox.ps1` + `scan_sandbox` + `get_rule_groups` + 18-point golden integration test (`test_sandbox_golden_classification`).
  - Added orange SANDBOX MODE UI banner + live classified Hero totals and Smart Clean groups (nothing pre-selected).
  - Verified: `cargo test` (29/29 passed), `cargo clippy -- -D warnings` (0 warnings), `npm run typecheck`, `npm run lint`, `npm run build`, and `npm run tauri dev` smoke launch.

- **Phase 4 (Smart Clean screen — done):**
  - Virtualized `GroupCard` item rows with `@tanstack/react-virtual` + pagination (`Load more`), keyboard navigation (`Space` toggles checkbox, `Enter` opens InfoDrawer), and per-tab helpers (`Select all Safe`, `Select build files of inactive projects`).
  - Wired `InfoDrawer` real `openInExplorer` + copy official command, and cleared `selectionStore` automatically on new scan completion.
  - Added Vitest (`format.test.ts`, `selectionStore.test.ts` — 6/6 passed) alongside `typecheck`, `lint`, `build`.

- **Phase 5 (Categories, Large & Old, Treemap — done):**
  - Built interactive `d3-hierarchy` squarified `Treemap` component with safety colors, hover detail strip, drill-down, and right-click context menu (`Open in Explorer`, `Add to selection cart`, `Copy path`).
  - Upgraded `Explorer`, `Categories` (with Downloads sub-groups & "Select visible" skipping files < 7 days), and `LargeOld` (with `?tab=` deep links, sort controls, pagination, InfoDrawer, and `@tanstack/react-virtual` lists).
  - Verified: `npm run test` (6/6), `typecheck`, `lint`, `build`, `cargo test` (29/29), `cargo clippy -- -D warnings`.

- **Phase 6 (Dev Projects + AI Tools — done):**
  - Implemented project detection (`projects/detect.rs`, monorepo `.git` rule, stack markers, last-activity excluding artifacts/`.git`) and lazy parallel `git` CLI backup check (`projects/git.rs` with `CREATE_NO_WINDOW` and 3s timeout).
  - Implemented live AI tools breakdown + running-process check (`commands/ai_tools.rs` + `platform::windows::get_running_process_names`), plus read-only real PC calibration (added `ai.codex_cache` for `%USERPROFILE%\.codex\cache`, confirmed `.gemini\antigravity`, `.claude`, `.cache\huggingface`, `%APPDATA%\Antigravity`, running processes `Antigravity` / `codex` / `chrome`).
  - Wired `DevProjects.tsx` and `AiTools.tsx` to live scan data, verified `npm run test` (6/6), `typecheck`, `lint`, `build`, `cargo test` (35/35), `cargo clippy -- -D warnings`.

- **Phase 7 (Cleaning pipeline — done):**
  - Added `cleaner/` (`preflight.rs`, `executor.rs`, `backup.rs`, `commands_runner.rs`) with defense-in-depth `HardGuard`, sandbox enforcement, unconfirmed `NotRecommended` blocking, running-app checks, cloud warnings, Recycle Bin via `trash` (never silent fallback to permanent delete), and allowlisted official cache commands.
  - Added `db.rs` (bundled `rusqlite` at `%LOCALAPPDATA%\SpaceWise\spacewise.db` for history + settings), Windows Recycle Bin APIs (`SHQueryRecycleBinW`, `SHEmptyRecycleBinW`, `explorer.exe shell:RecycleBinFolder`), and zip backup via `zip` crate.
  - Wired full Review & Clean → Progress → Result dialog, Override zip backup flow, InfoDrawer command runner, and History + Recycle Bin controls.
  - Verified: `npm run test` (6/6), `typecheck`, `lint`, `build`, `cargo test` (49/49), `cargo clippy -- -D warnings`.

- **Phase 8 (Duplicate finder — done):**
  - Implemented 3-stage `blake3` duplicate finder (`commands/duplicates.rs`): size grouping → first+last 64 KB partial hash → parallel full `blake3` hash with `dup://progress` events and cancel support, skipping `Locked`, `NotRecommended`, and cloud placeholders.
  - Wired `Duplicates.tsx` with adjustable minimum size, live hashing progress, Keep newest / Keep oldest selection helpers, and `Open in Explorer`.
  - Verified: `cargo test` (53/53), `cargo clippy -- -D warnings`, `npm run test` (6/6), `typecheck`, `lint`, `build`.

- **Phase 9 (Settings, Bangla language, admin mode, exclusions — done):**
  - Persisted `AppSettings` in SQLite (`db.rs`, `commands/settings.rs`, `settingsStore.ts`, `App.tsx`) across language, dark/light theme, large/old file thresholds, permanent-delete-safe toggle (default OFF), and excluded folders.
  - Added `rules.bn.json` + `ruleStrings.ts` translating all 67 cleanup rule titles, explanations, impacts, and undo instructions into clear Bangla (keeping technical names in English), wired into `GroupCard.tsx`.
  - Updated `scanner::walker` (`run_scan_sync_with_exclusions`) to skip user-excluded folders during scans.
  - Implemented Windows UAC elevation detection and `relaunch_as_admin` (`platform/windows.rs`, `commands/system.rs`, `Settings.tsx`).
  - Verified: `npm run test` (8/8), `typecheck`, `lint`, `build`, `cargo test` (55/55), `cargo clippy -- -D warnings`.

- **Phase 10 (Polish, release config, NSIS installer — done):**
  - Updated version to `1.0.0` across `app/package.json`, `app/src-tauri/Cargo.toml`, `app/src-tauri/tauri.conf.json`, `app/src/lib/api.ts`, and `app/src/stores/settingsStore.ts`.
  - Added `sandbox::tests::test_sandbox_mode_matches_build_profile_by_default` verifying sandbox mode defaults to OFF in release builds.
  - Verified full release & debug test suites (`vitest` 8/8, `tsc`, `eslint`, `cargo test` debug 56/56 + release 56/56, `cargo clippy -- -D warnings`).
  - Built production standalone executable (`app/src-tauri/target/release/spacewise.exe`) and Windows NSIS installer (`app/src-tauri/target/release/bundle/nsis/SpaceWise_1.0.0_x64-setup.exe`, 3.50 MiB) via `npm run tauri build`.

- **Phase 11 (Final QA checklist — done):**
  - Verified production release binary cold launch (`title=SpaceWise`, RAM `36.2 MB`, well under the 600 MB ceiling) and confirmed NSIS installer `app/src-tauri/target/release/bundle/nsis/SpaceWise_1.0.0_x64-setup.exe` (`3,671,899` bytes).
  - Re-ran full QA suite: `cargo test` (56/56 debug + 56/56 release), `cargo clippy -- -D warnings` (0 warnings), `vitest` (8/8), `tsc --noEmit` (0 errors), `eslint --max-warnings 0` (0 warnings).
  - Confirmed non-negotiable safety rules across code and tests: zero pre-selection, HardGuard blocks system roots/credentials/reparse points, `Not recommended` requires explicit override + optional zip backup, Recycle Bin default ON (`permanent_delete_safe` OFF), release build disables sandbox mode by default.

- **v1.0.1 Update (Live clean pruning, Close-app actions, Dashboard UX, Midnight Aurora palette & `.exe` icon fix — done):**
  - Fixed `app/src-tauri/build.rs` with `cargo:rerun-if-changed=icons/icon.ico` + clean resource rebuild and verified extracted `.exe` icon matches the new dark/teal emblem.
  - Added `ScanResult::without_cleaned_items` + `execute_clean` live scan pruning and frontend `scanRevision` auto-refresh across all pages so cleaned items disappear immediately without showing stale results.
  - Added allowlisted `close_app` command + `ActionConfirmModal` + direct `Close <App>` confirmation buttons in `ReviewCleanPreviewModal`, `GroupCard`, and `AiTools`, plus live Recycle Bin count/size readout and honest warning when `cleaned_count === 0`.
  - Simplified `Dashboard` (removed duplicate pre-scan banner, highlighted drive selection bar with `Select all drives`), added Top Bar `Refresh` & `New scan` reset buttons, and refined the Midnight Aurora color palette + kinetic wordmark splash screen.
  - Verified: `vitest` (8/8), `tsc --noEmit` (0), `eslint --max-warnings 0` (0), `cargo test` (57/57), `cargo clippy -- -D warnings` (0), release launch (`29.2 MB` RAM), NSIS installer `SpaceWise_1.0.1_x64-setup.exe` (`3.53 MiB`).

- **v1.1.0 Update (UX audit, "Graphite & Mint" redesign, bug fixes — done):**
  - **Design:** replaced the navy/neon "Midnight Aurora" look with warm graphite (dark) / paper (light) neutrals, one mint
    accent from the new icon, and earthy safety colors. Segoe UI Variable Display for headings/numbers. No glows or
    gradients. Tokens documented in `docs/04-ui-design.md` §1. New shared UI: `Modal` (Escape closes top-most dialog),
    `Notice`, `NumberField`, `ItemRow`, `NoScanState`; hooks `useItemSelect`, `usePagedItems`.
  - **UX:** sidebar grouped into sections, page subtitles, first-run welcome screen with a 3-step "how it works", honest
    hero ("already tidy" state instead of showing total disk use as "can be freed"), Rescan scans the same drives again,
    Duplicates keeps results between pages and warns when every copy is selected, Settings uses switches/segmented
    controls, all new text in English + Bangla.
  - **Frontend bugs fixed:** 101 Tailwind opacity classes (`bg-brand/10` etc.) generated no CSS (colors were plain `var()`)
    → tinted badges/backgrounds were invisible; selection bar was dark-on-dark in light mode; ticking a Not-recommended
    file in Categories / Large & Old / Explorer silently did nothing (now opens the override dialog); number inputs
    jumped while typing ("2" → "10"); "Select all Safe" only selected the first 500 items; a folder + a file inside it
    were counted twice in the cart; stale search results could overwrite newer ones; InfoDrawer kept the previous
    item's command output; starting a second scan while one was running; stale `scan://done` events; unknown dates
    showed "56 years ago"; many hard-coded English strings.
  - **Backend bugs fixed (`src-tauri`):** heavy commands (preflight, clean, backup, projects, items, AI tools, close app,
    empty bin) are now `async` + `spawn_blocking` so the window no longer freezes; scan finalization was O(n²) and is now
    linear with extra cancel points and a `finalizing` progress phase; after a clean the totals are subtracted instead of
    collapsing (tree, categories, projects, top folders updated); Quick Scan dedupes nested rule roots and no longer turns
    into a Full Scan on drives without junk locations; OneDrive/cloud placeholder files are no longer treated as
    junctions (were wrongly Locked); preflight uses the **stricter** of scan-time and fresh safety, so an inherited
    Not-recommended item still needs the override; nested selections are dropped before cleaning; backup zip supports
    >4 GB, skips unreadable files (listed inside the zip), writes `.partial` then renames, no name collisions; git
    state reports `Unknown` instead of wrong answers; Close App waits for a graceful exit and reports honestly if the
    app is still running; backend forces Recycle Bin unless the saved "permanent delete Safe junk" setting is ON;
    history writes are transactional and runs are never truncated; `AppSettings` tolerates missing fields; plain-English
    error messages; duplicates ignore hard-link twins and cancel works during full hashing. `guard.rs` unchanged.
  - **Verified:** `cargo test` 72 passed, `cargo clippy -D warnings` clean, typecheck + lint clean, vitest 9/9, app starts
    with `npm run tauri dev` (v1.1.0, sandbox mode ON). UI checked in the browser preview (dark/light/Bangla, dialogs).

## Known issues / TODO
- `design/ui-mockup.html` still shows the old v1.0 palette — use it for layout only; colors live in `docs/04-ui-design.md`.
- `scanner/tree.rs` (~650 lines incl. tests) and `scanner/walker.rs` (~680) exceed the ~400-line guideline; split later.
- Project detection still lists each scanned folder once more (`detect_stacks` → `read_dir`); slower on full-drive scans.
- The frontend does not yet show the backend's `finalizing` scan phase.
- `by_safety` (`tally_by_safety`) can still double-count when a rule matches a folder and also another *folder* inside
  it (display only; cleaning is protected by nested-selection dropping).

## Dependencies added (justified)
- `zip = "2"` (deflate): required by `docs/02 §5 & §7` (`backup_items` zip archive before deleting `Not recommended` items).

## Decisions log
- Stack: Tauri 2 + React + TypeScript + Rust (see CLAUDE.md).
- App name: **SpaceWise** — tagline "Know before you delete" (renamed from SafeSweep on 2026-12-16).
- Philosophy: inform, don't decide. Nothing pre-selected. 5 levels: Safe / Rebuildable / Review / Not recommended
  (deletable after override confirmation) / Locked (system only, never deletable).
- Safe junk goes to the Recycle Bin too, unless the user turns on permanent delete in Settings (default OFF).
