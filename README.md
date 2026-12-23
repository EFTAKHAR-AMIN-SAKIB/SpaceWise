<div align="center">
  <img src="design/brand/spacewise-icon-1024.png" alt="SpaceWise logo" width="96" height="96" />
  <h1>SpaceWise</h1>
  <p><strong>Know before you delete.</strong></p>
  <p>A calm, 100% offline Windows 10 &amp; 11 storage analyzer and safe cleaner built with Tauri 2, Rust, and React.</p>
  <p>
    <a href="https://github.com/EFTAKHAR-AMIN-SAKIB/SpaceWise/releases/latest">Download for Windows (x64)</a> ·
    <a href="https://eftakhar-amin-sakib.github.io/SpaceWise/privacy-policy.html">Privacy Policy</a>
  </p>
</div>

<p align="center">
  <img src="design/microsoft-store/01-hero-dashboard-1920x1080.png" alt="SpaceWise Dashboard preview" width="900" />
</p>

## Why SpaceWise?

Most PC cleaners auto-check gigabytes of files, throw scary warnings at you, or quietly break your dev environment and browser sessions. SpaceWise takes the opposite approach: **it explains what is taking up space, tells you what happens if you remove it, and leaves every decision up to you.**

- **Nothing is pre-selected.** You choose every file or folder you want to clean.
- **Recycle Bin by default.** Deleted items go to the Windows Recycle Bin first, never silently wiped.
- **Built-in Hard Guard.** Windows and system-critical paths are locked at the Rust layer and can never be deleted.
- **A folder is never "safer" than its contents.** If something inside is important (keys, project code, app data), the whole folder is marked Not Recommended or Locked.
- **100% offline.** Zero telemetry, zero accounts, zero network calls, and no registry cleaning.

## Five Clear Safety Levels

Every scanned item is grouped by how safe it is to remove, alongside plain-language explanations (*What it is*, *What happens if you delete it*, and *How to undo*):

| Level | Meaning | Examples |
|---|---|---|
| **Safe** | Safe to clear anytime; apps recreate it automatically | Browser caches, Windows temp files, package caches |
| **Rebuildable** | Safe to remove, but needs a reinstall or rebuild later | `node_modules`, Rust `target/`, `.venv`, `.next` |
| **Review** | Personal files — you decide what to keep | Downloads, videos, installers, large & old files |
| **Not Recommended** | Can break apps or lose local-only data; requires explicit confirmation + optional ZIP backup | AI chat history, `.git`, `.env`, browser profiles |
| **Locked** | Required by Windows; cannot be deleted | `C:\Windows`, `Program Files`, system roots |

## Key Features

- **Smart Clean:** Organized by safety level with virtualized lists, impact explanations, and running-app checks (e.g., prompts you to close Chrome before clearing its cache).
- **Dev Projects:** Detects local Node, Rust, Python, and .NET projects, estimates rebuildable build/cache sizes, and checks live Git status (`Synced`, `Uncommitted`, `Not pushed`) so you never lose unsaved work.
- **AI Tools:** Breaks down disk usage for tools like Cursor, Claude Code, VS Code, Antigravity, and Hugging Face — separating safe-to-clean caches from local chat history and configs.
- **Apps & Uninstaller:** Lists desktop and Microsoft Store apps with size, last use, install and update dates, startup entries, services, permissions and digital signature. Runs each app's own official uninstaller, then helps you find what it left behind.
- **What grew?** Compares each scan with an earlier one and points at the folders that got bigger.
- **History & Restore:** Every clean-up is recorded; put an item back from the Recycle Bin with one click.
- **Treemap Explorer:** Interactive squarified treemap to drill down into the biggest folders on any drive.
- **Duplicate Finder:** Fast 3-stage `BLAKE3` content hashing with *Keep newest* and *Keep oldest* helpers.
- **Graphite & Mint / Paper & Mint Themes + Bilingual UI:** Switch cleanly between dark and light themes, and between **English** and **বাংলা (Bangla)** anytime.

## Building from Source

### Prerequisites
- Windows 10 (1809+) or Windows 11 (x64)
- [Node.js](https://nodejs.org/) 20+
- [Rust](https://rustup.rs/) (stable MSVC toolchain) + Visual Studio Build Tools (C++ workload)

### Run locally
```powershell
cd app
npm install
npm run tauri dev
```

### Build the Windows installer (`.exe`)
```powershell
cd app
npm run tauri build
```
The NSIS installer is written to `app/src-tauri/target/release/bundle/nsis/`.

### Run tests & checks
```powershell
cd app
npm run typecheck
npm run lint
npm run test
cargo test --manifest-path src-tauri/Cargo.toml
```

## Privacy

SpaceWise runs entirely on your computer and makes **zero** network requests. Settings, cleanup history, and folder sizes from earlier scans (for "What grew?") are stored only in `%LOCALAPPDATA%\SpaceWise\spacewise.db`. Read the full [Privacy Policy](docs/privacy-policy.html).

## License

Released under the [MIT License](LICENSE).
