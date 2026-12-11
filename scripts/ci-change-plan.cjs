'use strict';

const fs = require('node:fs');
const { execFileSync } = require('node:child_process');

function documentation(file) {
  return !file.includes('\\') && !file.split('/').includes('..') &&
    (/^(README(?:\.ja)?|AGENTS|SECURITY)\.md$/.test(file) ||
      file === 'tasks/README.md' ||
      /^(docs|prompts|\.agents)\/.+\.md$/.test(file));
}

function classify(event, files) {
  if (event === 'push') return 'push';
  if (event === 'workflow_dispatch') return 'full';
  if (event !== 'pull_request') throw new Error(`Unsupported event: ${event}`);
  return files.length > 0 && files.every(documentation) ? 'docs' : 'full';
}

function examples(text) {
  const result = [];
  let fence = null, lines = [];
  for (const line of text.split('\n')) {
    const marker = line.match(/^\s{0,3}(`{3,}|~{3,})(.*)$/);
    if (!fence && marker) {
      fence = marker[1];
      lines = /^(?:mermaid|text|plaintext)\s*$/.test(marker[2].trim()) ? null : [line];
    } else if (!fence && /`{3,}|~{3,}/.test(line)) {
      // Nested/list/blockquote fences and ambiguous inline delimiters need a
      // Markdown parser to classify precisely. Any change in such a document
      // conservatively requires full validation instead of risking a false skip.
      return [text];
    } else if (fence && marker && marker[1][0] === fence[0] &&
        marker[1].length >= fence.length && !marker[2].trim()) {
      if (lines) result.push([...lines, line].join('\n'));
      fence = null;
    } else if (fence && lines) lines.push(line);
  }
  if (fence) throw new Error('Unclosed documentation fence');
  return result;
}

function documentAt(revision, file) {
  const entry = execFileSync('git', ['ls-tree', '-z', revision, '--', file]).toString('utf8');
  if (!entry) return '';
  if (!/^100644 |^100755 /.test(entry)) throw new Error(`Not a regular document: ${file}`);
  return execFileSync('git', ['show', `${revision}:${file}`], { encoding: 'utf8', maxBuffer: 4 * 1024 * 1024 });
}

function plan(environment = process.env) {
  const event = environment.GITHUB_EVENT_NAME;
  if (event !== 'pull_request') return { mode: classify(event, []), files: [] };
  const payload = JSON.parse(fs.readFileSync(environment.GITHUB_EVENT_PATH, 'utf8'));
  const base = payload.pull_request?.base?.sha;
  const head = payload.pull_request?.head?.sha;
  for (const revision of [base, head]) {
    if (typeof revision !== 'string' || !/^[a-f0-9]{40}$/.test(revision)) {
      throw new Error('Missing or invalid PR revision');
    }
  }
  // No rename detection: moving executable input to a Markdown path must still
  // include the deleted executable path and require full validation.
  const output = execFileSync('git', ['diff', '--no-renames', '--name-only', '-z',
    `${base}...${head}`, '--'], { maxBuffer: 16 * 1024 * 1024 });
  const files = output.toString('utf8').split('\0').filter(Boolean);
  let mode = classify(event, files);
  if (mode === 'docs') {
    const ancestor = execFileSync('git', ['merge-base', base, head], { encoding: 'utf8' }).trim();
    if (files.some(file => JSON.stringify(examples(documentAt(ancestor, file))) !==
        JSON.stringify(examples(documentAt(head, file))))) mode = 'full';
  }
  return { mode, base, head, files };
}

if (require.main === module) {
  try {
    const result = plan();
    console.log(JSON.stringify(result, null, 2));
    fs.appendFileSync(process.env.GITHUB_OUTPUT, `mode=${result.mode}\n`);
    if (process.env.GITHUB_STEP_SUMMARY) {
      fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY,
        `CI mode: **${result.mode}** (${result.files.length} changed paths). Documentation mode runs static checks; full mode runs quality tests. Performance and isolated protocol checks remain held.\n`);
    }
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}

module.exports = { documentation, classify, examples, plan };
