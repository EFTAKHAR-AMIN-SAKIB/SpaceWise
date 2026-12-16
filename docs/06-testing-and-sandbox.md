# 06 — Testing, Sandbox & QA

## 1. Sandbox mode (protects the owner's real files during development)
- Enabled when env var `SPACEWISE_SANDBOX=1` **or** the app is a debug build (`cfg!(debug_assertions)`).
  Release builds have it OFF. A visible orange banner "SANDBOX MODE" shows in the UI when ON.
- Sandbox root: `%TEMP%\spacewise-sandbox`. Inside it, `FakeProfile\` mimics a user profile.
- In sandbox mode the path resolver maps:
  `%USERPROFILE%` → `<root>\FakeProfile`, `%APPDATA%` → `<root>\FakeProfile\AppData\Roaming`,
  `%LOCALAPPDATA%` → `<root>\FakeProfile\AppData\Local`, `%TEMP%` → `<root>\FakeProfile\AppData\Local\Temp`,
  `%WINDIR%` → `<root>\FakeWindows`, known folders → `<root>\FakeProfile\<Name>`.
- **Execution guard:** in sandbox mode `execute_clean` refuses any path not under the sandbox root
  (in addition to the hard guard). Scanning real drives is allowed (read-only).

## 2. `app/scripts/make-sandbox.ps1` (create in Phase 3)
Idempotent PowerShell script that (re)creates fake data with small dummy files (use `fsutil file createnew`
for a few large sparse-like files, e.g. a 2 GB fake `.iso`, so size logic is testable without using real space):
- Temp junk: `FakeProfile\AppData\Local\Temp\*.tmp` (some older than 1 day — set LastWriteTime).
- Browser: `...\Local\Google\Chrome\User Data\Default\Cache\*`, plus `Login Data`, `Bookmarks` (must be Not recommended).
- Electron app: `...\Roaming\FakeApp\Cache`, `Code Cache`, `User\settings.json` (Not recommended).
- Antigravity: `FakeProfile\.gemini\antigravity\conversations\a.pb`, `brain\123\task.md` (Not recommended),
  `...\Roaming\Antigravity\Cache\x` (Safe), `.gemini\antigravity-backup\` (Review).
- Claude Code: `FakeProfile\.claude\settings.json` (Not recommended), `.claude\projects\p\s.jsonl` (Review).
- Dev caches: `...\Local\npm-cache\_cacache\…`, `FakeProfile\.cargo\registry\cache\…`.
- Projects under `FakeProfile\Projects\`:
  - `web-app` (package.json, src\index.ts, node_modules\…, .next\…, dist\ + .gitignore listing dist, .env) → git init, commit, **leave one uncommitted change**.
  - `old-api` (package.json, node_modules, last modified 200 days ago) → git init, commit, fake remote not pushed.
  - `rust-tool` (Cargo.toml, src\main.rs, target\…).
  - `py-ml` (pyproject.toml, .venv\pyvenv.cfg, __pycache__).
  - `dist-not-ignored` (package.json, dist\ NOT in .gitignore → must be Review, not Rebuildable).
- Personal: `Downloads\setup.exe`, `Downloads\big.iso`, `Downloads\photos.zip`, `Pictures\Screenshots\Screenshot 1.png`,
  `Videos\clip.mp4`, duplicates (`Documents\a.pdf` == `Downloads\a (1).pdf`).
- Virtual disk: `FakeProfile\AppData\Local\Docker\wsl\disk\docker_data.vhdx` (Not recommended).
- Fake Windows: `FakeWindows\Temp\x.tmp` (Safe, admin), `FakeWindows\System32\kernel32.dll` (Locked by guard).

## 3. Automated tests (must pass every phase from Phase 3 on)
- **Rust unit tests:** guard (every entry + allowlist + path tricks), env var expansion, glob matching,
  rule precedence (specific beats general, not_recommended ancestor vs overrides_ancestor), project detection,
  gitignore check, size-on-disk & hardlink dedupe (where testable), preflight blocking.
- **Rust integration test:** build sandbox fixture in a temp dir (Rust version of the script) → quick + full scan →
  assert expected safety for each fixture path (table-driven "golden" test).
- **Frontend:** `npm run typecheck`, `npm run lint`; Vitest for `format.ts` and selection store math.

## 4. Manual QA checklist (owner can do this; agent explains steps in Bangla)
- [ ] App opens, dashboard shows all drives with correct free space (compare with File Explorer).
- [ ] Quick scan finishes in seconds; full scan of C: finishes without freezing the UI; Cancel works.
- [ ] Smart Clean lists Safe/Rebuildable/Review/Not recommended; every group has Why/What happens/Undo text.
- [ ] After a scan **nothing is selected**; "Select all Safe" selects only Safe items.
- [ ] Ticking a Not recommended item (sandbox `.git`, `.env`, Antigravity conversations, `.vhdx`) opens the Override
      dialog; it can't be confirmed without the checkbox + typing DELETE; "Keep it" leaves it unselected.
- [ ] Backend test: `preflight_clean` blocks a Not recommended item that wasn't confirmed, even if the UI sends it.
- [ ] Locked items (sandbox FakeWindows\System32) can never be selected or deleted.
- [ ] In sandbox: clean Safe + Rebuildable items → files appear in Recycle Bin, history shows them, restoring works.
- [ ] With Chrome open, cleaning Chrome cache is blocked with "Close Chrome first".
- [ ] Dev Projects shows `web-app` as "Uncommitted", `old-api` as "Not pushed".
- [ ] Bangla language switch translates the whole UI.
- [ ] Real-disk **dry run** (Phase 10): full scan of C:, open Smart Clean, **do not clean**; owner reviews the lists for anything that looks wrong; agent fixes rules.
- [ ] Installer installs, app runs without dev tools, sandbox banner is OFF in release.

## 5. Performance targets
Quick scan < 10 s · Full scan 500 GB SSD / ~1M files < 2 min · RAM < 600 MB during scan ·
UI stays at 60 fps with 100k rows (virtualized) · app cold start < 2 s.
