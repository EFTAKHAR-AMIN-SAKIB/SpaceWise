# 05 — AI Tools & Developer Knowledge

This is the domain knowledge that makes SpaceWise different. Paths change between tool versions, so:
**the app must detect folders that actually exist, and Phase 6 includes a read-only "calibration" pass
on the owner's real machine** to confirm/extend these paths (report findings; never delete).

## 1. AI coding tools — what is safe vs not recommended
### Google Antigravity
- `%USERPROFILE%\.gemini\antigravity\` — live data of the Antigravity app:
  - `conversations\` (conversation files, e.g. `.pb`/`.db`) → **Not recommended**
  - `brain\<conversation-id>\` (task.md, plans, walkthroughs, artifacts) → **Not recommended**
  - `knowledge\` (knowledge items / agent memory) → **Not recommended**
  - `mcp_config.json` → **Not recommended**
- `%USERPROFILE%\.gemini\antigravity-ide\` — data used by the Antigravity IDE edition → **Not recommended** (same subfolders).
- `%USERPROFILE%\.gemini\antigravity-backup\` — snapshot created by an upgrade migration → **Review**
  (may be the most complete copy of old history).
- `%APPDATA%\Antigravity\` and `%APPDATA%\Antigravity IDE\` — VS Code-style app folder:
  - `User\` (settings, `globalStorage\state.vscdb` = conversation index, `workspaceStorage\`) → **Not recommended**
  - `Cache`, `Code Cache`, `GPUCache`, `CachedData`, `CachedExtensionVSIXs`, `logs`, `Crashpad` → **Safe** (close Antigravity first)
- `%USERPROFILE%\.antigravity\extensions` → **Not recommended**
- **Key fact to show users:** Antigravity conversations are stored locally and are **not** backed up to Google's
  servers; deleting them is permanent. The user's project code lives in their own project folders, not here.
- Process names to check: `Antigravity.exe` (verify during calibration).

### Claude Code (CLI) & Claude Desktop
- `%USERPROFILE%\.claude\`: `settings*.json`, `CLAUDE.md`, `agents\`, `commands\`, `skills\`, `plugins\`, `hooks\` → **Not recommended**;
  `projects\` (session transcripts for resume/history) → **Review**; `shell-snapshots\`, `todos\`, `statsig\`, `debug\` → Review
  (small; verify during calibration before marking Safe).
- `%USERPROFILE%\.claude.json` → **Not recommended** (account/project state).
- Claude Desktop: `%APPDATA%\Claude\` → cache subfolders **Safe** (via Electron rule), everything else **Review**.
- Process names: `claude.exe`, `Claude.exe`, `node.exe` running claude (best effort).

### Cursor / VS Code / Windsurf / others
- Cursor: `%USERPROFILE%\.cursor\` (extensions, mcp.json) and `%APPDATA%\Cursor\User\` → Not recommended; caches Safe.
- VS Code: `%USERPROFILE%\.vscode\extensions`, `%APPDATA%\Code\User\` → Not recommended; caches Safe.
  Note: extensions like Copilot Chat / Cline / Roo store chat history under `User\globalStorage` / `workspaceStorage`.
- Windsurf: `%USERPROFILE%\.codeium\`, `%APPDATA%\Windsurf\User\` → Not recommended; caches Safe.
- Gemini CLI: `%USERPROFILE%\.gemini\settings.json`, `GEMINI.md`, `oauth_creds.json` → Not recommended.
- Codex CLI: `%USERPROFILE%\.codex\config.toml`, `auth.json` → Not recommended; `sessions\` → Review.
- Local models: Ollama `%USERPROFILE%\.ollama\models` (Review; recommend `ollama rm <model>`),
  LM Studio `%USERPROFILE%\.lmstudio\models` (Review), Hugging Face `%USERPROFILE%\.cache\huggingface\hub` (Rebuildable).

### AI Tools page logic
For each tool: detect if any of its roots exist → show card. Sum sizes into buckets
`cache` (Safe) / `sessions` (Review) / `history+config` (Not recommended) / `models` (Review).
Check running process → block cache cleaning while running.

## 2. Project detection
A folder is a **project root** if it contains any marker:
| Stack | Markers |
|---|---|
| Node/JS | `package.json` |
| Python | `pyproject.toml`, `requirements*.txt`, `setup.py`, `Pipfile` |
| Rust | `Cargo.toml` |
| .NET | `*.csproj`, `*.fsproj`, `*.sln` |
| Java/Kotlin | `pom.xml`, `build.gradle*`, `settings.gradle*` |
| Flutter/Dart | `pubspec.yaml` |
| Go | `go.mod` |
| Unity | `ProjectSettings\ProjectVersion.txt` + `Assets\` |
| Any | `.git\` |
Rules:
- Ignore markers inside `node_modules`, `.venv`, `target`, `vendor`, caches (those aren't user projects).
- Nested projects (monorepos): the outermost folder with `.git` is the project; inner packages are listed as sub-packages.
- **Last activity** = newest modified time of files in the project **excluding** artifact folders and `.git`.
- **Rebuildable size** = sum of matched artifact folders (rules `proj.*`).

## 3. Git status (backup check) — use the `git` CLI if installed, else `Unknown`
Run inside project root with a 3 s timeout each, no network:
- `git rev-parse --is-inside-work-tree` → else `NotGit`
- `git status --porcelain` non-empty → `Uncommitted`
- `git remote` empty → `NoRemote`
- `git rev-list --count @{u}..HEAD` > 0 (or no upstream) → `Unpushed`
- else `Synced`
Never run `git fetch` (no network, no changes). Show the result as a pill + plain explanation:
- Synced: "Your code is backed up on GitHub (or another remote)."
- Uncommitted: "You have changes that aren't saved in git yet."
- Unpushed: "You have commits that are only on this PC."
- NoRemote / NotGit: "This project isn't backed up online."

## 4. "Will deleting this break my cloud project?" — answers the app should give
- Deleting **caches, build folders, node_modules** never affects code on GitHub/cloud; you only need to reinstall/rebuild locally.
- Deleting **source files** in a git project only affects the cloud if you commit & push the deletion — SpaceWise never pre-selects source; deleting a project folder is Not recommended and needs the override confirmation.
- Files inside **OneDrive/Dropbox/Google Drive** folders: deleting locally **does** delete in the cloud (sync).
- **AI chat history** (Antigravity, some VS Code extensions) is local-only — deleting it is permanent.
