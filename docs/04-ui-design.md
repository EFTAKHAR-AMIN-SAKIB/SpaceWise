# 04 — UI Design Spec

Visual reference: **open `design/ui-mockup.html` in a browser** — match its look and layout.
Feel: calm, trustworthy, modern Windows 11 app. Clear colors for safety. Never scary, never cluttered.

## 1. Design tokens (Tailwind theme + CSS variables)
| Token | Dark (default) | Light |
|---|---|---|
| `--bg` | `#0B0F17` | `#F6F7FB` |
| `--surface` | `#121826` | `#FFFFFF` |
| `--surface-2` | `#1A2233` | `#F0F2F7` |
| `--border` | `#263042` | `#E3E7EF` |
| `--text` | `#E6EAF2` | `#101828` |
| `--muted` | `#8A94A7` | `#667085` |
| `--brand` | `#2DD4BF` (teal) | `#0D9488` |
| `--safe` | `#22C55E` | `#16A34A` |
| `--rebuildable` | `#3B82F6` | `#2563EB` |
| `--review` | `#F59E0B` | `#D97706` |
| `--notrec` (Not recommended) | `#EF4444` | `#DC2626` |
| `--locked` | `#64748B` | `#475569` |
- Font: `"Segoe UI Variable", "Segoe UI", Inter, system-ui`; Bangla: `"Noto Sans Bengali", "Hind Siliguri"` (bundle Noto Sans Bengali as a local font file — no network).
- Sizes: 12 / 13 / 14 (body) / 16 / 20 / 28 / 40 (hero number). Numbers use `font-variant-numeric: tabular-nums`.
- Radius 12px cards, 8px buttons/inputs, 999px pills. Spacing scale 4/8/12/16/24/32.
- Shadows: very soft; borders do most of the separation. Motion: 150–250 ms ease-out; no bouncing.
- Icons: lucide-react, 18px, stroke 1.75.

## 2. App layout
- Window min size 1100×700, default 1280×800. Native title bar (MVP).
- **Left sidebar (232px):** logo "SpaceWise"; nav: Dashboard, Smart Clean, Categories, Dev Projects, AI Tools,
  Explorer, Large & Old, Duplicates, History, Settings. Bottom: last scan time + "Scan again" button.
- **Top bar (56px):** page title, drive selector (chips for C:, D:…), language toggle (EN | বাং), theme toggle.
- **Sticky selection cart (bottom, appears when anything is selected):**
  `14 items selected · 8.2 GB  [●Safe 5.1] [●Rebuildable 3.1]   [Clear]  [Review & Clean →]`

## 3. Screens
### 3.1 Dashboard
- Drive cards row: ring chart (used %), label, `412 GB of 476 GB used`, free space; ring turns amber > 85%, red > 95%.
- **Hero card:** "You can safely free **38.6 GB**" + stacked safety bar (Safe / Rebuildable / Review / Not recommended) with legend
  and two buttons: `Review safe items (12.4 GB)` (primary → opens Smart Clean › Safe) and `See everything`.
  Nothing gets selected from the dashboard — the user always chooses on the Smart Clean screen.
- Category tiles grid (4 columns): icon, name, size, count — Screenshots, Downloads, Videos, Photos, Installers,
  Archives, Large files, Duplicates. Click → Categories page filtered.
- "Biggest space users" list: top 6 folders with bar + size.
- Before first scan: friendly empty state with big `Run Smart Scan` button and a 1-line promise:
  "We never delete anything without showing you first. Everything goes to the Recycle Bin."

### 3.2 Scanning (overlay or page)
Big animated ring/progress, live counters (files, folders, size found), current path (truncated middle),
elapsed time, `Cancel`. Quick scan shows a checklist of locations ticking off.

### 3.3 Smart Clean
- Tabs with totals: `Safe 12.4 GB` · `Rebuildable 21.7 GB` · `Review 96 GB` · `Not recommended 18.2 GB`.
- **Nothing is pre-selected.** Each tab has a helper button in its header, e.g. `Select all Safe (12.4 GB)`,
  `Select build files of inactive projects`. Helpers only select; the user still reviews and confirms.
- Each tab = list of **GroupCards** (one per rule): checkbox (tri-state), icon, title, item count, size,
  badges (`Close Chrome first`, `Admin`, `Synced to OneDrive`), chevron to expand → virtualized item rows
  (checkbox, name, path (middle-truncated), size on disk, modified "3 months ago", info button).
- **InfoDrawer** (right side, 400px) for a group or item: title, safety badge, three sections with icons:
  **Why it's safe / What's this** · **What happens if you delete it** · **How to undo**, plus path,
  size, "Open in File Explorer", and for commands: "Official cleanup command: `npm cache clean --force`".
