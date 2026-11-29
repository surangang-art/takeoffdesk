# Third-party notices

TakeoffDesk bundles these open-source libraries. Their own licence files are copied
into `src/vendor/licenses/` by `npm run vendor`.

| Library | Version | Used for | Licence | Source |
|---|---|---|---|---|
| pdf.js (`pdfjs-dist`) | 3.11.174 | Rendering PDF drawings and reading their vector lines for snapping | Apache-2.0 | https://github.com/mozilla/pdf.js |
| UTIF.js (`utif`) | 3.1.0 | Reading TIF/TIFF drawings (LZW, CCITT G3/G4, multi-page) | MIT | https://github.com/photopea/UTIF.js |
| pako | 2.1.0 | Deflate decompression for compressed TIFs | MIT and Zlib | https://github.com/nodeca/pako |
| pdf-lib | 1.17.1 | Splitting and building single-page PDFs for .SwiftJob files | MIT | https://github.com/Hopding/pdf-lib |
| Tauri | 2.x | Desktop app shell and installers | Apache-2.0 or MIT | https://github.com/tauri-apps/tauri |
| Archivo font | — | Interface font (loaded from Google Fonts when online; system font otherwise) | SIL Open Font License 1.1 | https://fonts.google.com/specimen/Archivo |

TakeoffDesk is an independent project. It is not affiliated with, endorsed by, or
derived from PlanSwift, ConstructConnect, Togal.AI or any other commercial takeoff
product, and contains none of their code or assets. It reads and writes the
PlanSwift `.SwiftJob` job layout only so you can exchange your own jobs; that layout
was worked out from sample job files. PlanSwift is a trademark of its owner.
