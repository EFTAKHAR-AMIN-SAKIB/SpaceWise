# 01 — Product Spec: SpaceWise

## 1. Problem
People who build with AI coding tools (Antigravity, Claude Code, Cursor, VS Code + agents) end up with
tens of GB of `node_modules`, build folders, package caches, model files, app caches and agent data.
Generic cleaners either ignore these or delete blindly. The user is **afraid to delete anything**
because they don't know what will break their projects or AI tools.

## 2. Target user
- Windows 10/11 laptop user, often a non-expert "vibe coder".
- Has several projects (some on GitHub, some only local), uses 1–3 AI IDEs/agents.
- Wants a clear answer: **"What can I delete, what happens if I do, and how do I get it back?"**

## 3. Product principles
0. **Inform, don't decide** — SpaceWise explains and recommends; the user makes every delete decision.
   Nothing is pre-selected. Only Windows/system-critical paths are locked.
1. **Safe by default** — unknown items are "Review", never "Safe". System paths are hard-locked.
2. **Explain everything** — every item shows *Why*, *What happens if deleted*, *How to undo*.
3. **Reversible** — Recycle Bin by default; full history log.
4. **Project-aware** — understands dev projects and checks if work is backed up (git pushed?).
5. **AI-tool-aware** — knows which AI tool folders are cache (safe) vs. history/config (not recommended to delete).
6. **Fast and beautiful** — quick scan in seconds, full scan in ~1–2 minutes, smooth UI.
7. **Private** — 100% local. No network, no telemetry, no account.

## 4. The 5 safety levels (used everywhere in UI and code)
Nothing is ever pre-selected — the level is a **recommendation**; the user decides.

| Level | Color | Meaning | Can the user delete it? |
|---|---|---|---|
| **Safe** (`safe`) | Green `#22C55E` | Junk/cache. Apps recreate it automatically. No visible impact. | Yes. "Select all Safe" helper button |
| **Rebuildable** (`rebuildable`) | Blue `#3B82F6` | Dev artifacts & package caches. Safe, but the next run needs reinstall/rebuild/re-download (e.g. `npm install`). | Yes. Helper: "Select build files of projects inactive 90+ days" |
| **Review** (`review`) | Amber `#F59E0B` | Your personal files or things we can't judge (downloads, videos, large/old files, duplicates). | Yes. Individually or via filters |
| **Not recommended** (`not_recommended`) | Red `#EF4444` | Deleting can break an app or project, or lose data permanently: AI chat history, app settings, `.git`, `.env`/keys, browser profiles, Docker/WSL disks, AI models. | Yes, **but only after a strong warning**: red impact text + "I understand" checkbox + typing `DELETE`. Always to Recycle Bin. Offer "Make a backup copy first". |
| **Locked** (`locked`) | Grey + lock `#64748B` | Windows itself and system-critical paths (C:\Windows, Program Files, drive roots, pagefile…). Deleting can stop the PC from starting. | **No.** Shown with a lock and a plain explanation so the user understands where space goes. |

## 5. Features

### MVP (Phases 1–7, 10)
- **Dashboard:** all drives (used/free ring), "Run Smart Scan", headline "You can safely free X GB",
  stacked bar by safety level, category tiles, top space hogs.
- **Two scan modes:**
  - *Quick Scan* — only known locations from rules (temp, caches, AI tools, dev caches). Seconds.
  - *Full Scan* — whole drive(s). Powers categories, large/old files, projects, treemap.
- **Smart Clean:** items grouped by rule (e.g. "Browser caches", "node_modules in 14 projects"),
  tabbed by safety level, each with explanation drawer, **nothing pre-selected**, user selects (with helper
  buttons like "Select all Safe"), sticky "selection cart". Not recommended items open an override dialog.
- **Categories:** Screenshots, Downloads (sub-groups: installers, archives, disk images, other),
  Videos, Photos, Music/Audio, Documents, Archives, Installers, Large files (> 500 MB, adjustable),
  Old files (not modified 1+ year), Empty folders.
- **Big folders + Explorer:** treemap and sortable list, breadcrumb drill-down, "Open in File Explorer".
- **Dev Projects:** auto-detect project roots, show source size vs rebuildable size, last activity,
  git status (Synced / Uncommitted changes / Not pushed / No remote / Not a git repo),
  one-click "Clean build files" (never source).
- **AI Tools:** per-tool cards (Antigravity, Claude Code, Claude Desktop, Cursor, VS Code, Windsurf,
  Gemini CLI, Codex, Ollama, LM Studio, Hugging Face cache): cache vs. history vs. config vs. models,
  "app is running — close it first" warning.
- **Cleaning pipeline:** review dialog → preflight checks → Recycle Bin (default) → results screen
  (freed space, skipped items with reasons) → history log.
- **History:** every clean action with date, items, size, method; "Open Recycle Bin" to restore.

### v1.1 (Phases 8–9)
- **Duplicates finder** (size → partial hash → full blake3 hash), keep-newest/keep-oldest helpers.
- **Settings:** language (English/বাংলা), theme (dark/light/system), large-file threshold, old-file age,
  excluded folders, "permanently delete Safe junk" toggle, "run as administrator".
- Run official cleanup commands for caches (e.g. `npm cache clean --force`) when the tool is installed.

### Later (not now)
- MFT-based ultra-fast scanning (admin), scheduled scans, tray icon, "Free up space" for OneDrive
  placeholders, compression suggestions, Storage Sense integration, auto-update.

## 6. Explicit non-goals
- No registry cleaner (risky, no real benefit). No "PC booster" tricks. No driver cleanup.
- No deleting inside `C:\Windows`, Program Files, or other system-critical paths (Locked).
- No making decisions for the user (no auto-clean, no pre-selection).
- No cloud features or accounts.

## 7. Success criteria
- User can free ≥ 10 GB on a typical dev laptop in under 3 minutes without fear.
- Zero cases of deleting anything the user didn't explicitly choose; zero deletions of Locked (system) paths;
  Not recommended items deleted only after the override confirmation.
- Every listed item has a human-readable explanation.
- Quick scan < 10 s, full scan of a 500 GB SSD (~1M files) < 2 min, UI never freezes.
