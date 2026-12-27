# Changelog

## 5.0 — 2026-12-27
A fresh look.
- **Start screen:** TakeoffDesk opens with your jobs as cards, each with a picture of its drawing, when you last worked on it and how many pages are measured. Search, New job and Open drawings are there too. The house button brings you back to it.
- **Opening:** a small plan is drawn, **TakeoffDesk by Suranga** appears, and it fades softly into your jobs. A click or a key goes on at once. The window no longer opens empty.
- **Three styles:** Clean light, Graphite dark and Warm paper. One click changes everything together. Version 5 asks for your choice the first time it opens; later: Settings › Appearance.
- **Slim toolbar:** one low row on top, and the drawing tools in a small bar on the drawing (bottom, top or left side). **More** shows the other Home tools. Fit Page keeps the sheet clear of the bar.
- **PlanSwift-style toolbar:** still there. Choose it on the first opening, or in Settings › Appearance › Toolbar.
- To open the last job directly, as before: Settings › Appearance › Opening. The animation can be switched off there too.
- The dots in the template list stand in their own column again.

## 4.3 — 2026-12-27
Claims and scans.
- **Progress claim** (Reports › QS Reports): type what is done to date for each item, as a percentage or a quantity, or for a whole folder. The report shows previous, this period, total to date and balance, then retention, amounts claimed before, VAT and the amount due. Each new claim starts from the last one. Variations are included. Excel with formulas, and PDF.
- **Read Scanned Text** (Auto tab): reads the text of scanned drawings on your own computer, without internet. Text that is turned or slanted is read too. After that Search, Auto Name and Auto Scale work on a scan. A large sheet takes about one minute, never more than five.
- **Room Finishes** reads the doors from the drawing when they are not taken off yet, and says clearly when windows or doors are missing.
- **Auto Rooms and Walls & Openings on a scan** now say clearly that they need a drawing with real lines, instead of giving a bad result.

## 4.2 — 2026-12-27
Variations.
- **Compare Revisions** is new inside. The two sheets are lined up by the texts of the plan (or by long lines), also when the new sheet has another scale or place on the paper. Walls, doors and windows are measured on both, and the ends of each change are found exactly. Green = added, red = omitted; correct them on the drawing before you accept.
- **Compare your own takeoff:** if you measured the same items on both sheets, the differences come from your own quantities.
- **Variation report** (Reports › QS Reports): old, omitted, added and new quantity, change, rate and amount for every item. Rates come from your priced takeoff or are typed in the report. Excel with formulas and dimensions; PDF with the marked-up drawing. Several variations in one job, with a total. Change items are not counted in the job total.
- **Revision clouds** with the variation number are drawn around each change.
- **More accurate walls:** a short wall at the outer corner of a building is no longer missed on drawings without a legend, and door openings are measured from wall end to wall end.

## 4.1 — 2026-12-27
Reports a QS can hand over.
- **Measurement sheet** (Reports › QS Reports): every quantity with page, location, number × length × width × height, deductions in red and the total. Straight-sided floors are cut into rectangles you can check by hand. The location is the room (or the rooms on both sides of a wall) and can be typed over. The lines always add up to the takeoff. In Excel with live formulas, and in PDF.
- **Room finishes:** floor, skirting, walls and ceiling of each room, with doors and windows taken out. Type the finish of each room, copy it down, then make the schedule (Excel, PDF) or one takeoff item for each finish. Openings under 0.5 m² are not taken out unless you change the limit.
- **Print sign-off sheet** in the QA Checklist works again.

## 4.0 — 2026-12-27
Correct quantities.
- **Windows in Walls & Openings:** glazing drawn on its own layer is found and counted by width. Type the window height once: a window drawn over a running wall is taken out of the wall area; where the wall stops at the window, the wall above and below it is added.
- **Block type that changes with height:** notes such as "Solid block @ after 1200mm" are read with their arrow. Choose what the note means and the wall is made as two items, one below and one above that level. By hand: right-click a wall › More › Split by Height.
- **Correct an auto result before you create it:** click a shape in the preview, then drag a corner or a side (it snaps to the drawing), **Join** it with its neighbour, **Split** it in two, delete it or give it another name. Undo works inside the preview.
- **Shorter Home tab:** it now fits a laptop screen. The markup tools have their own **Markup** tab; Offset and Email Job are on Tools, Zoom In and Out on View, Excel Link and Template on Estimating. To have everything on Home as before: Settings › Interface › Show every tool on the Home tab.
- PDFs that write the line width or colour between a line and its paint command are now read by the auto tools.

## 3.9 — 2026-12-26
Measuring on the drawing works like PlanSwift.
- **Dimension:** the length shows while you move the mouse, with large blue text and solid red arrows turned along the line. They belong to the drawing, so they grow and shrink with zoom and print with the page. Colours, size and decimals: Settings › Annotations, or right-click a dimension. **Home › Dimension** now draws this dimension; on a page without a scale it still sets the scale.
- **Box beside the cursor:** "Click next point", the live length and the live area or total.
- **Live quantities:** the list, the legend and the item panel change while you draw or drag a corner. A red dot marks the item being drawn; the line you are placing is thick blue.
- **Rest the mouse on a shape** to see its name, quantity, perimeter, points and the item total.
- **Right-click a shape:** Properties, Hide, Move (from point to point, with snap), Lock, Show Label, Add More Points, New Section, Subtract by points or by box, Add Point, Add Arc Point, Delete Point, Copy, Paste, Delete, Order, Send Data, Go To Item in Estimating or Takeoff Summary, Continue With.
- **Look:** strong solid colours that let the lines and text of the drawing show through, and a red dotted outline with white corner boxes on the selected shape. The light colours of before: Settings › Takeoff Tools › Look on the drawing › Classic.
- **The drawing moves by itself** when the mouse reaches its edge while you measure.
- **Legend:** symbol, name, blue quantity and colour box. Click it, then drag a corner to resize it.
- **Properties › Form:** a small window with name, colour and fill type. **Form Layout** chooses what it shows.
- **Fixed:** submenus such as Continue With closed before you could click in them.

