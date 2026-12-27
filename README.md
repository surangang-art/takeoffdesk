# TakeoffDesk

Open-source quantity takeoff for construction drawings. Open a PDF or TIF, set the scale,
and measure areas, lengths and counts with snapping to the drawing's own line endpoints.
Then export everything to Excel.

Runs as a desktop app on **Windows** and **macOS**.

The layout is the familiar estimating-desk arrangement: a ribbon of tools across the top, pages and takeoff items in a tree on the left, the drawing in the middle, templates, parts and inputs on the right, and Snap / Ortho in the status bar.

![TakeoffDesk measuring a floor plan](docs/screenshot.png)

![Estimating tab](docs/screenshot-estimating.png)

## Features

- **Start screen and styles:** your jobs as cards with a picture of each drawing; Clean light, Graphite dark or Warm paper; a slim toolbar with the drawing tools on the sheet, or the PlanSwift-style toolbar.
- **PlanSwift files:** open and save `.SwiftJob` jobs without losing PlanSwift data (see below).
- **Drawings:** PDF (multi-page, vector), DXF (true scale), TIF/TIFF (multi-page, LZW and CCITT G4, reads the scan DPI), PNG, JPG, BMP.
- **Scale:** metric presets (1:1 to 1:2500), imperial presets (decimal feet or feet-and-inches) (1/16" = 1'-0" to 1" = 100'), or **calibrate** from any known dimension (`6000` mm, `12'6"`). Apply to one page or the whole file.
- **Takeoff tools:** Area, Rectangle, Linear, Segment, Count, Cut-out (deducts from an area), Single Click (fills a closed room; can close door openings up to a width you set), Measure, and **Arc** for curved walls and edges.
- **Typical pages and items:** multiply everything on a page (a typical floor used 5 times) or give one item a multiplier.
- **Recording options (like PlanSwift):** Snap, Ortho (90° or 45°), Freehand tracing, Verify Points (type the exact length and angle after each click), Point-to-Point or Box mode remembered for each tool, and a Magnifier loupe.
- **Snapping:** endpoints, midpoints and crossing lines on vector PDFs, read from the drawing's line work; on scanned PDFs, TIFs and pictures TakeoffDesk finds line ends, corners and crossings in the picture itself. The cursor stays on a point instead of jumping between neighbours. Short hatch lines and text outlines are filtered out, and you set the threshold. Optional snap anywhere along a line. Hold Shift to draw straight horizontal or vertical lines.
- **Items:** group, colour, depth / height / thickness, waste %, unit rate. Rates can apply to area, perimeter, length, wall area or volume.
- **Formulas like PlanSwift:** `[Names With Spaces]`, `[Takeoff]`, `[..\Parent]` references, `IF … THEN … ELSE` (Pascal style) and `IF(a, b, c)`, `AND OR NOT`, comparisons, text in quotes, and parts that use earlier parts by name. Built-in formula library (ƒx) with the common metric QS formulas.
- **Custom properties:** number/formula, text, check box, dropdown list (from the Lists tab), memo, colour and slider, in groups, with help text — plus a **Form Designer** and an **input form** that pops up when a template starts.
- **Sub-parts:** parts inside parts, where `[..\Qty]` is the parent part's quantity (e.g. rebar kg from concrete m³).
- **Assemblies (parts):** give any item parts such as concrete, mesh, blocks or plaster. Each part's quantity comes from a formula (`Area*Depth*1.05`, `roundup(WallArea*12.5)`), and each part can carry a material rate and a labour rate. Add your own variables to use in formulas.
- **Template tabs:** Sample Templates (incl. Slab C40, strip and pad footings, gypsum partition, floor tiling), **Sample Parts** you drag onto any item, and your own company tabs.
- **Templates:** concrete slab, blockwork wall, plaster and paint, floor tiling, roof sheeting and doors are built in. Save any item as your own template.
- **Slope:** set a roof pitch on area items to get the sloped area.
- **Markups:** text notes, arrows with callout text, highlights, freehand highlighter, revision clouds and dimension lines that show the real length.
- **Editing:** select a shape and drag its corners or the whole shape. Copy, paste, duplicate and delete shapes; undo or redo.
- **Pages and navigation:** discipline folders for pages (drag to reorder or move), bookmarks of saved views, Page Info (size, DPI, horizontal and vertical scale), quick search over commands, items, pages, bookmarks, templates and the drawing's own text.
- **Scale:** separate horizontal and vertical scale for stretched or photocopied drawings, and a Scale Check button.
- **Takeoff editing:** subtract one shape from an area, turn shapes into cut-outs, convert items (Area ↔ Linear, Linear ↔ Segment), move shapes to another item, count symbols (circle, square, triangle, star, arrow…) that you can rotate, Alt+drag to move, Ctrl/⌘+arrow to array-copy.
- **Print** a page fitted to the paper or at exact scale.
- **Pages:** rotate pages 90°, level a crooked scan by any angle, flip a page, open a page in a second window; summary for all pages or just the current page.
- **Themes:** Auto, Light, Dark, Blue and Gray.
- **Estimating grid:** Ctrl/⌘-click or Shift-click to select several items and change folder, rate, markup, waste or colour at once; calculated columns; filter, sort, hide parts and saved views; drag items onto folders.
- **Reports:** Page Setup (paper, orientation, margins, header, footer, company logo), real **PDF export**, and **Export to Excel Template** — fills your own BOQ workbook between `<begin data>` and `<end data>` and keeps your `=SUM` totals.
- **Estimating:** an estimate grid by folder with cost each, markup %, price each and price total, edited in place.
- **Reports:** all items by type and folder, by folder, parts list, takeoff by page and quote summary; your own layouts from the **Report designer** (columns, grouping, sorting, filters, totals); print or export to Excel, CSV or HTML. **Estimating › Columns** picks the columns of the Takeoff Summary and the Excel/CSV export.
- **QS reports:** measurement sheet (page, location, number × length × width × height, deductions), room finishes schedule, variation report from two revisions with the marked-up drawing, and progress claims with retention and VAT — all in PDF and in Excel with live formulas.
- **Scanned drawings:** reads their text on your computer, without internet, for Search, Auto Name and Auto Scale.
- **Claude:** a Claude panel docked beside the drawing checks quantities, suggests parts, reads drawings and writes a BOQ (needs your own API key, Amazon Bedrock, Google Vertex AI or a company gateway).
- **Use your Claude subscription:** no API key? Click **Use my Claude subscription** in the Claude panel, then **Install in Claude Desktop**. Claude Desktop (or Claude Code) then works on the job open in TakeoffDesk with your Claude plan: it reads items and quantities, looks at pages, creates items, adds parts, changes values and adds notes. Changes show at once and Undo reverses them. The connection works only on your computer and uses a secret key that TakeoffDesk makes.
- **Auto tools (run on your computer, nothing uploaded):** Auto Name (reads title blocks → *A-101 - First Floor Plan*, filed into discipline folders), Auto Scale (reads 1:100 or 1/4" = 1'-0" notes; never overwrites your own scales), Auto Bookmark (sheet hyperlinks from callouts like *SEE A-501*, bookmarks for detail titles) and **Auto Count** (box one symbol, review the green matches, accept — finds rotated symbols too).
- **Revisions:** Comparative overlay — red = added, blue = deleted, grey = unchanged — and **Align overlay** with two matching points (move, scale and rotate).
- **Copy Pro:** Click & Copy, Copy Offset, Mirror Copy (opposite hand), Rotate Copy and 2D Array.
- **More markups:** box, rubber stamps (APPROVED, NOT IN SCOPE, VOID… or your own), sticky tabs, pictures and hyperlinks.
- **Auto Takeoff (rooms):** reads the room names on a PDF plan and makes one area item per room (folder *Rooms*), with the perimeter for skirting.
- **Grid tool** (suspended ceilings): full and cut tiles, main tees, cross tees, wall angle and hangers, drawn over the area. **Joist tool:** number, total and longest length of joists at a set spacing and direction, plus rim joists.
- **Excel add-in (two-way live link)** inside Excel for Mac and Excel for Windows: link cells to items, live refresh while you measure, insert linked BOQ rows, jump from a cell to the drawing, start a takeoff from an Excel row. Local only, through a certificate you approve once.
- **Auto Takeoff (walls, doors, windows):** walls from parallel lines (one item per thickness), doors from swing arcs (by leaf width, double doors paired) and door/window tags. **Concrete from schedules:** footing/column/beam schedules → one item per mark with its volume, counted from the tags on the plans.
- **Sub-items** (New ▾ / Paste ▾ › Paste as sub-item) where `[..\Area]` reads the parent item; **Image** and **File path** properties; **pictures** for items and templates.
- **Team work:** a **shared network folder** for jobs (shows who has a job open) and templates (a Shared tab), and **export / import of template tabs** (.tdtpl).
- **Blank pages** (plain, grid or dots, at a scale), a **Script Editor** for automating the open job, and a **band report designer** (title, page header, group header/footer, summary, page footer with page numbers) with paged PDF.
- **iOS-style ribbon icons** (or Classic, in Settings › Interface).
- **Excel link:** type `[[Item name]]` or `[[Item name|Field]]` in the cells of your own BOQ workbook; TakeoffDesk fills them (and can refill the same file every time you save the job), keeping your formulas and totals.
- **DXF drawings** open at true scale (lines, polylines with arcs, circles, arcs, blocks, text); BMP pictures too.
- **Pre-bid QA checklist:** the 10-point sign-off with automatic checks (unscaled pages, unpriced or zero items, formula errors, automatic results to review) and a printable sign-off sheet.
- **Plugins:** small scripts that add buttons, right-click menu items, report columns and drawings on the page, and react to changes, page switches, saves and exports.
- **Tools:** rotate / flip takeoff, roof pitch calculator, triangulate, batch rename and batch rotate pages, close page, copy page to clipboard.
- **Appearance:** follows your Mac or Windows light/dark setting and accent colour, with see-through sidebars on the Mac; Green, Green dark, Blue and Gray themes are also available.
- **Settings:** company, job name, currency, defaults, snapping, mouse wheel and hotkeys.
- **Output:**
  - Excel (.xlsx) with a Summary sheet and a per-shape Shapes sheet for checking
  - CSV
  - Marked-up page as PNG
  - Copy the table
- **Projects:** one `.takeoff.json` file holds the drawings and the takeoff together.

## Jobs and the .tdjob file

Work is organised in **jobs**, the same way estimating desks work:

- **Home › New** starts the New Job wizard: job / quote number, description, notes, measurement type, then the drawings.
- **Home › Open** lists your saved jobs (thumbnail, pages, items, price total, last change) with search, delete, properties and copy.
- Jobs save automatically as you work, and the last job reopens when you start TakeoffDesk.
- **Where jobs live:** in the desktop app each job is a folder in `Documents/TakeoffDesk/Jobs/<job id>/` holding `job.json` and a `drawings/` folder with your original PDFs, TIFs and images.
- **Tools › Zip Job** saves a job as one `.tdjob` file; **Unzip Job** (or dropping a `.tdjob` on the window) adds it back. Use it for backups and to move jobs between computers.
- The desktop installers register `.tdjob` files with their own icon, so you can **double-click a job file** to open it in TakeoffDesk.

![App icon and .tdjob file icon](docs/icons.png)

`.tdjob` format: a standard zip file containing

```
job.json                 job number, description, notes, units, pages, scales, takeoff items, parts, markups, folders
drawings/<id>.pdf|.tif…  the original drawing files, unchanged
```

## PlanSwift .SwiftJob files

TakeoffDesk opens and saves PlanSwift `.SwiftJob` job files, so you can pass a job back and forth.

- **Open:** Home › Open › *Open SwiftJob*, Tools › PlanSwift › *Open SwiftJob*, or drop a `.SwiftJob` file on the window. It becomes a new TakeoffDesk job with its pages, scales, folders, takeoff items (Area, Linear, Segment, Count), sections, cut-outs, arcs, colours, Qty and Price Each formulas, custom number properties, material parts and notes.
- **Save:** Home › *SwiftJob* or Tools › PlanSwift › *Save as SwiftJob* writes one `.SwiftJob` file.
- **Nothing is lost on the way through.** TakeoffDesk keeps the original PlanSwift data and only rewrites what you changed. Opening a PlanSwift job and saving it again without edits gives a byte-for-byte identical file. The page legend position is shared both ways. Other PlanSwift features TakeoffDesk does not show (overlays, dimensions, phases, divisions, hatch and texture fills and so on) are kept untouched.
- TakeoffDesk-only settings ride along in hidden properties named *TakeoffDesk Data* and *TakeoffDesk Job*; PlanSwift ignores them.

Limits worth knowing:

- Please check the first few files by opening them in PlanSwift. The format was worked out from sample PlanSwift 12 jobs (metric); imperial scales are assumed to be per foot.
- PlanSwift keeps separate X and Y scales per page; TakeoffDesk uses one. Areas match exactly; lengths can differ slightly if the X and Y scales differ.
- TakeoffDesk arrows, highlight boxes, clouds and images have no PlanSwift equivalent, so PlanSwift does not show them (they come back when the file is reopened in TakeoffDesk). Text notes become PlanSwift notes.
- Count items: PlanSwift's `[Section Count]` counts each point separately in TakeoffDesk.

`.SwiftJob` layout: a zip file containing

```
XMLData.XML                       the job tree: pages, folders, items, sections, properties
Pages/<page name>/{GUID}.pdf      one single-page PDF per page
```

## Download

Go to [**Releases**](../../releases) and download:

| Computer | File |
|---|---|
| Windows 10 / 11 | `TakeoffDesk_x.y.z_x64-setup.exe` (or `.msi`) |
| Mac (Apple silicon or Intel) | `TakeoffDesk_x.y.z_universal.dmg` |

The installers are **not code-signed** yet, so the first launch needs one extra step:

- **Windows:** on "Windows protected your PC", click **More info → Run anyway**.
- **Mac:** open the app once, then go to **System Settings → Privacy & Security** and click **Open Anyway**.

## Keyboard

TakeoffDesk uses **PlanSwift keys** by default. Every key can be changed in **Settings › Keyboard Hotkeys**, which can also switch back to the TakeoffDesk classic keys (version 2.6 and earlier).

| Key | Action | Key | Action |
|---|---|---|---|
| 1 / 2 / 3 / 4 | New Area / Linear / Segment / Count | R | Digitizer Record on/off |
| N | New section / continue the selected item | O | Rotate count symbol 90° |
| A while drawing | Next click is an arc point | C while drawing | Close the area or line |
| F3 | Snap on/off | F8 | Ortho on/off (90°, or 45° from the Ortho right-click menu) |
| F6 | Verify Points (type exact length and angle) | M | Magnifier |
| F7 | Fit page | F10 | Zoom box |
| F12 | Drawing ↔ Estimating grid | Space (tap) | Quick search |
| E / D / S / F | Pan up / down / left / right | Space-drag, right-drag, middle-drag | Pan |
| = | Text note | B | Bookmark this view |
| PageUp / PageDown | Previous / next page | Backspace | Remove last point / delete shape |
| Alt + drag | Move the selected shape | Ctrl/⌘ + arrows | Array-copy the selected shape |
| Enter / double-click / right-click | Finish shape | Esc | Cancel / stop recording |
| V / H | Select / Pan tool | L, C, X, K, W, U, Q | Linear, Count, Cut-out, Calibrate, Arrow, Cloud, Measure |
| Ctrl/⌘+Z, Ctrl/⌘+Shift+Z | Undo / redo | Ctrl/⌘+C, V, D, S, O | Copy, paste, duplicate, save, open |

On a Mac keyboard, press **fn** with the F-keys (or turn on "Use F1, F2, etc. keys as standard function keys" in System Settings › Keyboard).

## Build it yourself

You need [Node.js 20+](https://nodejs.org) and [Rust](https://rustup.rs). On Windows you also need
the "Desktop development with C++" workload from Visual Studio Build Tools. On a Mac you need
Xcode Command Line Tools (`xcode-select --install`).

```bash
git clone https://github.com/<your-username>/takeoffdesk.git
cd takeoffdesk
npm install
npm run setup      # copies pdf.js / UTIF / pako into src/vendor and generates the app icons
npm run dev        # opens the desktop app
npm run build      # builds the installer for this computer into src-tauri/target/release/bundle
```

For quick UI checks without Rust: `npm install && npm run vendor && npm run serve`, then open http://localhost:5173 (development only; TakeoffDesk is distributed as the Windows and Mac apps).

## Releasing a new version

Releases are automatic. Every push to `main` that changes the app (`src/`, `src-tauri/`, `package.json`, the icon or the build scripts):

1. builds the Windows and Mac installers (about 10 minutes),
2. publishes them as a GitHub Release named `vX.Y.N`, where `X.Y` comes from `package.json` and `N` is the number of commits, so every update has a higher number,
3. removes the previous releases and their tags, so only the newest version is listed,
4. and everyone running the desktop app sees the update notice (at start-up and every few hours) with a download button.

**In-app updates.** The desktop app installs updates itself: the notice has an **Update and restart** button that downloads the new version, installs it and reopens TakeoffDesk. Updates are signed; the app only installs an update whose signature matches the public key in `src-tauri/tauri.conf.json`. The matching private key is stored as the repository secret `TAURI_SIGNING_PRIVATE_KEY` (Settings › Secrets and variables › Actions). Keep a private copy of it: without it, new releases cannot be installed from inside the app. If the secret is missing, the build still works but releases fall back to a download link. (The secret was added on 29 Nov 2026; releases from v1.10.14 on carry signed update files.)

What's new in the notice is the top section of `CHANGELOG.md` when that push changed it, otherwise the commit message. Change `X.Y` in `package.json` for bigger releases (for example 1.10 → 2.0). If a build fails, its unfinished release is removed and nothing is published. You can also start a build by hand: **Actions › Build installers › Run workflow**.

### Updates never touch your data

- Jobs live in `Documents/TakeoffDesk/Jobs`, and settings are kept by the app, outside the program folder. Installing a new version replaces only the program. The current job is saved before the download starts.
- Job files are read by newer versions; nothing is converted or deleted. For extra safety, use **Tools › Zip Job** for backups.

## Project layout

```
src/index.html            the whole app (UI, takeoff engine, snapping, Excel writer)
src/vendor/               pdf.js, UTIF, pako, copied by `npm run vendor` (not committed)
src/claude-plugin/         the TakeoffDesk extension for Claude Desktop / Claude Code (a small MCP server)
src-tauri/                desktop shell (Tauri 2): window, Save dialog, file writing, local connection for Claude
scripts/                  vendor copy + local web server
.github/workflows/        installer builds and releases (release.yml)
app-icon.png              source for all app icons (`npm run icons`)
```

## Roadmap

- PDF export of marked-up pages, and printing
- Auto-count of repeated symbols

## Licence

[MIT](LICENSE) © 2026 Suranga. Third-party libraries are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

TakeoffDesk is an independent project and is not affiliated with any commercial takeoff software vendor.
