'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const { plan } = require('./ci-change-plan.cjs');

function check(root, files) {
  let checked = 0;
  for (const name of files) {
    const file = path.resolve(root, name);
    const stat = fs.lstatSync(file, { throwIfNoEntry: false });
    if (!stat) continue; // Deleted documentation.
    if (!stat.isFile()) throw new Error(`Not a regular document: ${name}`);
    const text = new TextDecoder('utf-8', { fatal: true }).decode(fs.readFileSync(file));
    let fence = null;
    for (const line of text.split('\n')) {
      if (/^(<<<<<<< |=======\s*$|>>>>>>> )/.test(line)) {
        // A Setext heading underline is valid Markdown.
        if (!/^=======\s*$/.test(line)) throw new Error(`Conflict marker: ${name}`);
      }
      const marker = line.match(/^\s{0,3}(`{3,}|~{3,})/);
      if (marker) {
        if (!fence) fence = marker[1];
        else if (marker[1][0] === fence[0] && marker[1].length >= fence.length &&
            line.trim() === marker[1]) fence = null;
        continue;
      }
      if (fence) continue;
      for (const match of line.matchAll(/\]\((<[^>]+>|[^\s)]+)(?:\s+"[^"]*")?\)/g)) {
        const target = match[1].replace(/^<|>$/g, '');
        if (/^(?:[a-z][a-z0-9+.-]*:|\/|#)/i.test(target) || /[${}`<>]/.test(target)) continue;
        const relative = decodeURIComponent(target.split('#')[0].split('?')[0]);
        if (relative && !fs.existsSync(path.resolve(path.dirname(file), relative))) {
          throw new Error(`Missing local link in ${name}: ${target}`);
        }
        checked += 1;
      }
    }
    if (fence) throw new Error(`Unclosed Markdown fence: ${name}`);
  }
  return checked;
}

if (require.main === module) {
  try {
    const result = plan();
    if (result.mode !== 'docs') throw new Error('Documentation check requires a docs-only PR');
    execFileSync('git', ['diff', '--check', `${result.base}...${result.head}`, '--'], { stdio: 'inherit' });
    const links = check(process.cwd(), result.files);
    console.log(`Checked ${result.files.length} documentation paths and ${links} local links. External URLs, anchors and executable examples were not executed.`);
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}

module.exports = { check };