## 3.8 — 2026-12-24
Exact outlines, and the real scale of the sheet.
- **Edges on the drawn lines:** areas found by the auto tools are no longer traced from the hatch. Every edge sits on a line of the drawing and there is a corner only where two lines meet — a rectangle has 4 points, an L-shape 6, a round column is a circle. Used by Columns & Concrete, Area by Hatch and Auto Rooms.
- **Real scale from the dimensions:** the scale is now measured between the tick marks of the written dimensions. PDFs are often printed a little smaller ("fit to page"); a sheet marked 1:50 can really be 1:51.5, which made lengths about 3 % and areas about 6 % short. The scan says so and offers the exact scale. **Check sheets you have already taken off:** they are scanned again once.
- **Measure to:** Auto Rooms can measure to the block face, the finish face or the wall centre line. By default it follows what the drawing's own dimensions are measured to.
- **Checked against the drawing:** Auto Rooms says how many written widths agree with its outlines.
- **Door and window openings** are closed flush with the wall, so a room edge runs straight past them.
- **Open kitchens** are measured on their own, cut from the free wall end to the opposite wall. **Balconies** close at their railing and belong to their apartment.
- **Columns & Concrete picks the real concrete:** the concrete hatch comes first, never the dashed columns of the floor below. Layers with outlines only are read as closed shapes. A shape that does not fit the drawn lines is listed apart and not ticked.
- Columns that were missed because their hatch outline was ragged are now found.

## 3.7 — 2026-12-24
A new **Appearance** page (Settings › Appearance, or View › Appearance). Nothing changes until you choose it.
- **Colour:** follow the Mac or Windows accent colour, take the colour from the wallpaper, or pick any colour.
- **Wallpaper:** your desktop picture, one of four built-in ones, or your own picture. It shows around the drawing and softly behind the ribbon and panels. If you change the desktop picture, TakeoffDesk follows. Pictures stay on this computer.
- **Panel glass:** solid, medium or clear. Panels become more solid by themselves where a picture would make text hard to read.
- **Ribbon icons:** colourful, one colour (your chosen colour) or classic.
- The drawing sheet stays white and takeoff colours never change. **Back to the original look** undoes everything.
- Fixed: some ribbon icons that appear in two tabs were washed out.

## 3.6 — 2026-12-24
Auto tools that work on drawings with no wall legend, no hatch and no page scale — tested on a full apartment floor.
- **Walls without a legend:** a wall is found from its two drawn faces, whatever CAD layer they are on. Finish lines, furniture, counters, ducts and concrete are left out. Walls are listed by measured thickness (100, 150, 200 mm…); you name each thickness once and the name stays for the whole job.
- **Scale:** a note such as *1 : 50* under the drawing title is now enough, and it is checked against the dimensions on the plan, including dimensions lettered as lines. A page with no scale gets it when you confirm the scan.
- **Turned sheets:** text on rotated pages is now read where it stands. Before, room names and door marks on such sheets were looked for in the wrong place. Drawing search benefits too.
- **Doors:** each mark is matched to its drawn door. Without a door schedule, the leaf and opening are measured, and a mark drawn with two leaf sizes is flagged. Glazed door and window marks are counted.
- **Rooms and apartments:** rooms close at their real door openings, names on a leader line go to the room they point at, and apartments are recognised with their number and type (*Unit 31, 1BHK-TYP-B*).
- **Hatching is not a boundary** where the walls themselves are understood.
- **Area by Hatch** lists the hatches found on the plan when the sheet has no legend.
- **Understanding panel:** says what was understood and what was not, and shows the walls, doors and rooms it found on the drawing.
- **Check this sheet with Claude** (optional, with your own API key): Claude looks at the sheet and suggests corrections to room names, wall names and layers. You choose which to use; it never changes a measured quantity.
- **Missing lines fixed:** a long CAD path that arrived in two parts lost its first part, so a few lines per sheet were missing from every auto tool. All lines are now read.
- Layers from bound CAD references are merged under one name (*FLOOR_12$0$A-WALL* is *A-WALL*). Every sheet is scanned again once.

## 3.5 — 2026-12-22
Exact walls, a much deeper drawing scan, and auto tools that work from the drawing's own schedules.
- **Walls from their drawn faces:** a wall is now measured between its two drawn faces, not from a thinned hatch. Ends, corners, tees and skewed ends stop exactly where the drawing stops, and the short solid blocks at door jambs are taken off too. On a test plan with known lengths the error is within 0.05 %.
- **Widths that are not in the legend** (for example a 150 mm A.A.C wall) become their own item, marked *not in legend*, instead of being forced into the nearest size.
- **Deeper Understand Drawing:** the scan also reads AutoCAD's hidden SHX text and line-drawn lettering, the door and lintel schedules, wall-height notes, every door mark and its opening, and the rooms, and measures the walls against the legend. It shows its progress, and all findings are in the panel. Sheets scanned with an earlier version are scanned again once.
- **Wall height from the drawing** (*WALL HT. 4320mm*); where notes differ, each wall takes its nearest note.
- **Doors by mark:** counted from their marks, with sizes and structural openings from the door schedule and the fire rating from the legend, lift and glass doors included. Marks missing from the schedule are flagged.
- **Lintels from the lintel schedule:** size and bars by opening width and wall thickness.
- **Auto Rooms rebuilt:** rooms are bounded by walls, concrete, louvres and glazing, closed at door openings, with columns taken out. Unnamed spaces are listed unticked. **Auto Skirting** follows the walls and leaves the door openings out.
- **Safe to run again:** Create replaces the last result of the same tool on the same sheet instead of adding to it. Items you made yourself are not touched.
- **All Sheets counts each wall and door once:** overlapping part plans are matched to each other, and an overall plan is left out when its part plans are in the job.
- **Area by Hatch** finds hatches that sit on another layer than the legend sample, and says which ones it could not find. **Schedule Concrete** ignores door and lintel schedules. Wider dialogs, so tables are no longer cut off.

## 3.4 — 2026-12-21
A separate **Auto** tab for every auto takeoff tool, and seven new ones.
- **Auto tab** (next to Home), in groups: *Drawing* (Understand Drawing, Auto Scale, Scale Check, Compare Revisions), *Walls & Openings* (Walls & Openings, All Sheets, Door Count), *Count & Areas* (Auto Count, Auto Rooms, Area by Hatch, Auto Skirting), *Concrete* (Columns & Concrete, Schedule Concrete) and *Pages* (Auto Name, Auto Bookmark). Home is shorter and keeps one **Auto Tools** button.
- **Wall area over doors:** walls stop at door openings on plan, so Walls & Openings now adds the wall above each door (wall height − door height, 2.1 m by default) to the wall's area. The wall item lists its openings in the properties panel.
- **Blocks & mortar:** each wall item gets parts for blocks (400×200 = 12.5/m², AAC 600×200 = 8.33/m², plus waste), mortar (by wall thickness), and plaster and paint on one or both faces — all from the wall area.
- **Lintels:** one lintel over every door on a block wall, opening + 150 mm bearing each side, in a *Lintels* folder per wall type.
- **All Sheets:** Walls & Openings (and Door Count, Area by Hatch) on every sheet of the job at once. Each sheet is scanned first; sheets whose page scale differs from the drawing are shown and can be fixed in one go. One preview with totals and a per-sheet breakdown.
- **Door Count:** every door swing by legend type (1 hr / 2 hr fire rated…) and leaf width, plus door tags, on one sheet or all.
- **Area by Hatch:** the area of each legend hatch or finish (paving, concrete, kerb, tiling…) in the main drawing, traced from the hatch itself, with holes left out. Within about 2 % on test shapes.
- **Auto Skirting:** room outlines from Auto Rooms, stopped at every door opening, one item per room (or one for all).
- **Columns & Concrete:** columns counted by size (e.g. *Column 800 × 1500*), measured from their drawn outline; concrete walls and cores as plan area, with volume from the height.
- **Compare Revisions:** pick the old and the new revision of a sheet: walls added and removed are shown on the new sheet per wall type with the change in length, plus added and removed doors — for variations. Sheets are aligned on their matching texts.