- **Not recommended tab:** red header text "Deleting these can break an app or lose data for good. You can still
  delete them — we'll ask you to confirm." Ticking a row opens the **Override dialog** (§3.10). Selected rows
  show a red "Override" tag.
- **Locked items** (Windows/system) don't appear in Smart Clean. In Explorer/Categories they show a grey lock;
  the checkbox is disabled and the tooltip explains: "Windows needs this to run. SpaceWise never deletes it."
- Header helper text per tab (e.g., Rebuildable: "Safe to delete. Your projects will need `npm install` or a rebuild next time.").

### 3.4 Categories
Left: category list with sizes. Right: filter bar (size ≥, older than, type) + virtualized table with thumbnails
for images (lazy, small), sortable by size/date/name. Multi-select → cart. "New" tag for files < 7 days old.

### 3.5 Dev Projects
Table: Project (name + path), Stack icons (Node, Python, Rust, .NET…), Total size, **Rebuildable size**,
Last activity, **Git status pill** (✓ Synced · ⚠ Uncommitted · ⚠ Not pushed · ✕ No backup), action `Clean build files`.
Row expand: list of artifact folders with sizes. Banner explaining: "We only remove build/download folders. Your code and .git are never touched."
Filter chips: `Inactive 90+ days`, `Has unsaved work`.

### 3.6 AI Tools
Card per detected tool (logo-less: use a colored initial badge, no brand logos): name, running status dot,
total size, stacked mini-bar (Cache=green, Sessions=amber, History/Config=red, Models=amber),
rows: "Cache 2.1 GB — safe to clean", "Chat history 1.4 GB — not recommended (only on this PC, can't be recovered)".
If running: amber banner "Antigravity is open. Close it to clean its cache." + `Re-check`.

### 3.7 Explorer (Big folders)
Breadcrumb + **treemap** (d3-hierarchy squarify; color by safety of the dominant content, label if big enough)
+ side list sorted by size. Click to drill in, right-click menu: Open in Explorer, Add to cart (if allowed), Copy path.

### 3.8 Large & Old, Duplicates, History, Settings
- Large & Old: two tabs; thresholds editable inline.
- Duplicates: groups (same content), each shows copies with path/date; "Keep newest" helper selects others.
- History: runs list (date, items, size, method) → expand to item results with status.
- Settings: Language, Theme, Large file threshold, Old file age, Excluded folders (add/remove),
  "Delete Safe junk permanently (frees space immediately)" toggle (default OFF — everything goes to the Recycle Bin
  unless the user turns this on),
  "Run as administrator" button, "About & privacy: 100% offline".

### 3.9 Review & Clean dialog → Progress → Result
- Dialog: summary by safety level, warnings list (running apps, cloud-synced, unsaved project work, admin needed),
  method line ("Everything will be moved to the Recycle Bin" — or, if the setting is on, "Safe junk: deleted
  permanently · everything else: Recycle Bin"), Not recommended items listed first in red,
  checkbox "I've reviewed the personal files" (only when Review items are included), buttons `Cancel` / `Clean now`.
- Progress: bar + current item + counts. Result: big "Freed 12.4 GB" (or "Moved 8.2 GB to Recycle Bin"),
  skipped items with reason, buttons `Open Recycle Bin`, `Empty Recycle Bin` (with its own confirm), `Back to Dashboard`.

### 3.10 Override dialog (for Not recommended items)
- Title: "Delete <item name>? We don't recommend it."
- Red box: the rule's **impact** text (what will break / be lost) + **undo** text.
- Context lines if relevant: "Antigravity is open", "This project isn't backed up online", "Synced to OneDrive".
- Option (checked by default when size < 5 GB): "Make a backup copy first" → folder picker → zip.
- Checkbox: "I understand this may break things and can't be fully undone."
- Text box: "Type DELETE to confirm". Buttons: `Keep it` (default, focused) / `Allow deleting` (red, disabled until both done).
- Result: the item is selected with a red "Override" tag; it still goes through Review & Clean.

## 4. Microcopy rules
- Plain words: "space", "files", "safe", "rebuild". Avoid "artifact", "cache invalidation", "payload".
- Recommend, don't command: "We recommend…", "You can…", never "You must…".
- Always say what happens next. Never use fear language. Never say "optimize your PC".
- Sizes: "12.4 GB", "820 MB". Dates: "3 months ago" (tooltip with exact date).
- Bangla translations in `bn.json` — natural Bangla, keep technical names (node_modules, npm) in English.

## 5. Accessibility
Contrast ≥ 4.5:1, focus rings visible, full keyboard navigation (Space toggles checkbox, Enter opens drawer),
color is never the only signal (badges have text + icon), respects Windows "reduce motion".
