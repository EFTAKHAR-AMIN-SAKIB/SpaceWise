# 02 — Architecture

## 1. Why Tauri 2 (not Electron, not WPF)
- Disk scanning of millions of files needs native speed → Rust (parallel, low memory).
- Tiny installer (~10 MB vs ~150 MB Electron), low RAM, uses Windows' built-in WebView2.
- Web UI (React + Tailwind) gives the most beautiful, flexible design and is what AI agents write best.

## 2. High-level flow
```
React UI ──invoke(command)──▶ Rust commands ──▶ scanner / rules / cleaner / projects / db
   ▲                                                   │
   └────────── events (scan://progress, clean://progress, …) ◀──┘
```
- Long jobs (scan, duplicates, clean) run on background threads, emit progress events every ~150 ms,
  and support cancel via `AtomicBool`.
- Scan results live in Rust memory (`ScanStore`, keyed by `scan_id`). The UI requests **pages/aggregates**,
  never the whole tree (keeps IPC small and UI fast).

## 3. Folder structure (`app/`)
```
app/
  package.json  vite.config.ts  tailwind.config.ts  tsconfig.json
  src/
    main.tsx  App.tsx
    app/            router.tsx, Layout.tsx (sidebar + topbar), providers
    pages/          Dashboard, SmartClean, Categories, DevProjects, AiTools,
                    Explorer, LargeOld, Duplicates, History, Settings, ScanProgress, CleanResult
    components/
      ui/           shadcn components
      DriveCard, SafetyBadge, SafetyBar, SizeText, ItemRow, GroupCard, InfoDrawer,
      SelectionCart, ReviewCleanDialog, Treemap, CategoryTile, ProjectRow, AiToolCard,
      EmptyState, ErrorState, RunningAppWarning, CloudSyncBadge
    lib/            api.ts (typed invoke wrappers), events.ts, format.ts (bytes, dates), utils.ts
    stores/         scanStore.ts, selectionStore.ts, settingsStore.ts
    i18n/           index.ts, en.json, bn.json
    types/generated/  (ts-rs output — do not edit by hand)
  src-tauri/
    Cargo.toml  tauri.conf.json  capabilities/
    resources/rules/cleanup-rules.json      (copied from /rules seed, then evolved)
    src/
      main.rs  lib.rs  state.rs  error.rs
      commands/   drives.rs scan.rs results.rs projects.rs ai_tools.rs clean.rs
                  duplicates.rs history.rs settings.rs system.rs
      scanner/    walker.rs tree.rs progress.rs quick.rs categories.rs
      rules/      model.rs loader.rs paths.rs (env var expansion) matcher.rs guard.rs classify.rs
      projects/   detect.rs git.rs
      cleaner/    preflight.rs executor.rs recycle.rs commands_runner.rs
      platform/   windows.rs (attributes, size on disk, admin, known folders, recycle bin info,
                  running processes, open in explorer, relaunch as admin)
      db.rs       (rusqlite: history, settings)
      sandbox.rs  (sandbox mode path remapping + delete restriction)
  scripts/
    make-sandbox.ps1   (creates fake test data — see docs/06)
```

## 4. Core data model (Rust structs, exported to TS with ts-rs)
```rust
enum Safety { Safe, Rebuildable, Review, NotRecommended, Locked }  // Locked only from guard.rs

enum Category { SystemJunk, BrowserCache, AppCache, AiTools, DevCache, DevArtifacts,
  Screenshots, Downloads, Videos, Photos, Audio, Documents, Archives, Installers,
  DiskImages, VirtualDisks, Other }

struct DriveInfo { letter: String, label: String, kind: String /* SSD|HDD|Removable|Network */,
  fs: String, total: u64, free: u64 }

struct ScanProgress { scan_id: String, files: u64, dirs: u64, bytes: u64,
  current_path: String, errors: u64, elapsed_ms: u64, phase: String }

struct Item {            // one deletable unit (a file or a folder treated as a whole)
  id: u64, path: String, name: String, is_dir: bool,
  size: u64,             // logical size
  size_on_disk: u64,     // allocated size (what you actually free) — use this as the headline
  file_count: u64, modified: i64, accessed: i64,
  safety: Safety, category: Category, rule_id: Option<String>,
  flags: ItemFlags }

struct ItemFlags { cloud_synced: bool, cloud_placeholder: bool, requires_admin: bool,
  app_running: Option<String>, in_project: Option<u64>, locked: bool, reparse_point: bool }

struct RuleGroup { rule_id: String, title: String, safety: Safety, category: Category,
  item_count: u64, total_on_disk: u64, why: String, impact: String, undo: String,
  close_apps: Vec<String>, command: Option<String>, requires_admin: bool }

struct Project { id: u64, root: String, name: String, stacks: Vec<String> /* node, python, rust… */,
  total: u64, rebuildable: u64, last_activity: i64, git: GitState, artifact_item_ids: Vec<u64> }

enum GitState { Synced, Uncommitted, Unpushed, NoRemote, NotGit, Unknown }
```

