// Prints "what's new" for the release: the top section of CHANGELOG.md when this
// push changed it, otherwise the commit message (without trailer lines).
import { execSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
const sh = c => execSync(c, { encoding: 'utf8' });
let changed = false;
try { changed = sh('git diff --name-only HEAD~1 HEAD').split('\n').includes('CHANGELOG.md'); } catch { changed = true; }
let notes = '';
if (changed) {
  const m = readFileSync('CHANGELOG.md', 'utf8').match(/\n## [^\n]*\n([\s\S]*?)(?=\n## |$)/);
  notes = m ? m[1].trim() : '';
}
if (!notes) {
  notes = sh('git log -1 --format=%B').split('\n')
    .filter(l => !/^(Co-Authored-By|Claude-Session|Signed-off-by):/i.test(l)).join('\n').trim();
}
process.stdout.write(notes.slice(0, 3000));
