const { test } = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { runInNewContext } = require("node:vm");
const { setImmediate: nextTurn } = require("node:timers/promises");

const html = readFileSync(require.resolve("../src/serve-uses.html"), "utf8");
const script = readFileSync(require.resolve("../src/serve-uses.js"), "utf8");

function editor(report) {
  const control = () => ({
    files: [], children: [], dataset: {}, add() {},
    append(...children) { this.children.push(...children); },
    replaceChildren(...children) { this.children = children; },
  });
  const elements = {};
  for (const [tag, id] of html.matchAll(/<[^>]*\bid="([^"]+)"[^>]*>/g)) {
    elements[id] = { ...control(), disabled: /\bdisabled\b/.test(tag) };
  }
  let ready;
  const listing = new Promise(resolve => { ready = resolve; });
  const requests = [];
  const downloads = new Map();
  runInNewContext(script, {
    document: {
      documentElement: {}, getElementById: id => elements[id],
      createElement: control, querySelectorAll: () => [],
    },
    Option: class {}, Blob, TextDecoder, URLSearchParams,
    URL: {
      createObjectURL(blob) { const id = "blob:" + downloads.size; downloads.set(id,blob); return id; },
      revokeObjectURL(id) { downloads.delete(id); },
    },
    DOMParser: class { parseFromString(text) { return { querySelector: () => text }; } },
    location: { search: "?job=7" },
    async fetch(path, options) {
      if (!options) return { ok:true, json: () => listing };
      const format = options.headers["X-Pqc-Format"];
      requests.push(format);
      return { ok:true, blob: () => report(format) };
    }
  });
  return { elements, requests, downloads, async start(data = {}) {
    ready({ observations:[], diagnostics:[], total:0, coverage:{status:"unknown"},
      input:{format:"inventory-v1",sha256:"a".repeat(64)}, as_of:"2027-01-01T00:00:00Z", ...data });
    await nextTurn();
  }};
}

const json = Buffer.from('{"basis":{"input_version":1}}');
const md = Buffer.from("日本語");
const view = Buffer.from("<main>申告</main>");
function bundle() {
  const lengths = Buffer.alloc(8);
  lengths.writeUInt32BE(json.length);
  lengths.writeUInt32BE(md.length,4);
  return new Blob([lengths,json,md,view],{type:"application/octet-stream"});
}

for (const fallback of [false,true]) {
  test(`use preview preserves bytes and invalidates edited downloads (fallback=${fallback})`, async () => {
    const session = editor(format => fallback
      ? new Blob([{bundle:view,json,md}[format]]) : bundle());
    const {elements:e,requests,downloads} = session;
    assert(e.load.disabled && e.editor.disabled);
    await session.start();
    assert(!e.load.disabled && !e.editor.disabled);
    const raw = e.editor.value.replaceAll("\n","\r\n");
    e.load.files = [new Blob([raw])];
    await e.load.onchange();
    await e.preview.onclick();
    assert.equal(e.result.children[0],view.toString());
    await e.evaluate.onclick();
    assert.deepEqual(requests, fallback ? ["bundle","json","md"] : ["bundle"]);
    const files = await Promise.all(e.files.children.map(link => downloads.get(link.href).text()));
    assert.deepEqual(files,[raw,json.toString(),view.toString(),md.toString()]);
    e.editor.oninput();
    assert(e.evaluate.disabled);
    assert.equal(downloads.size,0);
    assert.equal(e.result.children.length,0);
  });
}

test("stale and truncated use previews cannot enable export", async () => {
  let resolve;
  const deferred = new Promise(done => { resolve=done; });
  const {elements:e,start} = editor(() => deferred);
  await start();
  const pending = e.preview.onclick();
  e.asof.oninput();
  resolve(new Blob([new Uint8Array(8)],{type:"application/octet-stream"}));
  await pending;
  assert.equal(e.message.textContent,"");
  await e.preview.onclick();
  assert(e.evaluate.disabled);
  assert.match(e.message.textContent,/invalid_response/);
});

test("a valid response arriving after an edit cannot restore old decisions", async () => {
  let resolve;
  const deferred = new Promise(done => { resolve=done; });
  const {elements:e,start} = editor(() => deferred);
  await start();
  const pending = e.preview.onclick();
  e.editor.oninput();
  resolve(bundle());
  await pending;
  assert(e.evaluate.disabled);
  assert.deepEqual(e.result.children,[]);
  await e.evaluate.onclick();
  assert.deepEqual(e.files.children,[]);
});

test("diagnostic pages and distinct observations for one finding", async () => {
  const { elements:e, start } = editor();
  const diagnostics = Array.from({length:10}, () => ({code:"excluded_path"}));
  diagnostics.push({code:"read_failed",file:"設定.yml"});
  const observations = ["obs1","obs2"].map(observation =>
    ({observation, findings:["same"], rule:"JWT",path:"app.py",line:1}));
  await start({observations,diagnostics,total:2,coverage:{status:"partial",read_failed_files:1}});
  assert.match(e.info.textContent,/11/);
  assert.match(e.info.textContent,/読取失敗 1/);
  assert.equal(e.items.children.length, 2);
  for (const [i,label] of e.items.children.entries()) {
    assert(label.children[1].includes(observations[i].observation));
    assert(label.children[1].includes("same"));
  }
  assert(e.diagBack.disabled && !e.diagMore.disabled);
  e.diagMore.onclick();
  assert.match(e.diagnostics.textContent,/read_failed.*設定.yml/);
  assert(e.diagMore.disabled);
  e.diagBack.onclick();
  assert(!e.diagnostics.textContent.includes("read_failed"));
});
