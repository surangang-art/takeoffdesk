// Copies the PDF / TIF libraries from node_modules into src/vendor so the
// desktop app works offline. Run after `npm install`:  npm run vendor
import { mkdirSync, copyFileSync, existsSync } from 'node:fs';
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
];
const licenses = [
  ['pdfjs-dist/LICENSE', 'pdfjs-LICENSE.txt'],
  ['pako/LICENSE', 'pako-LICENSE.txt'],
  ['utif/LICENSE', 'utif-LICENSE.txt'],
  ['pdf-lib/LICENSE.md', 'pdf-lib-LICENSE.txt'],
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
console.log('Libraries ready in src/vendor');
