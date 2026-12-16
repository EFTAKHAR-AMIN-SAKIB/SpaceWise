# 07 — Build Plan (phases)

Each phase: **read only the listed docs → short plan → implement → run checks → update PROGRESS.md →
git commit → Bangla report to owner (what's done, how to test click-by-click, what's next).**
Definition of done for every phase: typecheck + lint + `cargo test` + `cargo clippy -D warnings` pass, and
`npm run tauri dev` opens the app without errors.

---
## Phase 0 — Environment check & setup
Read: CLAUDE.md. Tasks:
- Check `node -v` (need LTS ≥ 20), `npm -v`, `git --version`, `rustc -V`, `cargo -V`, `rustup default` (must be `stable-x86_64-pc-windows-msvc`),
  MSVC Build Tools ("Desktop development with C++"), WebView2 (preinstalled on Win 10/11).
- For anything missing: give the owner exact Bangla install steps (official download links, which checkbox to tick), wait, re-check.
- `git init`, `.gitignore` (node_modules, target, dist, *.db, .env), first commit.
Done when: all tools report versions.

## Phase 1 — App skeleton + UI shell
Read: docs/02 §3, docs/04, design/ui-mockup.html. Tasks:
- Scaffold Tauri 2 + React + TS + Vite in `app/` (create-tauri-app, react-ts template). App name SpaceWise, identifier `com.spacewise.app`.
- Tailwind + shadcn/ui + lucide-react + Zustand + React Router + i18next (en/bn files with initial keys).
- Theme tokens from docs/04 (CSS variables, dark default, light supported).
- Layout: sidebar, top bar, all pages as placeholders **with realistic mock data** so the owner sees the design
  (Dashboard and Smart Clean should look like the mockup). SafetyBadge, SizeText, DriveCard, GroupCard, SelectionCart, InfoDrawer components.
- Window settings (1280×800, min 1100×700), app icon placeholder.
Done when: the owner can click through all pages and it looks like the mockup.

## Phase 2 — Drives + scanner engine (read-only)
Read: docs/02 §4–6. Tasks:
- Rust: `list_drives` (sysinfo + drive type), `start_scan`/`cancel_scan` with progress events, arena tree,
  size-on-disk, hardlink dedupe, reparse points skipped, access-denied counting, cloud flags.
- `get_tree_children`, `get_summary` (totals, by category via extension map), top big folders, large files list.
- ts-rs type export; `src/lib/api.ts`; Dashboard uses real drives; Scanning screen with live progress; Explorer page shows real tree list (treemap can wait).
Done when: full scan of a real drive works, numbers roughly match File Explorer, UI never freezes, cancel works.

## Phase 3 — Rules engine + hard guard + sandbox
Read: docs/03, rules/cleanup-rules.seed.json, docs/06 §1–3. Tasks:
- Copy seed to `src-tauri/resources/rules/cleanup-rules.json`; loader with validation (clear error if invalid).
- Path resolver (env vars, known folders, sandbox remap), glob matcher, dir_names + markers + requires_inside + gitignored + min_age.
- `guard.rs` with exhaustive unit tests. Precedence logic + location defaults. Quick scan mode.
- `make-sandbox.ps1` + Rust fixture builder + golden integration test. Sandbox banner in UI.
- `get_rule_groups`, `get_items`. Dashboard hero numbers become real.
Done when: all tests pass; sandbox scan shows every fixture with the expected level.

## Phase 4 — Smart Clean screen
Read: docs/04 §3.3, §4. Tasks: tabs by safety, GroupCards with tri-state selection, virtualized item rows,
InfoDrawer (why/impact/undo/command/path/open in Explorer), selection store + sticky cart,
**nothing pre-selected**, per-tab helper buttons ("Select all Safe", "Select build files of inactive projects"),
Not recommended tab with the Override dialog (docs/04 §3.10) storing `confirmed_overrides`.
Done when: selecting/deselecting is fast with 50k items and the cart totals are correct.

## Phase 5 — Categories, Large & Old, Big folders, Treemap
Read: docs/04 §3.4, §3.7, §3.8. Tasks: category engine (extension + location maps incl. Screenshots by folder and
filename pattern), Downloads sub-groups, filters, image thumbnails (small, lazy, from Rust as cached JPEGs or via asset protocol),
Large & Old tabs, Explorer treemap (d3-hierarchy) + breadcrumb + context menu.
Done when: each dashboard tile opens the right filtered list.

## Phase 6 — Dev Projects + AI Tools
Read: docs/05, docs/04 §3.5–3.6. Tasks: project detection during scan, last activity, git status (CLI, timeouts, cached),
Dev Projects page + "Clean build files"; AI Tools page with per-tool buckets and running-process checks.
**Calibration:** read-only check of the owner's real `%USERPROFILE%`, `%APPDATA%`, `%LOCALAPPDATA%` for the AI tool
folders in docs/05; report what exists and sizes (Bangla summary); propose rule updates; apply after owner OK.
Done when: owner sees their real projects and AI tools with correct statuses.

## Phase 7 — Cleaning pipeline
Read: docs/02 §7–8, docs/04 §3.9. Tasks: `preflight_clean` (guard, re-classify, exists, running apps, cloud, git info, sandbox),
Review & Clean dialog, `execute_clean` (trash crate; permanent only for Safe when the user turned the setting ON; Not recommended only with
confirmed override and only to Recycle Bin; never auto-fallback), `backup_items` (zip) for the override dialog,
progress events, Result screen, SQLite history + History page, Recycle Bin info/empty (with confirm), official cache commands (optional run, show output).
Done when: in sandbox, cleaning moves files to Recycle Bin, history is correct, Locked items are never touched,
and unconfirmed Not recommended items are refused by the backend.

## Phase 8 — Duplicates
Tasks: size groups → first+last 64 KB hash → full blake3 for candidates, progress + cancel, skip Locked/Not recommended and < 1 MB by default,
UI groups with "Keep newest/oldest" helpers. Done when: sandbox duplicates are found; no false positives.

## Phase 9 — Settings, Bangla, admin, exclusions
Tasks: Settings page persisted in SQLite; full Bangla translation (`bn.json` + `rules.bn.json`) reviewed for natural wording;
excluded folders respected by scanner; `is_admin` + "Restart as administrator"; thresholds.
Done when: switching to বাংলা translates everything including rule explanations.

## Phase 10 — Polish, performance, real-disk dry run, installer
Tasks: loading/empty/error states everywhere, keyboard nav, reduce-motion, perf profiling against targets (docs/06 §5),
memory check, **real-disk dry run with the owner** (scan only, review lists, fix rules), app icon, version 1.0.0,
NSIS installer via `npm run tauri build`, release build has sandbox OFF.
Done when: installer works on the owner's PC and the dry-run review found no wrong "Safe" items.

## Phase 11 — Final QA
Run the full checklist in docs/06 §4 with the owner, fix issues, tag `v1.0.0`.