## 3.3 — 2026-12-20
Every auto tool now reads the whole drawing first, the way a QS would, before it takes anything off.
- **Understand Drawing** (Home › Auto, and automatically before Walls & Openings): TakeoffDesk scans the whole sheet and shows what it found in a panel beside the drawing — the **main drawing** (green) and what is left out (red: details, other views, the legend, the title block), the **scale** of the main drawing with its evidence (plan title, title block, dimension texts), the **legend** with each row's meaning (wall type and size, fire-rating line, door type, hatch/finish), and the **layers** with their role (wall, door, grid, dimension…). Change anything that is wrong, then *Looks right — continue*. It is saved with the page.
- **Wrong page scale caught:** if the page scale is not the main drawing's scale (for example *Auto 1:25* taken from a detail note on a 1:100 plan), the panel says so and **Use 1:100** fixes it in one click. **Auto Scale** now uses the main drawing's scale too and leaves detail scales out.
- **Walls taken off at their legend size:** a wall drawn with the *200mm A.A.C Block Wall* hatch is taken off as a 200 mm wall. The measured width only decides between types that share one hatch (100 / 200 / 250 mm AAC). Only the main drawing is measured — details, legend and title block are left out.
- **Fire-rated walls:** fire-rating lines from the legend (1 hr, 2 hr) are no longer mistaken for walls. Walls that lie on them become their own items, for example *200mm A.A.C Block Wall (2 hr fire rated)*, split exactly where the rating line starts and stops.
- **Doors by legend type:** door swings are named by the legend door type they are drawn with, plus the leaf width — *1 Hr Fire Rated Door 900 mm*, *2 Hr Fire Rated Door 1000 mm*.
- **Door and window tags** are read only inside the main drawing and never from grid bubbles (D-1, D-2… grid lines are no longer counted as doors).
- **Auto Count** leaves out hits in the legend, title block and detail views of a scanned page.

## 3.2 — 2026-12-20
Auto Takeoff rebuilt to read the drawing the way it was drawn.
- **Walls by type from the legend** (Home › Walls & Openings): TakeoffDesk reads the drawing's legend ("200mm Solid Block Wall", "100mm A.A.C Block Wall"…), matches each row to its CAD layer and colour (AutoCAD layers are kept in PDFs), and measures every wall of that type along its centre line, with its real thickness taken from the drawing. Each type becomes one linear item in the folder *Block work*, drawn at its real width, with thickness and optional height for wall area and volume. T-junction branches stop at the face of the through wall; free ends go to the real end of the wall. On a test drawing with known walls the lengths were within 0.4 % and thicknesses within 2 mm. No legend? The drawing's wall layers are used; neither? the classic search.
- **Optional Claude check of the legend:** "Ask Claude to check the legend" sends only the legend picture and the text read from it to Claude (your API key) and applies its corrections.
- **Doors:** swings drawn as chains of short lines (how AutoCAD often exports arcs) are now found too — on the test basement plan 16 door leaves instead of 1.
- **Auto Count by shape:** box one symbol and TakeoffDesk finds the exact same drawn symbol — same layer and colour, any rotation or mirror — instead of matching pictures. Scanned drawings still use picture matching.
- **Preview before creating** for Walls & Openings, Auto Rooms, Auto Name and Auto Bookmark: a panel lists everything found (per type, with lengths, counts and a highlight on the drawing); tick what to create. One Undo removes it all.

## 3.1 — 2026-12-20
- **Drawings drawn by your computer's own PDF engine** (Mac: Core Graphics, the engine behind Preview; Windows: the built-in Windows PDF engine), like PlanSwift. Heavy sheets — for example A0 floor plans with hundreds of hidden 1200-dpi pictures inside — now open quickly and no longer use up memory, so the window no longer reloads by itself or shows blank pages. The built-in engine stays as a backup.
- **Snapping data is read without unpacking embedded pictures:** on a heavy A0 sheet the lines for snapping were ready in 1.4 s instead of 23 s.
- **Line width at real size, like PlanSwift:** linear and segment items have **Line width** (e.g. 100 mm) and **Line side** (Center, Left, Right) in the properties panel. The line is drawn at its true width on the drawing and changes as you type. Items from PlanSwift use their *Width* / *Line Width* / *Line Side*, and changes are saved back to the .SwiftJob. Leave it empty for a normal screen line.

## 3.0 — 2026-12-20
TakeoffDesk 3.0 — every PlanSwift 11/12 function from the guide, on Mac and Windows, checked end to end.
- **Full check of every function:** an automated run clicked every ribbon button on every tab (193), every dropdown item, the OK button of every dialog it opened, every right-click menu item (item list, page list, on a shape, on empty drawing), every hotkey, every settings section and option, every report, every built-in template and every item's properties panel — with no errors left. The 30 feature tests and the PlanSwift .SwiftJob round trip (byte-identical) pass, and the Excel add-in was run against a test copy of Excel's interface (link, relink, refresh, live update, BOQ row, all items with SUM total, new takeoff from a cell, show in TakeoffDesk, unlink).
- Fixed: **Excel Link** opened the old one-way dialog without the *Set up the Excel add-in* button.
- Fixed: **Schedule Concrete › Create items** with an empty table stopped with an error.
- Fixed: the Excel button on the Estimating tab skipped plugins' export event.
- Everything from 2.7–2.11 is included: PlanSwift hotkeys and recording tools, formulas and custom properties, estimating grid and reports, automation (Auto Name, Scale, Bookmark, Count, Rooms, Walls & Openings, Schedule Concrete), Excel two-way add-in, sub-items, shared network folder, template tab export, blank pages, Script Editor, band reports and the iOS-style icons.

