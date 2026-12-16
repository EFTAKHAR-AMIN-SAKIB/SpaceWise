# SpaceWise — Project Memory (read this first, every session)

## What we are building
SpaceWise is a **Windows 10/11 desktop app** that scans local drives, finds what is using space,
and classifies every item by **how safe it is to delete**, so the user can free space
**without breaking their projects, apps, or AI coding tools** (Antigravity, Claude Code, Cursor, VS Code…).

Tagline: **"Know before you delete."**
Core promise: *"If SpaceWise says it's safe, it's safe. If we're not sure, we say so."*

**Product philosophy — inform, don't decide.** SpaceWise explains every item (what it is, what happens if
deleted, how to undo) and gives a recommendation. **The user makes every decision.** Nothing is pre-selected.
The only things the user cannot delete are Windows/system-critical paths (Locked).

## The 5 safety levels (shown as colored badges)
| Level | Code | User may delete? |
|---|---|---|
| 🟢 Safe | `safe` | Yes |
| 🔵 Rebuildable | `rebuildable` | Yes (needs reinstall/rebuild later) |
| 🟡 Review | `review` | Yes (personal files — user judges) |
| 🔴 Not recommended | `not_recommended` | Yes, but only after a strong warning + typed confirmation |
| 🔒 Locked | `locked` | **Never** — Windows/system integrity (hard guard only) |

## Who you are working with
The owner is **non-technical** and builds this by vibe coding.
- Talk to the owner in **simple Bangla (বাংলা)**. Keep code, comments, commit messages, and docs in English.
- You own the technical decisions inside these specs. When a decision is truly the owner's
  (product/UX choice), ask **one short question with 2–4 options**.
- At the end of every phase, tell the owner **exactly how to test it, click by click**.

## Docs map — read only what the current phase needs (saves tokens)
| File | Read when |
|---|---|
| `docs/01-product-spec.md` | Start of project, any feature question |
| `docs/02-architecture.md` | Any backend/frontend/IPC work |
| `docs/03-safety-rules.md` | Rules engine, classification, cleaning, guard |
| `rules/cleanup-rules.seed.json` | Rules engine phase (copy into app resources) |
| `docs/04-ui-design.md` + `design/ui-mockup.html` | Any UI work (open the HTML to see the look) |
| `docs/05-ai-tools-and-dev-knowledge.md` | Dev Projects / AI Tools features |
| `docs/06-testing-and-sandbox.md` | Testing, sandbox, QA |
| `docs/07-build-plan.md` | Choosing/doing the next phase |
| `PROGRESS.md` | Always — it's the source of truth for what's done |

## Tech stack (do not change without asking the owner)
- **Shell:** Tauri 2 (Rust backend + WebView2 frontend), Windows only (x64).
- **Frontend:** React 18 + TypeScript (strict) + Vite + Tailwind CSS + shadcn/ui + lucide-react,
  Zustand (state), TanStack Table + @tanstack/react-virtual (big lists), Recharts (donut/bars),
  d3-hierarchy (treemap layout), framer-motion (subtle motion), i18next (English + Bangla).
- **Backend (Rust):** jwalk + rayon (parallel scan), sysinfo (drives, running processes),
  trash (Recycle Bin), globset (rule matching), blake3 (duplicates), rusqlite with `bundled`
  (history/settings), windows crate (file attributes, size-on-disk, admin check, known folders),
  serde, thiserror, tracing, ts-rs (export Rust types to TypeScript).

## Repository layout
```
SpaceWise/
  CLAUDE.md  AGENTS.md  PROGRESS.md  README.md  MASTER-PROMPT.md  PROMPTS-STEP-BY-STEP.md
  docs/      specs (English)
  design/    ui-mockup.html (visual reference — match its look)
  rules/     cleanup-rules.seed.json (starting rules data)
  app/       ALL application code (Tauri project lives here)
```

## Commands (run from `app/`)
- Dev run: `npm run tauri dev`
- Typecheck/lint: `npm run typecheck` and `npm run lint`
- Rust tests: `cargo test --manifest-path src-tauri/Cargo.toml`
- Rust lint: `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`
- Installer: `npm run tauri build` (NSIS .exe)

## NON-NEGOTIABLE SAFETY RULES
These apply to the **app's behavior** and to **you while developing**.
1. **While developing, never delete, move, or modify anything outside the sandbox**
   (`%TEMP%\spacewise-sandbox`). Dev builds run with sandbox mode ON (see docs/06). Read-only scanning
   of real drives is fine. Never run `rm -rf`, `Remove-Item -Recurse`, `del /s` on real user paths yourself.
2. A **hard guard in Rust code** (`src-tauri/src/rules/guard.rs`) marks Windows/system-critical paths as
   **Locked** — never deletable, no override. Rules JSON can never override the guard. Guard unit tests must pass.
3. **Unknown = Review.** Nothing is ever classified Safe by default.
3b. **Nothing is pre-selected.** The user selects items themselves (helpers like "Select all Safe" are fine,
   because the user clicks them).
3c. **Not recommended** items can be deleted only after an override dialog: red impact text, a checkbox
   "I understand this can't be undone", and typing `DELETE`. The backend refuses Not recommended items unless
   the request carries the matching confirmed override. They always go to the Recycle Bin (never permanent),
   and the dialog offers "Make a backup copy first" (zip to a folder the user picks).
4. **Default delete = Recycle Bin.** If recycling fails, report the failure — **never silently fall back
   to permanent delete.** Permanent delete only for Safe-level junk, and only if the user turned that setting on
   (default OFF).
5. The frontend **never sends raw paths** to delete. It sends item IDs from the current scan; the backend
   re-resolves, re-checks the guard, re-classifies, and re-checks existence right before deleting.
6. No registry cleaning, no driver/system file changes, no telemetry, no network calls.
7. OneDrive/Dropbox/Google Drive synced files get a "deleting here deletes in the cloud too" warning.

## Working rules
- Work **one phase at a time** from `docs/07-build-plan.md`. Plan briefly → implement → test → commit.
- Before saying "done": typecheck, lint, `cargo test`, `cargo clippy` all pass; app starts with `npm run tauri dev`.
- After each phase: update `PROGRESS.md` (checkboxes + short notes + known issues), then
  `git commit -m "phase N: <summary>"`. This gives the owner save points to go back to.
- Keep files under ~400 lines; split into modules. Typed IPC only (ts-rs generated types in `src/types/generated`).
- Do not add dependencies outside the stack list without a one-line justification in PROGRESS.md.
- All user-visible strings go through i18n (`src/i18n/en.json`, `bn.json`).
- If context gets long, summarize state into PROGRESS.md before continuing.
