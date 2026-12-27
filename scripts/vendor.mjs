// Copies the PDF / TIF libraries from node_modules into src/vendor so the
// desktop app works offline. Run after `npm install`:  npm run vendor
import { mkdirSync, copyFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const nm = join(root, 'node_modules');
const out = join(root, 'src', 'vendor');
const lic = join(out, 'licenses');
mkdirSync(lic, { recursive: true });

const files = [
  ['pdfjs-dist/build/pdf.min.js', 'pdf.min.js'],
  ['pdfjs-dist/build/pdf.worker.min.js', 'pdf.worker.min.js'],
  ['pako/dist/pako.min.js', 'pako.min.js'],
  ['utif/UTIF.js', 'UTIF.js'],
  ['pdf-lib/dist/pdf-lib.min.js', 'pdf-lib.min.js'],
  // reads the text of scanned drawings without internet
  ['tesseract.js/dist/tesseract.min.js', 'tesseract.min.js'],
  ['tesseract.js/dist/worker.min.js', 'tesseract-worker.min.js'],
  ['tesseract.js-core/tesseract-core-simd-lstm.wasm.js', 'tesseract-core-simd-lstm.wasm.js'],
  ['tesseract.js-core/tesseract-core-lstm.wasm.js', 'tesseract-core-lstm.wasm.js'],
  ['@tesseract.js-data/eng/4.0.0_best_int/eng.traineddata.gz', 'eng.traineddata.gz'],
];
const licenses = [
  ['pdfjs-dist/LICENSE', 'pdfjs-LICENSE.txt'],
  ['pako/LICENSE', 'pako-LICENSE.txt'],
  ['utif/LICENSE', 'utif-LICENSE.txt'],
  ['pdf-lib/LICENSE.md', 'pdf-lib-LICENSE.txt'],
  ['tesseract.js/LICENSE.md', 'tesseract.js-LICENSE.txt'],
  ['tesseract.js-core/LICENSE', 'tesseract.js-core-LICENSE.txt'],
];

let missing = 0;
for (const [from, to] of files) {
  const src = join(nm, from);
  if (!existsSync(src)) { console.error('Missing ' + from + ' — did you run npm install?'); missing++; continue; }
  copyFileSync(src, join(out, to));
  console.log('vendor/' + to);
}
for (const [from, to] of licenses) {
  const src = join(nm, from);
  if (existsSync(src)) copyFileSync(src, join(lic, to));
}
if (missing) process.exit(1);

// tesseract.js 7.0.0 passes the language file itself instead of its name when the
// language is given as data, which the app does to work offline. Use the name.
{
  const f = join(out, 'tesseract-worker.min.js'), js = readFileSync(f, 'utf8');
  const bad = '"string"==typeof t?t:t.data})).join("+")', good = bad.replace('t.data', 't.code');
  if (js.includes(bad)) writeFileSync(f, js.replace(bad, good));
  else if (!js.includes(good)) { console.error('tesseract.js has changed: check the language fix in vendor.mjs'); process.exit(1); }
}
console.log('Libraries ready in src/vendor');