## 5. Tauri commands (IPC contract)
| Command | Input | Output / events |
|---|---|---|
| `list_drives` | – | `Vec<DriveInfo>` |
| `start_scan` | `{ mode: "quick"\|"full", roots: Vec<String> }` | `scan_id`; events `scan://progress`, `scan://done`, `scan://error` |
| `cancel_scan` | `scan_id` | – |
| `get_summary` | `scan_id` | totals by safety & category, reclaimable headline |
| `get_rule_groups` | `scan_id, safety?` | `Vec<RuleGroup>` |
| `get_items` | `scan_id, filter {rule_id?, category?, min_size?, older_than_days?, path_prefix?}, sort, page, page_size` | `{ items, total }` |
| `get_tree_children` | `scan_id, node_id?` | children with sizes (for treemap/explorer) |
| `get_projects` | `scan_id` | `Vec<Project>` (git status computed lazily, cached) |
| `get_ai_tools` | `scan_id` | per-tool breakdown + running state |
| `find_duplicates` | `scan_id, min_size` | events `dup://progress`, result groups |
| `preflight_clean` | `scan_id, item_ids, confirmed_overrides: Vec<item_id>` | `PreflightReport { ok, blocked, warnings, total, plan_id }` |
| `execute_clean` | `plan_id, mode: "recycle"\|"permanent_safe_only"` | events `clean://progress`; `CleanResult` |
| `backup_items` | `scan_id, item_ids, dest_folder` | zip file path (used by the Override dialog) |
| `get_history` / `get_recycle_bin_info` / `empty_recycle_bin` | – | – |
| `open_in_explorer` | `item_id` | – |
| `get_settings` / `save_settings` | – | – |
| `is_admin` / `relaunch_as_admin` | – | – |

Frontend wraps each in `src/lib/api.ts` with generated types. No `any`.

## 6. Scanner design (important details)
- **Parallel walk:** `jwalk` with rayon; one walk per root. Skip following **reparse points**
  (junctions/symlinks) to avoid loops and double counting — record them with `reparse_point` flag.
- **Memory strategy:** keep every directory node (arena `Vec<Node>` with parent index + aggregated sizes);
  keep individual file entries only if ≥ 1 MB or matched by a rule/category of interest; smaller files
  roll up into their directory totals and per-category counters. Target < 600 MB RAM for 1M files.
- **Size on disk:** use `GetCompressedFileSizeW` (handles NTFS compression, sparse files, cloud placeholders).
- **Hard links:** if a file has `nNumberOfLinks > 1`, count it once per (volume serial, file index).
  Matters for pnpm stores and WinSxS.
- **Cloud files:** detect OneDrive/Dropbox/Google Drive roots (env `%OneDrive%`, `%OneDriveCommercial%`,
  registry-free heuristics + known folder names) → `cloud_synced`. Attributes
  `FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS` / `OFFLINE` → `cloud_placeholder` (uses ~0 bytes locally).
- **Access denied:** count and continue; never crash. Show "N folders couldn't be read (run as admin to include)".
- **Rule matching during walk:** when a directory matches a rule with `target: "self"`, record it as one
  Item (with total size) and **do not create child items** (still descend for size, but cheaply).
- **Project detection during walk:** a directory containing a project marker becomes a project root (see docs/05).
- **Quick scan:** expand rule paths, measure only those locations (parallel), no full tree.
- **Cancel** at any time; partial results are discarded.

## 7. Cleaning pipeline
1. UI sends `item_ids` → `preflight_clean`:
   - re-resolve paths from ScanStore; canonicalize; must still exist;
   - **guard check** → Locked → `blocked` with reason (no override possible);
   - re-classify; if an item is `NotRecommended` and its id is not in `confirmed_overrides` → `blocked`
     ("needs your confirmation"); confirmed ones are listed separately as `overrides` in the report;
   - check `close_apps` processes running (sysinfo) → warning "Close Chrome first" (block for caches);
   - check cloud_synced → warning; check project git state for artifacts → info;
   - sandbox mode: anything outside sandbox root → blocked.
2. UI shows the report in the Review & Clean dialog (Review-level items need an "I've reviewed these" checkbox;
   Not recommended items are listed first, in red, with their impact text).
   Override flow (before preflight): when the user ticks a Not recommended item, the Override dialog shows
   what will break, an "I understand this can't be undone" checkbox, a text box requiring `DELETE`, and an
   optional "Make a backup copy first" (zip via `backup_items(item_ids, dest)` command). Only then is the id
   added to `confirmed_overrides` in the selection store.
3. `execute_clean(plan_id)`: per item, Recycle Bin via `trash` crate (batch where possible). Permanent delete only for
   Safe items when the user turned that setting on (default OFF). Not recommended items: Recycle Bin only.
   Locked/in-use files are skipped with reason.
   **Never auto-fallback to permanent delete.**
4. Each result row is written to SQLite `history` (time, path, size, method, status, reason).
5. Results screen: freed (or "moved to Recycle Bin — empty it to free space"), skipped list, "Open Recycle Bin".

## 8. Persistence (SQLite in `%LOCALAPPDATA%\SpaceWise\spacewise.db`)
- `settings(key TEXT PRIMARY KEY, value TEXT)`
- `history(id, run_id, ts, path, size_on_disk, rule_id, safety, method, status, reason)`
- `scan_cache(root, finished_at, summary_json)` (optional, for "last scan" on dashboard)

## 9. Windows specifics
- Manifest: run **as invoker** (normal user). Offer "Restart as administrator" for system junk.
- Resolve known folders via `SHGetKnownFolderPath` (Downloads/Pictures may be moved to D: or OneDrive).
- Recycle Bin size via `SHQueryRecycleBinW`; empty via `SHEmptyRecycleBinW` (with confirmation).
- Open in Explorer: `explorer.exe /select,"<path>"`.
- Long paths: use `\\?\` prefix internally where needed.

## 10. Frontend architecture
- Router pages from sidebar. Zustand stores: `scanStore` (current scan id, progress, summary),
  `selectionStore` (selected item ids + sizes per safety; persisted per scan), `settingsStore`.
- All lists virtualized. Sizes formatted with `format.ts` (KB/MB/GB, 1 decimal). Dates relative ("3 months ago").
- Dark theme default; light theme supported via CSS variables (see docs/04).
