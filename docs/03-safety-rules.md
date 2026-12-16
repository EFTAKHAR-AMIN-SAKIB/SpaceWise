# 03 — Safety Rules Engine (the heart of SpaceWise)

Classification answers two independent questions for every item:
- **Category** — *what is it?* (Videos, Downloads, DevArtifacts…) → from extension/location maps.
- **Safety** — *can it be deleted without harm?* → from the **guard** + **rules** + **defaults**.

## 1. Order of decision (highest priority first)
**Philosophy: inform, don't decide.** The safety level is a recommendation. The user may delete anything
except **Locked** items. **Not recommended** items need an explicit override confirmation (docs/04 §3.10).

1. **Hard guard (Rust code, `guard.rs`)** — if the path is Windows/system-critical → `Locked`.
   Cannot be deleted, no override, JSON rules can never change this. Only the guard's in-code allowlist can (see §3).
2. **Matching rules** from `cleanup-rules.json`:
   - The **most specific** match wins (longest literal path prefix; for `dir_names` rules, deepest match).
   - On a tie, the stricter level wins: Not recommended > Review > Rebuildable > Safe.
   - A `not_recommended` rule on an ancestor wins over a `safe` rule on a descendant **unless** the descendant rule
     sets `"overrides_ancestor": true` (used for e.g. `Cache` folders inside an app's profile).
3. **Location defaults** (no rule matched):
   - A detected **project root folder itself**, and source files inside it → `NotRecommended`
     ("This is your project's code").
   - Inside user known folders (Desktop, Documents, Downloads, Pictures, Videos, Music) → `Review`.
   - Inside `%APPDATA%` / `%LOCALAPPDATA%` unmatched → `Review` with note "App data — we don't recognize this app".
   - Anywhere else → `Review`.
4. **Never** default to `Safe`. Never pre-select anything.

## 2. Rule file format (`rules/cleanup-rules.seed.json` → `src-tauri/resources/rules/cleanup-rules.json`)
```jsonc
{
  "id": "browser.chrome_cache",          // unique, dotted
  "title": "Google Chrome cache",
  "category": "browser_cache",
  "safety": "safe",                      // safe | rebuildable | review | not_recommended  (locked = guard only)
  "match": {
    "paths": ["%LOCALAPPDATA%\\Google\\Chrome\\User Data\\*\\Cache"],  // env vars + globs (* = one level, ** = any depth)
    "dir_names": ["node_modules"],       // OR: match any folder with this name anywhere…
    "requires_marker": ["package.json"], // …only if its parent folder contains one of these (globs ok, e.g. "*.csproj")
    "requires_inside": ["pyvenv.cfg"],   // …and/or the folder itself contains one of these
    "file_globs": ["thumbcache_*.db"],   // match files by name inside `paths`
    "extensions": ["iso", "img"],        // match files by extension (with paths or anywhere)
    "requires_gitignored": false,        // only match if the project's .gitignore ignores it
    "min_age_days": 0                    // only items not modified for N days
  },
  "target": "self",                      // self = delete the matched folder/file; contents = delete what's inside, keep folder
  "why": "Plain-language reason it is safe / unsafe.",
  "impact": "What the user will notice after deleting.",
  "undo": "How to get it back.",
  "close_apps": ["chrome.exe"],          // must not be running while cleaning
  "command": null,                       // optional official cleanup command, e.g. "npm cache clean --force"
  "action": "delete",                    // delete | command_only | open_tool | none
  "requires_admin": false,
  "overrides_ancestor": false
}
```
- Path variables supported: `%USERPROFILE% %APPDATA% %LOCALAPPDATA% %TEMP% %WINDIR% %PROGRAMDATA%
  %SYSTEMDRIVE% %ONEDRIVE%` + known folders `{Downloads} {Pictures} {Videos} {Music} {Documents} {Desktop}`
  (resolved with `SHGetKnownFolderPath`, because users move these).
- In **sandbox mode**, all variables resolve inside `%TEMP%\spacewise-sandbox\FakeProfile\…` (see docs/06).
- Translations: `src/i18n/rules.bn.json` keyed by rule id (`title`, `why`, `impact`, `undo`).
- `action: "command_only"` → app never raw-deletes; it shows/runs the official command (e.g. pnpm store).
- `action: "open_tool"` → app opens Windows Disk Cleanup / Storage Sense instead of deleting itself.

## 3. Hard guard → `Locked` (implement in Rust, with unit tests for every line)
The guard protects **Windows and system integrity only**. Everything that is "only" the user's data
(AI history, `.git`, `.env`, keys, browser profiles, virtual disks, project folders) is **not** in the guard —
those are `not_recommended` rules, so the user can still decide after a strong warning.

Lock (never deletable) if the canonical path is, or is inside, any of:
- Any drive root itself (`C:\`, `D:\` …) and `System Volume Information`, `$Recycle.Bin` (use API instead),
  `Recovery`, `Boot`, `EFI`, `$WinREAgent`, `pagefile.sys`, `hiberfil.sys`, `swapfile.sys`, `DumpStack.log*`.
- `%WINDIR%` — **except** in-code allowlist: `%WINDIR%\Temp\*`, `%WINDIR%\Minidump\*`, `%WINDIR%\MEMORY.DMP`,
  `%WINDIR%\SoftwareDistribution\Download\*` (admin only), `%WINDIR%\ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache\*` (admin only).
- `%PROGRAMFILES%`, `%PROGRAMFILES(X86)%`, `%PROGRAMDATA%` — **except** allowlist:
  `%PROGRAMDATA%\Microsoft\Windows\WER\ReportArchive\*`, `…\WER\ReportQueue\*`.
- `C:\Users` itself, the user profile root itself, other users' profiles, and these **folders themselves**
  (their contents are classified normally): `%USERPROFILE%\{Desktop,Documents,Downloads,Pictures,Videos,Music,AppData,OneDrive*}`,
  `%APPDATA%`, `%LOCALAPPDATA%`.
- Windows credential stores: `%APPDATA%\Microsoft\Credentials`, `%LOCALAPPDATA%\Microsoft\Credentials`, `%APPDATA%\Microsoft\Protect`.
- SpaceWise's own install folder and `%LOCALAPPDATA%\SpaceWise`.
- Reparse points (junctions/symlinks) as deletion targets (MVP: skip them; never follow them).

Moved out of the guard into `not_recommended` rules (user can override): `.git` folders, project root folders,
`.env`/`*.pem`/`*.key`/`id_rsa*`, `~/.ssh`, `~/.aws`, `~/.gitconfig` and other dev credentials, virtual disks
(`*.vhdx`, `*.vmdk`…), browser profiles, AI tool history/config.

Unit tests: one test per guard entry (locked) + each allowlist entry (allowed) + path tricks
(`..`, mixed case, trailing slash, `\\?\` prefix, short 8.3 names like `PROGRA~1`). Plus: backend refuses
any `not_recommended` item that is not in `confirmed_overrides`.

## 4. Rule categories in the seed file (summary)
| Group | Examples | Safety |
|---|---|---|
| Windows junk | user/system Temp, thumbnail & icon cache, crash dumps, error reports, Delivery Optimization | Safe (some admin) |
| Windows special | Recycle Bin, Windows.old, Windows Update downloads | Review / open_tool |
| Browser caches | Chrome/Edge/Brave `Cache`, `Code Cache`, `GPUCache`, `Service Worker\CacheStorage`; Firefox `cache2` | Safe (close browser) |
| Browser profiles | Cookies, Login Data, History, Bookmarks, Extensions | Not recommended |
| Electron app caches | `%APPDATA%\<App>\{Cache,Code Cache,GPUCache,DawnCache,CachedData,CachedExtensionVSIXs,logs,Crashpad}` (VS Code, Discord, Slack, Antigravity, Cursor, Claude…) | Safe (close the app) |
| AI tools — history/config | Antigravity `conversations`, `brain`, `knowledge`; Claude Code `~/.claude` config; Cursor/VS Code `User` | Not recommended |
| AI tools — sessions/backups | Claude Code `~/.claude/projects` transcripts, `.gemini\antigravity-backup` | Review |
| AI models | Ollama, LM Studio models | Review (re-download, use `ollama rm`) |
| ML caches | Hugging Face hub cache | Rebuildable |
| Package caches | npm, yarn, pip, uv, cargo registry, gradle, maven, nuget, go, playwright, puppeteer, electron, bun, pub | Rebuildable (+ official command) |
| pnpm store | `%LOCALAPPDATA%\pnpm\store` | Rebuildable, `command_only` (`pnpm store prune`) — raw delete frees little due to hard links |
| Project artifacts | `node_modules`, `.next`, `.nuxt`, `.svelte-kit`, `.turbo`, `.parcel-cache`, `.vite`, `coverage`, `dist/build/out` (only if gitignored), `__pycache__`, `.pytest_cache`, `.mypy_cache`, `.ruff_cache`, `.venv`, Rust `target`, .NET `bin/obj`, Gradle `build/.gradle`, Maven `target`, Flutter `build/.dart_tool`, Unity `Library/Temp/Obj/Logs` | Rebuildable |
| Virtual disks | Docker/WSL `*.vhdx` | Not recommended (suggest `docker system prune`, `wsl --manage <distro> --set-sparse true`) |
| Personal | Screenshots, Downloads (installers/archives/other), disk images `.iso/.img` | Review |

## 5. Explanations — writing style (very important for the owner's users)
Every rule has 3 short plain-language sentences, no jargon. Tone: recommend, never command — the user decides:
- **why:** "These are temporary copies of web pages Chrome saved to load sites faster."
- **impact:** "Some websites may load a little slower the first time. You stay logged in."
- **undo:** "Nothing to undo — Chrome rebuilds this automatically."
For Not recommended: why = what it is; impact = what breaks or is lost (be concrete); undo = "Can't be undone" or
"Reinstall the app". The override dialog shows impact + undo in red. For Locked (guard): one fixed explanation
"Windows needs this to run. SpaceWise never deletes it." plus a per-path hint where useful (e.g. pagefile → Windows settings).

## 6. Context checks that change the verdict at runtime
- **App running** (`close_apps` in running processes) → item stays its level, but cleaning is blocked with
  "Close Antigravity first" + a "Re-check" button.
- **Project activity:** rebuildable artifacts in projects modified in the last 7 days get the note
  "You're working on this project now — you'll need to reinstall before the next run".
- **Git state** (Dev Projects): Uncommitted / Unpushed / No remote → yellow banner
  "This project has work that is only on this PC. Build files are still safe to remove, but back up your code."
- **Cloud sync:** `cloud_synced` → "Deleting here also deletes it from OneDrive (it stays 30 days in OneDrive's online recycle bin)."
- **Recent files:** Downloads/Screenshots items newer than 7 days get a "New" tag and are never bulk-selected.
