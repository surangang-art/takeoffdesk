# Changelog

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