## 2.11 — 2026-12-20
Everything left from the PlanSwift 11/12 guide, for **both Mac and Windows**, and new ribbon icons.
- **New ribbon icons:** every ribbon button is now an iOS-style rounded square tile. Prefer the old look? Settings › Interface › Ribbon icon style › Classic.
- **Excel add-in — two-way live link** (Home › Excel Link › Set up the Excel add-in): works inside Excel for Mac and Excel for Windows (Microsoft 365, Excel 2019 and later). Select a cell and click an item to link it; links refresh while you measure; **Insert BOQ row** and **Insert all items** build a linked bill with formulas; **Show in TakeoffDesk** jumps to the item; **New takeoff from cell** starts measuring the item named in a cell. Runs only on your computer through a private local certificate you approve once — nothing goes on the internet.
- **Auto Takeoff — walls, doors and windows** (Home › Auto › Walls & Openings): walls from pairs of parallel lines (one linear item per thickness, corners joined, T-junctions to the face), doors from their swing arcs (one count per leaf width; two leaves meeting = a double door), and door/window tags (D1, W1, WD-02…). Option to read only what is on screen.
- **Concrete volume from schedules** (Home › Auto › Schedule Concrete): reads a footing, column, beam or pile-cap schedule (Mark, L, W, D, No. — or 1500 x 1500 x 500 sizes) from the drawing or from rows pasted from Excel, makes one item per mark with its volume, and counts each mark's tags on the plans so the volume follows the count.
- **New ▾ and Paste ▾ split buttons** (Home › Takeoff) and **sub-items**: put items under other items (New › Sub-item, Paste › Paste as sub-item, Make sub-item of…). In a sub-item `[..\Area]`, `[..\Depth]`, `[..\Qty]` read the parent item and `[..\..\Name]` the grandparent. Copy and paste, templates and delete keep the whole tree.
- **Image and File path properties:** keep a photo or a picture of a detail in an item, or a link to a drawing, spec sheet or web page (opens with one click).
- **Item and template pictures:** give an item a picture (choose one, or a snapshot drawn from its shapes); it shows in the list, in the properties and on its template.
- **Template tabs export / import** (⋯ at the end of the template tabs, or right-click a tab): export a tab to a .tdtpl file, import one from a colleague, rename or delete a tab.
- **Shared network folder** (Home › Shared ▾, or Settings › Shared Folder): keep team jobs and templates on a server (`\\server\share`, `Z:\`, `/Volumes/…`). Open and save shared jobs; others see who has a job open, with read-only or take-over choices; shared templates appear on their own **Shared** tab (publish any of your tabs to it).
- **Blank pages** (Page › Blank Page): A4–A0, Letter, Tabloid, ARCH D, landscape or portrait, plain, grid or dots, at a scale — for sketches and site measurements.
- **Script Editor** (Settings › Script Editor): automate the open job with short scripts — set properties in bulk, list totals, rename items, ask for a value. Examples included; one Undo reverses a script. Scripts stay on your computer and never travel inside jobs or templates.
- **Band report designer** (Reports › Report Designer › Bands…): report title, page header, group header and footer, detail rows (shading, repeated headings), summary and page footer with fields such as `{Company}`, `{Job}`, `{Group}`, `{GroupTotal}`, `{Total}`, `{Page} of {Pages}` — and a paged **PDF** of the report.
- Formulas: `IF(a, b, c)` can now be part of a longer formula, e.g. `IF([Count]>0,[Count],4)*[Length]`.

## 2.10 — 2026-12-20
- **Auto Takeoff (rooms)** (Home › Auto): reads room names (Bedroom, Kitchen, Majlis, Living…) on a vector PDF and fills each enclosed room as its own area item in the folder *Rooms*, with the perimeter for skirting. Rooms that spill through an open doorway are skipped and listed.
- **Grid tool** (Tools › Layout): suspended-ceiling grid for the selected area — tile size, angle, main-tee direction, centred or from the page origin. Counts full and cut tiles, main tees, cross tees, wall angle and hangers, adds them as parts and draws the grid on the drawing.
- **Joist tool** (Tools › Layout): joists at a set spacing and direction — number, total length, longest joist and rim joists — added as parts and drawn on the drawing.
- **Excel link** (Home, next to Send Data): link your own BOQ workbook. Cells with `[[Item name]]` get the quantity; `[[Item name|Field]]` gets Qty, Takeoff, Area, Length, Perimeter, Volume, Count, WallArea, Rate, Cost, Price, Unit, Desc, any custom property or `Part:Part name`. Send data on demand or automatically every time the job is saved.

## 2.9 — 2026-12-20
Automation and revisions, like PlanSwift's Takeoff BOOST — but everything runs on your computer, so confidential drawings never leave it.
- **Auto Name:** reads each title block and renames pages *Sheet number - Sheet name* (A-101 - First Floor Plan), filing them into discipline folders. Skips pages you renamed; one Undo reverses the run.
- **Auto Scale:** finds printed scale notes (1:100, 1:20, 1/4" = 1'-0", 1" = 20') and scales the pages; your own scales are never changed.
- **Auto Bookmark:** turns callouts that name another sheet (SEE A-501, 3/A-501) into clickable hyperlinks and adds bookmarks for detail and section titles.
- **Auto Count:** drag a box around one symbol; TakeoffDesk finds the others on this page or all pages (including turned symbols), shows green boxes to review, then adds them to a count item.
- **Comparative overlay:** red = added, blue = deleted, grey = unchanged. **Align overlay** lines the sheets up from two matching points (move, scale and rotate).
- **Hyperlinks:** draw a link box on any callout to jump to a page or open a web address; right-click to delete.
- **Copy Pro** (Tools tab): Click & Copy, Copy Offset, Mirror Copy, Rotate Copy, 2D Array.
- **Markups:** Box, Rubber Stamp, Sticky Tab and Insert Image (Home tab); double-click a stamp or tab to edit it.
- **DXF import** at true scale ($INSUNITS) — lines, polylines with bulges, circles, arcs, blocks and text, with snapping. **BMP** pictures open too.
- **QA Checklist** (Reports tab): the guide's 10-point pre-submission check with automatic checks and a printable sign-off sheet, saved with the job.

## 2.8 — 2026-12-20
Estimating engine like PlanSwift.
- **Formulas:** `[Takeoff]`, `[Names With Spaces]`, `[..\Parent]`, Pascal-style `IF [Qty] > 20 THEN 'Pump Truck' ELSE 'Direct'`, `IF(a, b, c)`, `AND`, `OR`, `NOT`, `= <> < > <= >=`, `mod`, `div`, text in quotes and `&`, and text functions (`LEN`, `UPPER`, `LEFT`, `RIGHT`, `MID`, `TEXT`, `VALUE`). Parts can use the result of an earlier part by its name.
- **Formula library (ƒx)** next to every part formula, with the metric QS formulas from the PlanSwift guide (slab m³, sloped roof, blocks, mortar, plaster, paint litres, tiles, rebar, cable drops…).
- **Custom properties** (was "Variables") now have types: number/formula, text, check box, dropdown list linked to the Lists tab, memo, colour and slider — with unit, group, help text and lock.
- **Form Designer** and **input form:** choose which inputs are asked when an item or template starts; the form pops up before you draw.
- **Sub-parts:** add parts inside parts (⤷). In a sub-part `[..\Qty]` is the parent part's quantity.
- **Template tabs** in the Templates panel: Sample Templates, **Sample Parts** (drag a part onto an item, or click to add it), and your own tabs. New assemblies: Slab C40 - 200mm (the guide's worked example), Strip footing, Pad footing, Gypsum partition, Floor tiling 600×600.
- **Estimating grid:** multi-select (Ctrl/⌘-click, Shift-click) with bulk change of folder, rate, markup, waste and colour, and bulk delete; **calculated columns**; filter, type, sort and hide-parts; **saved views**; drag items onto a folder. Calculated columns are also in Excel/CSV exports and the column pickers.
- **Reports:** **Page Setup** (A3/A4/A5/Letter/Legal, orientation, margins, header and footer text, logo, page numbers), a **company logo** in Settings › Company, **Export to PDF**, and **Export to Excel Template** (`<begin data>` … `<end data>`, rows added as needed, your totals and formulas below the data keep working).
- **Settings:** Digitizer Tablet, License Manager and Analytics pages; reverse mouse-wheel zoom; area fill opacity and line thickness; automatic job backups (Documents › TakeoffDesk › Backups).

## 2.7 — 2026-12-20
Works like PlanSwift when drawing.
- **PlanSwift keys by default:** 1–4 new Area/Linear/Segment/Count, R Record, N New Section, A arc and C close while drawing, O rotate count symbol, F3 Snap, F6 Verify Points, F8 Ortho, F7 Fit, F10 Zoom box, F12 drawing ↔ Estimating, M Magnifier, E/D/S/F pan, = note, B bookmark, Space quick search, Page Up/Down, Alt+drag move, Ctrl/⌘+arrows array copy, right-drag pan.
- **Every key can be changed** in Settings › Keyboard Hotkeys. The TakeoffDesk classic keys are still there as a second layout. Ribbon tooltips show the keys of the active layout.
- **Recording options strip** in the status bar: Snap, Ortho, On line, **Freehand** (hold the mouse button and trace), **Verify Points** (type the exact length and angle after each click), **Point / Box** mode remembered for each tool, and a **Magnifier** loupe.
- **Ortho at 45°:** right-click the Ortho button.
- **Separate horizontal and vertical scale** for stretched or photocopied drawings, with *Calibrate vertical* and a **Scale Check** button. PlanSwift jobs with different X and Y scales now open with both.
- **Subtract from area:** right-click a shape to deduct it from the selected area; turn shapes into cut-outs and back.
- **Convert** items between Area and Linear (perimeter) and between Linear and Segment.
- **Move shapes to another item** (PlanSwift's Reassign).
- **Count symbols:** dot, circle, square, triangle, diamond, crosses, star or arrow, with size — and rotate them 90° with O.
- **Bookmarks** of saved views, shown under each page.
- **Page folders** (01 - Architectural, 02 - Structural…) in Pages, Bookmarks; drag pages to reorder them or move them into a folder.
- **Page Info:** size on paper, DPI, horizontal and vertical scale, rotation, items.
- **Quick search** (tap Space): commands, items, pages, bookmarks, templates and text printed on PDF drawings — it zooms to and highlights the text.
- **Print at exact scale** (actual size) or fitted to the paper.

## 2.6 — 2026-12-19
- **Use your Claude subscription (no API key):** a new **Use my Claude subscription** button in the Claude panel sets up TakeoffDesk as an extension for Anthropic's **Claude Desktop** app (and **Claude Code**). Claude then works with your Claude plan on the job open in TakeoffDesk:
  - reads the job, items, quantities, parts and prices, and writes a bill of quantities
  - looks at drawing pages (with the takeoff drawn on them)
  - creates items, adds parts, changes values and adds notes — changes appear at once, and **Undo** reverses them
  - shows an item on the drawing
- **Install in Claude Desktop** makes the extension file and opens it in Claude Desktop, which asks you to click Install. For Claude Code there is a command to copy.
- The connection works only on your computer: TakeoffDesk listens on this computer only and uses a new secret key each time it starts. Web pages cannot use it.
- The setup window shows when Claude last used TakeoffDesk and the last change it made.
- TakeoffDesk's own Claude panel still needs an API key or gateway, because Anthropic allows Claude plans only in its own apps.

## 2.5 — 2026-12-02
- **Much faster, especially on Windows:**
  - The drawing and the cursor are now on separate layers, so moving the mouse while taking off no longer redraws the whole drawing.
  - Panning and zooming move the drawing at once and sharpen it a moment after you stop.
  - Page pictures kept in memory are about 3 times smaller, and fewer are kept (many Windows PCs were using the heaviest setting), so large CAD PDFs open faster and use far less memory.
  - Snapping to crossing lines checks only lines near the cursor.
  - Reading the Windows accent colour and the key store no longer pauses the window.
  - The blur behind dialogs is now only used on the Mac.
- **Claude panel, like Claude for Excel:** a **Claude** button on the Home tab (and next to Undo/Redo) opens Claude docked on the right side of the drawing. Drag its edge to resize it or use ⇔ to make it wider.
- **Connect from the panel:** *Sign in with email*, *Use an API key*, or *Cloud provider or gateway* (Amazon Bedrock, Google Vertex AI or your company's gateway that speaks the Anthropic Messages API).
- **Skills:** /check-takeoff, /suggest-parts, /read-drawing and /boq-summary. Type **/** in the box to pick one, or click it on the start screen. *Create and manage your own skills* saves your own requests, like /check-slabs.
- **Chat:** answers appear as Claude writes them, with tables and lists. Item names in answers are links — click one to select that item and zoom to it on the drawing. **+** attaches pictures, PDFs, text or CSV files; the page button sends the current drawing page. Pick the model and effort (Low, Medium, High — High thinks longer before answering). The microphone uses Mac dictation or Windows voice typing. Stop a long answer with the stop button.
- **History:** each job keeps its past chats on this computer; open them from the clock button, or start a new chat.
- Changes Claude suggests (new items, parts, values) still wait for you to press **Apply**, and Undo works.

## 2.4 — 2026-12-02
- **New look that matches your computer:** calm light-grey and white, or dark grey in Dark Mode, following your Mac or Windows setting automatically (View › Theme › Auto). Buttons, selections and the active tool use the **accent colour you chose** in System Settings › Appearance (Mac) or Settings › Personalisation › Colours (Windows). On the Mac the sidebars and toolbar are softly see-through, so your wallpaper colour shows through like in Finder. Takeoff colours are not changed. The light green look is still there as **Green** and **Green dark**, with Blue and Gray.
- **Smooth like macOS:** dialogs grow in gently and fade out when closed, with the background slightly blurred; menus open with a short fade; messages slide up; side panels slide open and closed; tab changes fade; Zoom In, Zoom Out and Fit Page glide instead of jumping. Turning on Reduce motion in your system settings switches the animations off.
- **App icon in the macOS shape:** the icon now follows Apple's icon grid — the smooth "squircle" shape with the standard margin and soft shadow on the Mac, and the same shape on Windows.
- **Claude AI: sign in with email or an API key.** Claude AI › Account offers two ways. *Sign in with email* opens the Anthropic sign-in page in your browser and walks you through connecting; *Use an API key* takes a key you already have. The key is now kept in your Mac's Keychain or Windows Credential Manager instead of inside TakeoffDesk (a key saved before moves there automatically).

## 2.3 — 2026-12-02
- **Better snapping:** besides line ends, the cursor now snaps to the **midpoint** of a line (triangle marker) and to **where two lines cross** (circle marker). On **scanned PDFs, TIFs and pictures** TakeoffDesk looks at the picture itself and snaps to line ends, corners and crossings. Tools › Snap Options turns each kind on or off.
- **Arc:** Home › Arc. While drawing an area, cut-out or line, click a point on the curve and then the end of the curve — curved walls and edges come out as a smooth arc.
- **Typical pages and items:** Page › Typical × multiplies everything on a page (a typical floor used 5 times shows ×5 in the page list). Items have a **Multiplier (typical)** property for the same thing on one item.
- **Dimension lines:** Home › Dimension Line. Click two points and the real length is written on the drawing. View › Dimensions shows or hides them; they print and export with the page.
- **Freehand highlighter:** Home › Freehand. Hold the mouse button down and paint over the drawing.
- **Level and flip a page:** Page › Level Page (click two points along a line that should be level), Level by Angle, Flip Across, Flip Up/Down and Reset View. Only the view changes — takeoff and quantities stay exactly the same, and labels stay upright.
- **New Window:** Page › New Window opens the page in a second window (handy on a second screen). It updates as you take off.
- **Estimating columns:** Estimating › Columns chooses and orders the columns of the Takeoff Summary and the Excel/CSV export.
- **Report designer:** Reports › Report Designer. Pick columns, group by folder, type or page, sort, filter by type or folder and show totals. Save the layout and it appears in the report list next time, with print, Excel and HTML.
- **Single Click gap:** Tools › Single Click Gap. Enter your widest door or window opening and Single Click closes openings up to that width, so the fill stays in the room.
- **Legend in .SwiftJob files:** PlanSwift page legends are read and placed in the same spot, moving a legend is saved back, and a legend shown in TakeoffDesk is written as a PlanSwift legend.
- **Digitizer Record (as in PlanSwift):** Home › Record › Digitizer Record. Select a takeoff item and press it — the button turns orange, the item gets a red dot in the list, and every click on the drawing adds to that item (on any page) until you press Record again or Esc twice. Enter finishes one section and keeps recording. The ▾ menu has Record, Stop recording and New section. Works with a mouse, pen tablet or a digitizer in mouse mode.
- **PlanSwift hotkeys while taking off:** **N** finishes the current section and starts a new one for the same item (when you are not drawing, N continues the selected item or the item of the selected shape). **C** closes the area or line you are drawing (a line goes back to its first point). **A** makes the next click an arc point between the last click and the following click. **1 / 2 / 3 / 4** start a new Area, Linear, Segment or Count. Snap onto lines moves from N to **G**.
- **Toolbar fits any window:** when a ribbon is wider than the window, ‹ and › arrows appear and the mouse wheel scrolls it, so tools at the end (Dimension Line, Freehand, Highlight…) are always reachable.
- **Plugins can do more:** `TD.on('change' | 'page' | 'tool' | 'takeoff' | 'save' | 'export' | 'view', fn)`, `TD.addMenu('canvas' | 'item' | 'page' | 'all', label, fn)`, `TD.addColumn(id, label, fn, 'number' | 'money')`, `TD.drawOverlay(fn)`, `TD.addItem`, `TD.addNote`, `TD.items()`, `TD.pages()`, `TD.exportRows()` and `TD.store` for plugin settings.

## 2.2 — 2026-12-01
- **Legend on the drawing:** the takeoff legend is now part of the page, like a stamp. Drag it with the Select tool to place it, and it zooms with the drawing and prints and exports with the page. Each area, line and count shows its colour and symbol with the quantity. Double-click it or use View › Adjust Legend to change the title, size and quantities; right-click it to put it back in the corner or hide it.
- **Uses more of your computer:** Settings › Graphics › Performance (Automatic, Standard, High, Maximum). On stronger computers TakeoffDesk keeps more pages ready in memory, prepares the next pages in the background so switching is instant, renders drawings sharper, and reads PDFs on a separate processor core so the app stays responsive.
- **Claude AI (new tab):** an AI assistant powered by Claude that works only with your own Anthropic account (API key from console.anthropic.com, use billed to that account). Chat about the job, **Check Job** for missing or odd items, **Suggest Parts** for the selected item, and **Read Drawing** to describe a page and list what to take off. Changes Claude suggests (new items, parts, values) are only applied when you click Apply.

## 2.1 — scale required for takeoff
- Takeoff is only allowed on pages that have a scale. On an unscaled page, Area, Rect, Linear, Segment, Count, Cut-out, Single Click and Measure don't start; instead TakeoffDesk asks you to set the scale, with **Scale…** (pick 1:50, 1:100…) or **Dimension** (measure a known length). Turn this off in Settings › Takeoff Tools if you ever need to.

## 2.1 — lock and unlock properties
- The lock column in **Properties** now works. Click a lock to lock or unlock that property; the toolbar has **Lock all** and **Unlock all**, and right-clicking a row offers Lock, Unlock and Use the standard formula.
- **Unlocked** (open lock): you can change the value or formula. Name, Description, Colour, Qty, Waste %, Cost Each, Markup %, Depth, Slope, Height, Thickness, Folder and custom properties start unlocked.
- **Locked** (gold lock): the value is shown but can't be changed, in Properties or in the side panel — handy for rates and settings you don't want changed by mistake.
- **Calculated totals** (Cost Total, Markup Total, Price Total, Volume, Wall Area) start locked with the standard formula. Unlock one to type your own formula, e.g. Price Total = [Cost Total] * 1.2.
- **Grey lock**: values measured from the drawing (Area, Perimeter, Count, Segment/Point/Section Count, Price Each, Parts Cost, Folder Path) are always locked.
- Locks and your own formulas are kept in jobs and in .SwiftJob files.

## 2.1 — 2026-12-01
Ribbon tools to match PlanSwift's tabs, keeping TakeoffDesk's own extras:
- **Home:** Email Job, Zoom (drag a box), Segment takeoff, **Single Click** (click inside a closed room to take off its area), Send Data (copy quantities to paste into Excel), New Section, Markup Color, Overlay (show another page on top in colour to compare revisions) and Offset (copy a shape at a set distance).
- **Page:** Invert, Crop as New Page (keeps the scale), Set Origin and Offset Origin for the coordinates in the status bar.
- **Tools:** PDF to TIF Converter, Attach File to Job and Open File in Job (keep Excel sheets, specs and other documents inside a job; they travel in .tdjob files).
- **View:** Show/Hide Takeoffs, Notes, Markups, Cut-outs, Overlays and Legend; Adjust Labels, Adjust Notes and Adjust Markups.
- **Estimating:** New Item (typed-in quantity), New Segment, New Assembly, Filter, Refresh, Properties, Import Template, Copy/Paste and Up/Down/Out/In to arrange items.
- **Lists (new tab):** pick lists of materials, wall types, suppliers… suggested when typing part names and descriptions.
- **Templates:** New Folder/Area/Linear/Segment/Count templates with a template editor (parts, formulas, rates), Properties, Duplicate and Refresh.
- **Plugins (new tab):** Tools Manager, Import Plugin Package and Uninstall Plugin. Plugins are small scripts that can add their own buttons.

## 2.0 — 2026-12-01
- TakeoffDesk is now a Windows and Mac app only; the web version has been retired. Download the installers from Releases.

## 2.0 — 2026-11-29
- **App menu:** click the TakeoffDesk button (top left) for New, Open Job, Save, Print, Job Properties, Reload Job, Import Jobs and Templates, Close Job and Exit, with your **Recent Jobs** list beside them (press 1–9 to open one).
- **Right-click on the drawing:** Properties, Copy and Delete for the takeoff under the cursor, New Empty Tab, Open This Page in New Tab, Close Tab, Close All Other Tabs, Show Legend, New Section, Paste, Continue With (pick any takeoff to keep drawing it) and Undo.
- **Right-click in Pages, Bookmarks:** Properties, Copy, Paste, Open Page in New Tab, Continue With, Go To Page, Sort by Name, Delete and Update Labels for takeoff items; Open, Open in New Tab, Rename, Paste and Sort Pages by Name for pages.
- **Page tabs:** open several pages in tabs above the drawing and switch between them; Ctrl/⌘+T opens a new tab.
- **New takeoff window:** clicking Area, Rect, Linear or Count opens a Properties window: Name, Color, Fill Type, Folder, with Input (depth, height, waste, rate), Advanced (the full Properties window) and Form views. Turn it off in Settings › Takeoff Tools.
- **Fill types for areas:** Solid, Hatch or Outline only.
- Only the newest version is kept on the Releases page; older releases are removed automatically after each new one is published.

## 1.10 — in-app updates
- Updates install inside the desktop app: when a new version is out, TakeoffDesk shows what's new with **Update and restart**. It downloads the update, installs it, restarts and opens again on the new version. No separate download or installer to run.
- Updates are signed, and the app checks the signature before installing, so only builds from this project can be installed.
- Your current job is saved before updating; jobs, drawings and settings are kept.

## 1.10 — 2026-11-29
- Interface size setting (Settings › Interface): 70% to 140%. The default is now 85%, so buttons, panels and text are smaller and the drawing gets more room. Ctrl/⌘ + and Ctrl/⌘ − change it quickly; Ctrl/⌘ 0 goes back to 85%. Drawing zoom is separate.
- Every change is now released automatically: each update builds new Windows and Mac installers and publishes them, and everyone using TakeoffDesk gets the update notice. Version numbers count up with each update (1.10.x).

## 1.9.0 — 2026-11-29
- Light green is the new TakeoffDesk colour: the app icon, `.tdjob` job-file icon and installer icon are a matching family, and the Light, Dark and Gray themes use a light green accent (buttons, selected items, panel headers). New takeoff items start in green.
- Branded installers: the Windows setup file has its own icon (the app icon with a download badge) and green welcome and header pictures; on a Mac the disk window shows a green background with an arrow to drag TakeoffDesk into Applications.
- Note: macOS always shows a downloaded `.dmg` file with the standard disk-image icon; the TakeoffDesk look appears once it is opened.

## 1.8.0 — 2026-11-29
- Update notices. The desktop app checks GitHub for a newer published version when it starts and every few hours, and shows what's new with a button to download the right installer for Windows or Mac. Choose Later, or Skip this version.
- The website shows "TakeoffDesk has been updated — Reload now" as soon as a new version is live, even if the page is already open.
- Your current job is saved before you download or reload. Jobs, drawings and settings are kept: the installer replaces the app in place, and the website keeps jobs in your browser.
- Help › Check for Updates checks straight away; Settings › General has a switch to turn automatic checks off.
- Links such as Project Page now open in your web browser from the desktop app.

## 1.7.0 — 2026-11-29
- New app icon: a drawing sheet with a measured area, vertex handles and a dimension line. Small sizes (16–48 px) are drawn separately so they stay clear in the taskbar and Dock.
- `.tdjob` job files get their own matching file icon (a page with the same drawing, a zip strip and an orange TDJOB band) on Windows and Mac.
- Double-clicking a `.tdjob` file opens it in TakeoffDesk. If TakeoffDesk is already open, the job opens in the same window. "Open with TakeoffDesk" also works for PDFs, TIFs, images and `.SwiftJob` files.
- New favicon for the web version and new mark in the title bar.

## 1.6.0 — 2026-11-29
- Open and save PlanSwift `.SwiftJob` files (Home › SwiftJob, Tools › PlanSwift, or the Open Job window). Opening one brings in its pages and scales, folders, Area / Linear / Segment / Count items with their sections, cut-outs and arcs, colours, Qty and Price Each formulas, custom number properties such as Pitch, material parts and notes.
- Saving keeps everything TakeoffDesk does not change exactly as it was. A job opened from PlanSwift and saved again without edits gives a byte-for-byte identical `XMLData.XML` and the same page PDFs. Edits change only the items, sections, pages and notes you touched.
- New jobs made in TakeoffDesk can be saved as `.SwiftJob` too: each page becomes a single-page PDF (multi-page PDFs are split; TIF and image pages are turned into PDF pages).
- TakeoffDesk-only settings (waste %, markup, labour rates, other markups) travel inside the `.SwiftJob` in hidden properties so they come back when you reopen the file in TakeoffDesk.
- Formulas understand COS, SIN, TAN, PI, RoundUp, RoundDown, Power, Mod, Log and more, so PlanSwift formulas like `[Area]/COS([Pitch]*PI/180)` calculate.
- Jobs opened from PlanSwift keep the original PlanSwift data with the job and inside `.tdjob` backups.

## 1.5.0 — 2026-11-29
- Properties window for every takeoff item (double-click it in the tree, or Properties… in the side panel): grouped grid of Name, Formula, Input units, Result and Output units for Item, Estimating, Takeoff Data, Work Breakdown Structure and Custom properties; Input and Advanced views; Show Normal / All.
- Formulas use names in square brackets like `[Area] * [Depth] * 1.05`; Qty, Waste, Cost Each, Markup, Depth, Height, Thickness and Slope can be formulas; add your own custom properties with units and use them in parts.
- Settings rebuilt with Data Storage, General, Company, Keyboard Hotkeys, Interface, Zoom / Pan, Annotations, Graphics, Takeoff Tools, Snapping, Notifications, Property Groups and Advanced — each option works (open last job, open first page, remember last view, full-screen cursor, tool hints, legend, inverted drawings, smoothing, default colours and sizes for markups, company details on reports, property group order and more).

## 1.4.0 — 2026-11-29
- Jobs, like an estimating desk: each job keeps its drawings, takeoff, markups, folders and settings together.
- New Job wizard: job / quote number, description, notes, location and measurement type, then add drawings.
- Open Job window: list of saved jobs with thumbnail, pages, items, price total and date; search; delete, properties, copy, zip and unzip.
- Jobs save automatically while you work (Save or Ctrl/⌘+S also saves). The last job reopens when you start the app.
- Desktop app: jobs are real folders in Documents › TakeoffDesk › Jobs. Web version: jobs are kept in the browser on that computer.
- Job file format `.tdjob` (a zip with job.json and the original drawings): Tools › Zip Job and Unzip Job to back up or move jobs between computers.
- Adding drawings with no job open creates a job for them automatically.

## 1.3.0 — 2026-11-28
- Full ribbon: Home, Page, Tools, View, Estimating, Templates, Reports, Settings and Help tabs.
- Page tab: add pages, rename and batch rename, rotate left / right / 180, batch rotate, page scale, copy page to clipboard, close page.
- Tools tab: rotate and flip the selected takeoff, roof pitch calculator (angle, slope and hip/valley factors, apply to item), triangulate (area from three sides), export to Excel, save screenshot.
- Estimating tab: full-screen estimate grid by folder with description, quantity, units, cost each, markup %, price each and price total, editable in place; parts shown under their items; new folder / area / linear / count / part, delete, expand / collapse all, print.
- Templates tab: template manager — use, save from item, delete, export and import templates.
- Reports tab: report layouts (all items by type and folder, by folder, parts list, takeoff by page, quote summary) on a printable page; print, export to Excel, CSV and HTML.
- Settings tab: company name, job name, currency, theme, units, default waste and wall height, snap radius, skip-line size, mouse wheel, keyboard hotkeys, clearing saved data.
- Help tab: getting started and shortcuts.
- Items now have a description and markup %; Excel export adds markup, price total and description.
- Home tab: Print the current page with its takeoff.

## 1.2.0 — 2026-11-28
- New ribbon interface: Home, Page and View tabs with large tool buttons grouped as Job, Navigate, Zoom / Pan, Measure, Takeoff and Annotations.
- Left panel "Pages, Bookmarks": a tree of pages with each page's takeoff items, quantities, colours and show/hide bulbs, plus search; accordion for Takeoff Summary and Notes.
- Right panel "Templates, Parts, Inputs" that folds away to a side strip.
- Status bar with scale status, cursor position, Snap, Ortho and On-line toggles, and the current file and page.
- Back / Forward through pages you've viewed; New takeoff; Ortho mode (O).
- Page size and "Measurement type" shown above and below the sheet.

## 1.1.0 — 2026-11-28
- Colour themes: Auto, Light, Dark, Blue and Gray (Theme in the status bar).
- Assemblies: each item can have parts (materials and labour) whose quantities come from formulas such as `Area*Depth*1.05` or `roundup(WallArea*12.5)`, with material and labour rates.
- Custom variables per item for use in formulas.
- Templates: concrete slab, blockwork wall, plaster and paint, floor tiling, roof sheeting and doors, plus "Save as template" for your own.
- Slope (roof pitch) on area items; plan area shown alongside sloped area.
- Markups: text notes, arrows with callout text, highlights and revision clouds; move, edit and delete them.
- Move shapes by dragging; copy, paste and duplicate shapes and markups (Ctrl/⌘+C, V, D).
- Rotate pages 90° (PDF and images); takeoff rotates with the page.
- Summary for all pages or the current page only.
- Imperial feet-and-inches display (12'-6").
- Excel export adds a Parts sheet and parts / total cost columns.

## 1.0.0 — 2026-11-28
First release.
- Open PDF, TIF, PNG and JPG drawings; multi-page files.
- Scale presets (metric and imperial) and calibration from a known dimension.
- Area, rectangle, linear, count, cut-out and measure tools.
- Endpoint snapping on vector PDFs with hatch filtering; optional on-line snap; Shift for straight lines.
- Item properties: group, colour, depth/height/thickness, waste, unit rate and pricing basis.
- Excel (.xlsx), CSV, PNG and project (.takeoff.json) export.
- Desktop installers for Windows and macOS via Tauri 2.
