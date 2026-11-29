// Writes the app version (from package.json) into src/index.html, and for the
// website also a build id plus src/version.json, which open pages poll to show
// "TakeoffDesk has been updated — Reload".
//   node scripts/stamp.mjs            -> version only (desktop builds)
//   node scripts/stamp.mjs <build-id> -> version + build id + version.json (website)
//   VERSION=1.10.42 overrides the package.json version
import { readFileSync, writeFileSync } from 'node:fs';
const pkg = JSON.parse(readFileSync('package.json', 'utf8'));
if (process.env.VERSION) pkg.version = process.env.VERSION;
const build = (process.argv[2] || '').replace(/[^\w.-]/g, '').slice(0, 40);
const file = 'src/index.html';
let html = readFileSync(file, 'utf8');
const re = /const APP_VERSION='[^']*',APP_BUILD='[^']*'/;
if (!re.test(html)) throw new Error('APP_VERSION line not found in src/index.html');
html = html.replace(re, `const APP_VERSION='${pkg.version}',APP_BUILD='${build || '__BUILD__'}'`);
writeFileSync(file, html);
if (build) {
  // top section of CHANGELOG.md = what's new in this version
  const log = readFileSync('CHANGELOG.md', 'utf8');
  const m = log.match(/\n## [^\n]*\n([\s\S]*?)(?=\n## |$)/);
  const notes = (process.env.NOTES || (m ? m[1] : '')).replace(/`/g, '').trim().slice(0, 1500);
  writeFileSync('src/version.json', JSON.stringify({ version: pkg.version, build, notes }, null, 1) + '\n');
}
console.log(`stamped ${pkg.version}${build ? ' build ' + build : ''}`);
