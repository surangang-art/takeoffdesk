// Sets the version in package.json, src-tauri/tauri.conf.json and src-tauri/Cargo.toml.
// Used by the build workflows (not committed): node scripts/setversion.mjs 1.10.42
import { readFileSync, writeFileSync } from 'node:fs';
const v = process.argv[2];
if (!/^\d+\.\d+\.\d+$/.test(v || '')) throw new Error('usage: setversion.mjs X.Y.Z');
const edit = (f, re, to) => { const s = readFileSync(f, 'utf8'); if (!re.test(s)) throw new Error('no version in ' + f); writeFileSync(f, s.replace(re, to)); };
edit('package.json', /"version":\s*"[^"]*"/, `"version": "${v}"`);
edit('src-tauri/tauri.conf.json', /"version":\s*"[^"]*"/, `"version": "${v}"`);
edit('src-tauri/Cargo.toml', /^version\s*=\s*"[^"]*"/m, `version = "${v}"`);
console.log('version ' + v);
