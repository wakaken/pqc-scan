const {test} = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

// A small DOM test double exercises the embedded script without opening a browser.
class Element {
  constructor(tag='div', attrs={}) { this.tagName=tag.toUpperCase(); this.attrs=attrs; this.children=[]; this.parentElement=null; this.hidden=false; this.disabled=false; this.value=''; this.open=false; this.textContent=''; this.listeners={}; this.dataset={}; for(const [key,value]of Object.entries(attrs)) if(key.startsWith('data-')) this.dataset[key.slice(5).replace(/-([a-z])/g,(_,c)=>c.toUpperCase())]=value; }
  append(...children) { for(const child of children){child.parentElement=this;this.children.push(child);}return this; }
  after(sibling) { const i=this.parentElement.children.indexOf(this); sibling.parentElement=this.parentElement; this.parentElement.children.splice(i+1,0,sibling); }
  select() { this.selectionStart=0; this.selectionEnd=this.value.length; }
  hasAttribute(name) { return Object.hasOwn(this.attrs,name); }
  setAttribute(name,value) { this.attrs[name]=value; }
  getAttribute(name) { return this.attrs[name] ?? null; }
  matches(selector) { return selector.split(',').some(s=>{s=s.trim();return s.startsWith('.')?this.attrs.class===s.slice(1):s.startsWith('[')?Array.from(s.matchAll(/\[([^=\]]+)(?:="([^"]*)")?\]/g)).every(([,key,value])=>Object.hasOwn(this.attrs,key)&&(value===undefined||this.attrs[key]===value)):this.tagName.toLowerCase()===s;}); }
  querySelectorAll(selector) { return this.children.flatMap(c=>[...(c.matches(selector)?[c]:[]),...c.querySelectorAll(selector)]); }
  querySelector(selector) { return this.querySelectorAll(selector)[0]||null; }
  closest(selector) { for(let p=this;p;p=p.parentElement)if(p.matches(selector))return p;return null; }
  contains(child){for(let p=child;p;p=p.parentElement)if(p===this)return true;return false;}
  addEventListener(type,listener){this.listeners[type]=listener;}
  focus(){this.focused=true;if(this.ownerDocument)this.ownerDocument.activeElement=this;}
  scrollIntoView(){this.scrolled=true;}
}
const el=(tag,key,value='')=>new Element(tag,{[key]:value});
function harness(options = {}) {
  const root=el('main','data-compact-report');root.lang=options.lang || 'en';
  const controls=el('section','data-report-controls');
  for(const key of ['mode','search','severity','risk','rule-filter','file-filter']) controls.append(el(key==='search'?'input':'select',`data-${key}`));
  controls.querySelector('[data-mode]').value='candidate';
  controls.append(el('button','data-reset'));
  root.append(controls,el('p','data-report-status'),el('p','data-empty'),new Element('nav').append(el('button','data-prev'),el('span','data-page'),el('button','data-next')));
  root.children[3].attrs['data-group-pager']='';
  const rules=[];
  for(let g=0;g<25;g++){
    const rule=new Element('details',{'data-rule':'',id:`rule-${g}`});
    rule.append(new Element('summary'),el('span','data-match-count'),el('nav','data-occ-pager').append(el('button','data-occ-prev'),el('span','data-occ-status'),el('button','data-occ-next')));
    const list=el('div','data-occurrence-list');
    for(let i=0;i<25;i++)list.append(new Element('details',{'data-finding-id':`f-${g}-${i}`,'data-file':`source-${g}.java`,'data-inventory':String(g>=21),'data-severity':g>=21?'info':'high','data-risk':g>=21?'quantum-safe':'quantum-vulnerable','data-search':`rule-${g} source-${g}.java`,id:`finding-${g*25+i}`}).append(new Element('summary')));
    for (const occurrence of list.children) {
      const tabs = el('nav','data-occ-tabs');
      for (const key of ['overview','guidance','technical']) {
        const id=occurrence.attrs.id+'-'+key;
        const button=new Element('button',{'data-occ-tab':key,'aria-controls':id,id:id+'-tab'}); button.id=id+'-tab';
        tabs.append(button);
        occurrence.append(new Element('section',{'data-occ-panel':key,id}));
      }
      occurrence.append(tabs);
    }
    rule.append(list);root.append(rule);rules.push(rule);
  }
  if(options.initialAlias){
    const panel=root.querySelector('[id="finding-624-guidance"]');
    panel.append(new Element('span',{id:'legacy-code','data-anchor-alias':'real-code'}));
    panel.append(new Element('details').append(new Element('summary'),new Element('pre',{id:'real-code',tabindex:'0'})));
  }
  const frames=[];
  const location={hash:options.hash||''},window={isSecureContext:options.secure !== false,getSelection:()=>selection,listeners:{},requestAnimationFrame(f){frames.push(f);},addEventListener(k,f){this.listeners[k]=f;}};
  const selection={ranges:[],removeAllRanges(){this.ranges=[];},addRange(range){this.ranges.push(range);}};
  const ids = new Map(root.querySelectorAll('[id]').map(e=>[e.attrs.id,e]));
  const body=new Element('body');
  const document={body,activeElement:body,readyState:'loading',createElement:tag=>new Element(tag),addEventListener(){},documentElement:{lang:'en'},querySelector:s=>root.matches(s)?root:root.querySelector(s),getElementById:id=>ids.get(id)||root.querySelector(`[id="${id}"]`)};
  for(const element of root.querySelectorAll('[id]')) element.ownerDocument=document;
  vm.runInNewContext(fs.readFileSync(path.join(__dirname,'../crates/pqc_scan_report/src/compact.js'),'utf8'),{document,window,location,navigator:{clipboard:options.clipboard}});
  const click=key=>root.listeners.click({target:root.querySelector(`[data-${key}]`)});
  const input=()=>controls.listeners.input();
  return {root,controls,rules,click,input,location,window,document,selection,frames,
    copyFixture(side = 'after') {
      const example=new Element('div',{class:'reference-example'});
      const before=new Element('code');before.textContent='BEFORE_DO_NOT_COPY';
      const after=new Element('pre',{['data-reference-'+side]:'',id:side+'-code'});after.id=side+'-code';
      const code=new Element('code');code.textContent='complete after\nsecond line < > &\n';after.append(code);
      const button=new Element('button',{['data-copy-'+side]:side+'-code'});
      const status=el('p','data-copy-status');example.append(before,after,button,status);root.append(example);
      return {example,after,code,button,status,activate(){root.listeners.click({target:button});}};
    }};
}

test('default is compact and occurrence/group pagination preserves every record',()=>{
  const h=harness();
  assert.equal(h.rules.filter(r=>!r.hidden).length,20);
  assert.equal(h.rules[0].querySelectorAll('[data-finding-id]').filter(r=>!r.hidden).length,20);
  assert.ok(h.rules.every(r=>!r.open));
  h.click('occ-next');
  assert.equal(h.rules[0].querySelectorAll('[data-finding-id]').filter(r=>!r.hidden).length,5);
  h.click('next');assert.equal(h.rules.filter(r=>!r.hidden).length,1);
  h.click('reset');assert.equal(h.rules.filter(r=>!r.hidden).length,20);
  assert.equal(h.root.querySelectorAll('[data-finding-id]').length,625);
});
test('inventory, search, empty filters and resetting report correct counts',()=>{
  const h=harness(),get=k=>h.controls.querySelector(`[data-${k}]`);
  get('mode').value='inventory';h.input();assert.equal(h.rules.filter(r=>!r.hidden).length,4);
  assert.ok(h.root.querySelector('[data-report-status]').textContent.includes('100 / 625'));
  get('search').value='source-24.java';h.input();assert.deepEqual(h.rules.filter(r=>!r.hidden),[h.rules[24]]);
  get('severity').value='critical';h.input();assert.equal(h.root.querySelector('[data-empty]').hidden,false);
  h.click('reset');assert.equal(h.root.querySelector('[data-empty]').hidden,true);
  get('severity').value='info';h.input();assert.equal(get('mode').value,'all');assert.equal(h.rules.filter(r=>!r.hidden).length,4);
});
test('deep links reveal inventory findings outside both pagers',()=>{
  const h=harness();h.location.hash='#finding-624';h.window.listeners.hashchange();
  const target=h.document.getElementById('finding-624');
  assert.equal(h.rules[24].hidden,false);assert.equal(target.hidden,false);assert.equal(target.open,true);assert.equal(h.rules[24].open,true);assert.equal(target.scrolled,true);
  h.location.hash='#%broken';assert.doesNotThrow(()=>h.window.listeners.hashchange());
});


const settled = () => new Promise(resolve => setImmediate(resolve));
for (const lang of ['en','ja']) {
  test(`${lang}: copy uses the complete after text only and reports success without moving focus`, async()=>{
    const written=[];const h=harness({lang,clipboard:{writeText:async text=>written.push(text)}});
    const f=h.copyFixture();f.button.focus();f.activate();await settled();
    assert.deepEqual(written,[f.code.textContent]);assert.ok(!written[0].includes('BEFORE_DO_NOT_COPY'));
    assert.equal(f.after.focused,undefined);assert.equal(f.button.disabled,false);
    assert.equal(f.status.textContent,lang==='ja'?'変更後の参考例をコピーしました。':'After example copied.');
  });
  for (const mode of ['denied','missing','insecure']) test(`${lang}: ${mode} clipboard selects only after for manual copy`,async()=>{
    let calls=0;const h=harness({lang,secure:mode!=='insecure',clipboard:mode==='missing'?undefined:{writeText:async()=>{calls++;throw new Error('denied');}}});
    const f=h.copyFixture();f.activate();await settled();
    const manual=f.example.querySelector('[data-manual-copy]');
    assert.equal(manual.focused,true);assert.equal(f.after.hidden,true);
    assert.equal(manual.value,f.code.textContent);assert.equal(manual.selectionStart,0);assert.equal(manual.selectionEnd,f.code.textContent.length);
    assert.equal(manual.attrs.readonly,'');assert.ok(manual.attrs['aria-label']);assert.equal(f.button.disabled,false);
    assert.match(f.status.textContent,lang==='ja'?/手動コピー欄/:/manual-copy field/);
    assert.equal(calls,mode==='denied'?1:0);
  });
  test(`${lang}: selection failure gives accurate manual instructions`,async()=>{
    const h=harness({lang});h.document.createElement=()=>{const manual=new Element('textarea');manual.select=()=>{throw new Error('unavailable');};return manual;};
    const f=h.copyFixture();f.activate();await settled();
    assert.match(f.status.textContent,lang==='ja'?/全文を選択し、手動で/:/Select the complete after example/);
    assert.equal(h.selection.ranges.length,0);
  });
}


test('pending clipboard operation preserves enabled focus target and ignores repeat activation',async()=>{
  let finish;let calls=0;
  const h=harness({clipboard:{writeText:()=>{calls++;return new Promise(resolve=>{finish=resolve;});}}});
  const f=h.copyFixture();f.button.focus();f.activate();f.activate();
  assert.equal(calls,1);assert.equal(f.button.disabled,false);
  assert.equal(f.button.attrs['aria-busy'],'true');assert.equal(f.button.focused,true);
  finish();await settled();assert.equal(f.button.attrs['aria-busy'],'false');
  f.activate();assert.equal(calls,2);finish();await settled();
});

test('occurrence tabs use independent roving focus, keyboard endpoints and hash reveal',()=>{
 const h=harness();
 const first=h.document.getElementById('finding-0'), second=h.document.getElementById('finding-1');
 const tabs=first.querySelectorAll('[data-occ-tab]');
 assert.equal(tabs.length,3);
 assert.equal(tabs[0].attrs.role,'tab');
 assert.equal(tabs[0].attrs['aria-selected'],'true');
 assert.equal(tabs[1].tabIndex,-1);
 assert.equal(h.document.getElementById('finding-0-guidance').hidden,true);
 const key=(tab,key)=>{let prevented=false;tab.listeners.keydown({key,preventDefault(){prevented=true;}});return prevented;};
 assert.equal(key(tabs[0],'ArrowRight'),true);
 assert.equal(tabs[1].focused,true);
 assert.equal(tabs[1].tabIndex,0);
 assert.equal(h.document.getElementById('finding-0-guidance').hidden,false);
 assert.equal(second.querySelectorAll('[data-occ-tab]')[0].attrs['aria-selected'],'true');
 assert.equal(key(tabs[1],'End'),true);assert.equal(tabs[2].attrs['aria-selected'],'true');
 assert.equal(key(tabs[2],'ArrowRight'),true);assert.equal(tabs[0].attrs['aria-selected'],'true');
 assert.equal(key(tabs[0],'ArrowLeft'),true);assert.equal(tabs[2].attrs['aria-selected'],'true');
 assert.equal(key(tabs[2],'Home'),true);assert.equal(key(tabs[0],'Tab'),false);
 h.controls.querySelector('[data-search]').value='impossible';h.input();
 h.location.hash='#finding-624-technical';h.window.listeners.hashchange();
 const target=h.document.getElementById('finding-624-technical');
 assert.equal(target.hidden,false);assert.equal(target.focused,true);
 assert.equal(h.document.getElementById('finding-624').hidden,false);
 assert.equal(h.document.getElementById('finding-624').open,true);
 assert.equal(h.rules[24].hidden,false);
});

for (const lang of ['en','ja']) {
 test(`${lang}: before-only copy and real script failure fallback keep exact code`,async()=>{
  const written=[];
  const h=harness({lang,clipboard:{writeText:async value=>written.push(value)}});
  const f=h.copyFixture('before');f.activate();await settled();
  assert.deepEqual(written,[f.code.textContent]);
  assert.match(f.status.textContent,lang==='ja'?/変更前/:/Before/);
  assert.equal(f.button.attrs['aria-busy'],'false');
  const denied=harness({lang,clipboard:{writeText:async()=>{throw Error('denied');}}});
  const d=denied.copyFixture('before');d.activate();await settled();
  const manual=d.example.querySelector('[data-manual-copy]');
  assert.equal(manual.value,d.code.textContent);
  assert.equal(manual.selectionStart,0);assert.equal(manual.selectionEnd,d.code.textContent.length);
  assert.equal(manual.focused,true);assert.equal(manual.hasAttribute('readonly'),true);
  assert.match(d.status.textContent,lang==='ja'?/変更前/:/before/);
 });
}

test('report-wide plan aliases focus their destination without disturbing filters; local aliases reveal paged tabs',()=>{
 const h=harness();
 const article=new Element('article',{id:'migration-plan-0',tabindex:'-1'});
 const binding=new Element('li',{id:'plan-binding-7',tabindex:'-1'});
 binding.append(new Element('span',{id:'shared-0-0','data-anchor-alias':'plan-binding-7'}));article.append(binding);
 h.root.append(article);
 h.controls.querySelector('[data-search]').value='impossible';h.input();
 h.location.hash='#shared-0-0';h.window.listeners.hashchange();
 assert.equal(binding.focused,true);assert.equal(binding.scrolled,true);
 assert.equal(h.controls.querySelector('[data-search]').value,'impossible');
 const local=h.document.getElementById('finding-624-guidance');
 local.append(new Element('span',{id:'shared-group-24','data-anchor-alias':'finding-624-technical'}));
 h.location.hash='#shared-group-24';h.window.listeners.hashchange();
 const target=h.document.getElementById('finding-624-technical');
 assert.equal(target.hidden,false);assert.equal(target.focused,true);
 assert.equal(h.document.getElementById('finding-624').hidden,false);
 h.location.hash='#shared-0-0';h.window.listeners.hashchange();
 assert.equal(binding.focused,true);
});

test('cold legacy code aliases restore native fragment focus after load without stealing reader focus',()=>{
 const h=harness({initialAlias:true,hash:'#legacy-code'});
 const target=h.document.getElementById('real-code');
 assert.equal(target.closest('details').open,true);
 h.document.activeElement=h.document.body; // native fragment phase after synchronous initialization
 h.window.listeners.load();assert.equal(h.frames.length,1);h.frames.shift()();
 assert.equal(h.document.activeElement,target);
 const reader=new Element('button');h.document.activeElement=reader;
 h.window.listeners.load();h.frames.shift()();assert.equal(h.document.activeElement,reader);
 h.document.activeElement=h.document.body;h.window.listeners.load();h.location.hash='#finding-0';h.frames.shift()();assert.equal(h.document.activeElement,h.document.body);
});

// Exercise the standalone graph with the same theme bootstrap as the scan report.
function graphReport(search, preferences, empty = false, extend = () => {}) {
  class GraphElement extends Element {
    classList = {toggle() {}};
    style = {setProperty() {}};
    getBoundingClientRect() {return {left:0,right:150,top:0,bottom:80,width:150,height:80};}
    click() { if (this.tagName === 'A') return; this.onclick(); }
    set className(value) { this.attrs.class = value; }
    matches(selector) {
      if (selector === '[data-edge]') return this.dataset.edge !== undefined;
      return super.matches(selector);
    }
    replaceChildren() { this.children = []; this.textContent = ''; }
    get text() { return [this.textContent, ...this.children.map(c => c.text)].join(' '); }
    change(value) { this.value = value; this.onchange(); }
  }
  const read = name => fs.readFileSync(path.join(__dirname, '../crates/pqc_scan_report/src',name),'utf8');
  const elements = {};
  for (const [,tag,id] of read('crypto_graph.html').matchAll(/<(\w+) [^>]*?\bid="([^"]+)"/g)) {
    elements[id] = new GraphElement(tag);
  }
  const site = (path,line) => ({path,line,column:1});
  const def = site('settings.ts',1), value = site('settings.ts',2), ref = site('sign.ts',4);
  const call = site('client.ts',7);
  const nodes = [
    {kind:'function', label:'issue', site:site('sign.ts',3)},
    {kind:'setting', label:'ALG', site:def},
    {kind:'scheme', label:'RS256'},
    {kind:'function', label:'submit', site:site('client.ts',5)},
    {kind:'scheme', label:'HS256'}
  ].map((point,id) => ({id,point}));
  const edges = [
    {from:0,to:1,kind:'reads',evidence:[ref,site('sign.ts',1),value]},
    {from:1,to:2,kind:'specifies',evidence:[value]},
    {from:3,to:0,kind:'calls',evidence:[call,site('client.ts',1),nodes[0].point.site]},
    {from:1,to:4,kind:'specifies',evidence:[site('settings.ts',3)]}
  ];
  const extra = extend(nodes,edges,site);
  if (extra?.paired) {
    elements.scanReport = new GraphElement('a');
    elements.scanReport.setAttribute('href','report.html');
  }
  elements.data.textContent = JSON.stringify({
    nodes:empty?[]:nodes, edges:empty?[]:edges, coverage:{status:empty?'partial':'complete_within_scope',read_failed_files:empty?1:0}, bindings:[],
    stops:empty?[]:[{reason:'dynamic',site:site('other.ts',10)}], ...extra
  });
  elements.hints = {textContent:JSON.stringify(extra?.hints || {items:[]})};
  const location = new URL('http://localhost/graph.html'+search);
  const document = {
    documentElement:{lang:'ja',dataset:{}},
    getElementById:id=>elements[id],
    addEventListener(){},
    createElementNS:(_,tag)=>new GraphElement(tag),
    createElement:tag=>new GraphElement(tag),
    querySelectorAll:s=>elements.tree.querySelectorAll(s)
  };
  const context = vm.createContext({
    document, URL:class extends URL {static createObjectURL(blob){elements.csv=blob; return 'blob:test';}}, Blob,
    setTimeout(){}, URLSearchParams, location, window:{location,addEventListener(){}}, localStorage:preferences,
    ResizeObserver:class {observe(){}},
    history:{replaceState(_state,_title,url){location.href=url.href;}},
    matchMedia:()=>({matches:false})
  });
  for (const name of ['theme-init.js','crypto_graph.js']) vm.runInContext(read(name),context);
  return {ui:elements,html:document.documentElement,location};
}

test('graph uses scan theme preferences, URL overrides and the original report language', () => {
  const prefs = new Map([['pqc-scan-theme','dark']]);
  const store = {getItem:key=>prefs.get(key), setItem:(key,value)=>prefs.set(key,value)};
  const {ui,html,location} = graphReport('',store);
  assert.equal(html.dataset.theme,'dark');
  assert.equal(ui.theme.value,'dark');
  assert.equal(ui.themeLabel.text,'表示');
  assert.match(ui.tree.text,/submit.*issue.*設定元.*ALG.*RS256.*HS256/);
  assert.match(ui.answer.text,/issue.*ALG.*submit/);
  assert.equal(ui.inspector.hidden,true);
  assert.equal(ui.links.children.length,4);
  ui.tree.querySelectorAll('button').find(b=>b.text.includes('issue')).click();
  assert.equal(ui.inspector.hidden,false);
  assert.match(ui.evidenceTitle.text,/issue.*ALG/);
  assert.match(ui.proof.text,/sign.ts:4.*RS256.*settings.ts:2/);
  assert.doesNotMatch(ui.proof.text,/import|require/i);
  ui.theme.change('light');
  assert.equal(prefs.get('pqc-scan-theme'),'light');
  assert.equal(location.searchParams.get('theme'),'light');
  const override = graphReport('?theme=dark&lang=en',store);
  assert.equal(override.html.dataset.theme,'dark');
  assert.equal(override.ui.themeLabel.text,'Theme');
  assert.equal(prefs.get('pqc-scan-theme'),'light');
});

test('graph language switch keeps both sides, selected evidence, search and gap filters', () => {
  const {ui,location} = graphReport('',{});
  ui.search.value='HS256';
  ui.search.oninput();
  ui.hits.children[0].click();
  ui.tree.querySelectorAll('button').find(b=>b.text.includes('issue')).click();
  assert.match(ui.proof.text,/RS256.*settings.ts:2.*HS256.*settings.ts:3/);
  ui.tree.querySelectorAll('button').find(b=>b.text.includes('submit')).click();
  ui.file.change('other.ts');
  ui.reason.change('dynamic');
  ui.language.change('en');
  assert.equal(location.searchParams.get('lang'),'en');
  assert.match(ui.tree.text,/submit.*issue.*Setting.*ALG.*HS256/);
  assert.equal(ui.search.value,'HS256');
  assert.equal(ui.hits.hidden,true);
  assert.match(ui.evidenceTitle.text,/submit calls issue/);
  assert.match(ui.proof.text,/client.ts:7/);
  assert.equal(ui.file.value,'other.ts');
  assert.equal(ui.reason.value,'dynamic');
  assert.match(ui.gaplist.text,/runtime.*other.ts:10/);
  ui.language.change('ja');
  assert.match(ui.evidenceTitle.text,/submit が issue を呼び出します/);
  assert.doesNotMatch(ui.gaplist.text,/runtime/);
});

test('empty graph supports offline language and theme changes with storage blocked', () => {
  const blocked = () => {throw new Error('unavailable');};
  const {ui,html} = graphReport('?lang=invalid&theme=invalid',{getItem:blocked,setItem:blocked},true);
  assert.equal(html.lang,'ja');
  ui.theme.change('dark');
  ui.language.change('en');
  assert.equal(html.dataset.theme,'dark');
  assert.match(ui.subject.text,/No dependency paths/);
  assert.match(ui.answer.text,/selected source files/);
  ui.language.change('ja');
  assert.match(ui.answer.text,/対象のソースファイル/);
  ui.language.change('en');
  assert.equal(ui.map.hidden,true);
  assert.equal(ui.coverage.hidden,true);
  assert.equal(ui.back.hidden,true);
  assert.match(ui.gaps.text,/Inspection is partial/);
  assert.match(ui.gaps.text,/Read failures 1/);
});

test('graph uses one search across files, functions and specified values with reversible navigation',()=>{
  const {ui}=graphReport('',{});
  for(const query of ['client.ts','submit']){
    ui.search.value=query;
    ui.search.oninput();
    assert.equal(ui.hits.children.length,1);
    ui.hits.children[0].click();
    assert.equal(ui.subject.text,'submit');
    assert.match(ui.tree.text,/submit.*issue.*ALG.*RS256/);
    ui.tree.querySelectorAll('button').find(b=>b.text.includes('issue')).click();
    assert.match(ui.proof.text,/client.ts:7:1.*ソースの抜粋はありません/);
    assert.doesNotMatch(ui.proof.text,/→|呼び出しの要約/);
    assert.equal(ui.subject.text,'submit');
    ui.search.value='issue';
    ui.search.oninput();
    ui.hits.children[0].click();
    assert.equal(ui.subject.text,'issue');
    ui.back.click();
    assert.equal(ui.subject.text,'submit');
    ui.back.click();
    assert.equal(ui.subject.text,'ALG');
    assert.equal(ui.back.hidden,true);
  }
  ui.search.value='unrelated';
  ui.search.oninput();
  assert.match(ui.hits.text,/一致する項目がありません/);
  assert.equal(ui.subject.text,'ALG');
});

test('graph keeps immediate dependencies visible with 200 callers and bounds both directions',()=>{
  const {ui}=graphReport('',{},false,(nodes,edges,site)=>{
    for(let i=0;i<200;i++){
      const id=nodes.length;
      nodes.push({id,point:{kind:'function',label:'wrap'+i,site:site('wrap.ts',i+1)}});
      edges.push({from:id,to:0,kind:'calls',evidence:[site('wrap.ts',i+1),nodes[0].point.site]});
    }
    const api=nodes.length;
    nodes.push({id:api,point:{kind:'api',label:'jwt.sign',site:site('sign.ts',1)}});
    edges.push({from:0,to:api,kind:'calls',evidence:[site('sign.ts',6)]});
  });
  ui.search.value='issue';
  ui.search.oninput();
  ui.hits.children[0].click();
  assert.equal(ui.links.children.length,200);
  assert.match(ui.tree.text,/wrap0.*issue.*ALG.*jwt.sign/);
  assert.match(ui.gaps.text,/表示上限/);
  assert.equal(ui.direction.hidden,false);
  ui.direction.change('out');
  assert.match(ui.tree.text,/ALG.*RS256.*jwt.sign/);
  assert.doesNotMatch(ui.tree.text,/wrap/);
  assert.equal(ui.links.children.length,4);
  ui.direction.change('in');
  assert.doesNotMatch(ui.tree.text,/jwt.sign/);
});

test('graph search leaves Tab navigation alone and ignores IME confirmation',()=>{
  const {ui}=graphReport('',{});
  ui.search.focus();
  ui.search.onfocus?.();
  assert.equal(ui.hits.children.length,0);
  ui.search.value='submit';
  ui.search.oninput();
  const key={key:'Enter',target:ui.search,preventDefault(){this.prevented=true;}};
  ui.finder.onkeydown({...key,isComposing:true});
  assert.equal(ui.subject.text,'ALG');
  assert.equal(ui.hits.children[0].tabIndex,-1);
  ui.finder.onkeydown(key);
  assert.equal(ui.subject.text,'submit');
  assert.equal(key.prevented,true);
});

test('cycle in a graph is marked and does not create unbounded expansion',()=>{
  const {ui}=graphReport('',{},false,(nodes,edges,site)=>{
    edges.push({from:0,to:3,kind:'calls',evidence:[site('sign.ts',10),nodes[3].point.site]});
  });
  assert.match(ui.tree.text,/循環/);
  assert.equal(ui.links.children.length,5);
  assert.equal(ui.direction.hidden,true);
});

function declaredGraph(status, {ambiguous = false, unbound = false, stopped = false, secondLine = false} = {}) {
  return graphReport('',{},false,(nodes,edges,site)=>{
    const caller = site('client.ts',7);
    const use = {id:'USE2',node:5,scope:'scope-id',operation:'operation-id',peer:'partner',
      role:'sign',confirmation:status,links:[{target:unbound?null:3,caller,site:site('sign.ts',4),evidence:['e1']}]};
    nodes.push({id:5,point:{kind:'use',label:use.id}});
    if(!unbound) edges.push({from:5,to:3,kind:'declared',evidence:[caller]});
    if(ambiguous) edges.push({from:3,to:0,kind:'calls',evidence:[{...caller,column:24},site('client.ts',1),nodes[0].point.site]});
    if(secondLine){
      const next = site('client.ts',9);
      edges.push({from:3,to:0,kind:'calls',evidence:[next,site('client.ts',1),nodes[0].point.site]});
      edges.push({from:5,to:3,kind:'declared',evidence:[next]});
      use.links.push({target:3,caller:next,site:site('sign.ts',10),evidence:['e1']});
    }
    const records = (status==='conflict'?['active','unused']:status==='unknown'?[]:[status])
      .map(value=>({use:use.id,value,source:'operations',status:'active',reference:'private-ref'}));
    const snippets = [{path:'client.ts',line:7,first:5,lines:[
      'function submit() {','  const msg = [masked-sensitive-value];','  return issue(msg);','}', '// </script>']}];
    return {snippets,stops:stopped?[{reason:'dynamic',site:{...caller,column:32}}]:[],bindings:[{site:caller,observation:'observation-v1-test',findings:['finding-v1-test']}],
      assessment:{uses:[use],scopes:[{id:use.scope,environment:'prod'}],records,
        evidence:[{id:'e1',observation:'observation-v1-test'}]}};
  });
}

test('graph shows protected source and declaration status without duplicate controls or record identifiers',()=>{
  const {ui}=declaredGraph('unknown');
  assert.equal(ui.coverage.hidden,true);
  for(const key of ['list','rows','pivot','scope','schemes','uses','calls']) assert.equal(ui[key],undefined);
  const select = text=>ui.tree.querySelectorAll('button').find(b=>b.text.includes(text)).click();
  select('呼び出し元');
  assert.match(ui.proof.text,/client.ts:7:1.*submit.*return issue/);
  assert.doesNotMatch(ui.proof.text,/観測|observation-v1|finding-v1/);
  select('業務利用');
  assert.match(ui.proof.text,/本番.*未確認.*partner.*業務担当者.*client.ts:7:1.*submit.*return issue.*sign.ts:4/);
  assert.equal(ui.proof.querySelectorAll('[aria-current="location"]').length,1);
  const highlight=ui.proof.querySelector('[aria-current="location"]');
  assert.equal(highlight.querySelector('.ln').text,'7');
  assert.equal(highlight.querySelector('.tx').text,'  return issue(msg);');
  assert.equal(highlight.getAttribute('aria-current'),'location');
  assert.equal(ui.proof.querySelectorAll('.tx').length,5);
  assert.equal(ui.proof.querySelectorAll('script').length,0);
  ui.language.change('en');
  assert.match(ui.proof.text,/Production.*Unconfirmed.*Call.*client.ts:7:1.*Source \(redacted\)/);
  ui.search.value='USE2';
  ui.search.oninput();
  for(const el of [ui.tree,ui.evidenceTitle,ui.proof,ui.hits]){
    assert.doesNotMatch(el.text,/USE2|operation-id|scope-id|observation-v1|finding-v1|private-ref/);
  }
});

test('declarations keep conflicting answers distinct and never infer a call from a declared edit site',()=>{
  for(const options of [{ambiguous:true},{unbound:true},{stopped:true}]){
    const {ui}=declaredGraph('conflict',options);
    ui.search.value='USE2';
    ui.search.oninput();
    ui.hits.children[0].click();
    ui.tree.querySelectorAll('button').find(b=>b.text.includes('業務利用')).click();
    assert.match(ui.proof.text,/競合.*運用記録.*利用中.*運用記録.*不使用.*client.ts:7.*sign.ts:4/);
    assert.doesNotMatch(ui.proof.text,/→|private-ref|return issue/);
    if(options.unbound) assert.match(ui.proof.text,/実装を特定できません/);
  }
});

test('a selected declaration keeps only its own caller line and change site',()=>{
  const {ui}=declaredGraph('active',{secondLine:true});
  const declarations=ui.tree.querySelectorAll('button').filter(b=>b.text.includes('業務利用'));
  declarations[0].click();
  assert.match(ui.proof.text,/client.ts:7:1.*sign.ts:4/);
  assert.doesNotMatch(ui.proof.text,/client.ts:9|sign.ts:10/);
  declarations[1].click();
  assert.match(ui.proof.text,/client.ts:9:1.*sign.ts:10/);
  assert.doesNotMatch(ui.proof.text,/client.ts:7|sign.ts:4/);
  ui.search.value='USE2';
  ui.search.oninput();
  ui.hits.children[0].click();
  ui.tree.querySelectorAll('button').find(b=>b.text.includes('業務利用')).click();
  assert.match(ui.proof.text,/client.ts:7:1.*sign.ts:4.*client.ts:9:1.*sign.ts:10/);
});

test('a declared use with no implementation has no inferred call or production claim',()=>{
  const {ui}=graphReport('',{},false,(nodes)=>{
    nodes.push({id:5,point:{kind:'use',label:'USE3'}});
    return {stops:[],assessment:{scopes:[{id:'scope-id',environment:'staging'}],records:[],
      uses:[{node:5,id:'USE3',role:'verify',scope:'scope-id',confirmation:'unknown',links:[]}]}};
  });
  ui.search.value='USE3';
  ui.search.oninput();
  assert.match(ui.hits.text,/検証.*staging.*未確認/);
  ui.hits.children[0].click();
  assert.match(ui.answer.text,/実装は申告されていません/);
  assert.doesNotMatch(ui.answer.text,/本番|特定できません/);
  assert.equal(ui.links.children.length,0);
});

test('a paired finding opens the exact graph edge and returns with display preferences', () => {
  const pair = () => ({paired:true});
  const {ui} = graphReport('?lang=en&theme=dark#edge-2-finding-27',{},false,pair);
  assert.equal(ui.subject.textContent,'submit');
  assert.equal(ui.inspector.hidden,false);
  assert.match(ui.evidenceTitle.textContent,/submit calls issue/);
  assert.match(ui.proof.text,/client.ts:7/);
  assert.equal(ui.scanReport.getAttribute('href'),'report.html?lang=en&theme=dark#finding-27');
  ui.language.change('ja'); ui.theme.change('light');
  assert.equal(ui.scanReport.getAttribute('href'),'report.html?lang=ja&theme=light#finding-27');
  assert.match(ui.scanReport.textContent,/スキャンレポート/);
  assert.match(ui.proof.text,/client.ts:7/);
  for (const hash of ['#edge-90000-finding-3','#edge-1-finding-//example.org','#edge--1-finding-2']) {
    const {ui} = graphReport(hash,{},false,pair);
    assert.equal(ui.inspector.hidden,true);
    assert.equal(ui.scanReport.getAttribute('href'),'report.html?lang=ja&theme=light');
  }
  const single = graphReport('#edge-2-finding-27',{});
  assert.equal(single.ui.scanReport,undefined);
  assert.equal(single.ui.inspector.hidden,true);
});

test('overview separates scan limits from local gaps, preserves exact unknown calls and returns to choices', () => {
  const {ui} = graphReport('',{},false,(nodes,edges,site)=>{
    const api=nodes.length;
    nodes.push({id:api,point:{kind:'api',label:'Cipher.getInstance',site:site('Example.java',1)}});
    nodes.push({id:api+1,point:{kind:'library',label:'javax.crypto'}});
    const call=site('Example.java',42);
    edges.push({from:0,to:api,kind:'calls',evidence:[call]});
    edges.push({from:api,to:api+1,kind:'imports',evidence:[site('Example.java',1)]});
    return {paired:true,truncated:true,stops:[{site:call,reason:'unsupported'},
      {site:site('large.java',131),reason:'limit'},
      ...Array.from({length:62},(_,i)=>({site:site('unrelated.ts',i+1),reason:'dynamic'}))]};
  });
  assert.equal(ui.map.hidden,true);
  assert.match(ui.catalog.text,/暗号方式.*RS256.*ライブラリ.*javax.crypto.*方式を特定.*Example.java:42/);
  assert.equal(ui.gaplist.children.length,50);
  ui.moreStops.click();
  assert.equal(ui.gaplist.children.length,64);
  assert.match(ui.scopeNotice.text,/上限/);
  assert.equal(ui.gaps.hidden,true);
  ui.catalog.querySelectorAll('button').find(b=>b.text.includes('Example.java:42')).click();
  assert.equal(ui.inspector.hidden,false);
  assert.match(ui.proof.text,/Example.java:42/);
  assert.match(ui.gaps.text,/方式/);
  assert.doesNotMatch(ui.gaps.text,/上限/);
  assert.equal(ui.inPath.checked,true);
  assert.equal(ui.gaplist.children.length,1);
  ui.overview.click();
  assert.equal(ui.inPath.checked,false);
  ui.language.change('en');
  assert.match(ui.catalog.text,/Libraries.*javax.crypto/);
  ui.catalog.querySelectorAll('button').find(b=>b.text.includes('javax.crypto')).click();
  assert.match(ui.tree.text,/Cipher.getInstance.*javax.crypto/);
  ui.overview.click();
  assert.equal(ui.map.hidden,true);
});

test('an unbound declaration at the first line stays separate from file parsing errors',()=>{
  const {ui} = graphReport('',{},false,(_nodes,_edges,site)=>({
    stops:[{reason:'unbound',site:{...site('caller.java',1),byte_start:null}}]
  }));
  assert.equal(ui.scopeNotice.hidden,true);
  assert.match(ui.gaplist.text,/申告.*caller.java:1:1/);
  ui.language.change('en');
  assert.match(ui.gaplist.text,/declaration.*caller.java:1:1/);
});

test('a declarations-only graph does not offer nonexistent scheme or library choices',()=>{
  const {ui} = graphReport('',{},false,(nodes,edges)=>{
    nodes.splice(0,nodes.length,{id:0,point:{kind:'use',label:'use1'}});
    edges.length=0;
    return {stops:[],assessment:{scopes:[],records:[],uses:[{node:0,role:'verify',links:[],confirmation:'unknown'}]}};
  });
  assert.equal(ui.catalog.hidden,true);
  assert.match(ui.subject.text,/経路を特定できません/);
  assert.match(ui.answer.text,/申告を検索/);
});

test('qualified API references remain available alongside incomplete file declarations', () => {
  const {ui} = graphReport('',{},false,(nodes,edges,site)=>{
    const id=nodes.length, at=site('work.rb',7);
    nodes.push({id,point:{kind:'api',label:'OpenSSL::HMAC.digest',site:at}});
    nodes.push({id:id+1,point:{kind:'library',label:'OpenSSL (Ruby)'}});
    edges.push({from:0,to:id,kind:'calls',evidence:[at]});
    edges.push({from:id,to:id+1,kind:'imports',evidence:[at]});
    return {paired:true,stops:[{site:{...site('work.rb',1),byte_start:null},reason:'unsupported'}]};
  });
  ui.catalog.querySelectorAll('button').find(b=>b.text.includes('OpenSSL (Ruby)')).click();
  assert.match(ui.scopeNotice.text,/宣言や構文の一部が未解決/);
  assert.match(ui.tree.text,/参照位置/);
  ui.language.change('en');
  assert.match(ui.tree.text,/Reference/);
  assert.doesNotMatch(ui.tree.text,/Import /);
});

test('migration impact separates independent selectors, upstream checks and inventory leads', () => {
  const {ui}=graphReport('',{},false,(nodes,edges,site)=>{
    nodes.push({id:5,point:{kind:'function',label:'verify',site:site('verify.ts',2)}});
    edges.push({from:5,to:2,kind:'specifies',evidence:[site('verify.ts',4)]});
    edges.push({from:3,to:0,kind:'calls',evidence:[site('client.ts',8),site('client.ts',1),nodes[0].point.site]});
    return {paired:true};
  });
  assert.match(ui.subject.text,/PQC移行/);
  const scheme=ui.catalog.querySelectorAll('button').find(b=>b.text.includes('RS256'));
  assert.match(scheme.text,/ファイル · 2/);
  scheme.click();
  const rows=()=>ui.impact.querySelectorAll('.impact-site');
  assert.equal(rows().length,2);
  assert.match(ui.impact.text,/settings.ts:2:1.*verify.ts:4:1/);
  assert.doesNotMatch(ui.impact.text,/settings.ts:3|HS256|client.ts/);
  rows()[1].click();
  assert.match(ui.proof.text,/verify.ts:4:1/);
  assert.doesNotMatch(ui.tree.text,/ALG|issue|submit/);
  ui.impact.querySelector('button').click();
  assert.equal(ui.subject.text,'RS256');
  ui.impact.querySelectorAll('button')[1].click();
  assert.equal(rows().length,2);
  assert.match(ui.impact.text,/issue.*sign.ts:4:1.*submit.*client.ts:7:1/);
  assert.doesNotMatch(ui.impact.text,/verify.ts|settings.ts/);
  rows()[1].click();
  assert.match(ui.proof.text,/client.ts:7:1/);
  ui.back.click();
  ui.language.change('en');
  assert.match(ui.impact.text,/Readers and callers.*client.ts:7:1/);
  ui.impact.querySelector('button').click();
  rows()[0].click();
  assert.match(ui.proof.text,/settings.ts:2:1/);
  assert.doesNotMatch(ui.tree.text,/verify/);
});

test('migration review keeps direct sites beyond the diagram cap accessible and preserves the page',()=>{
  const {ui}=graphReport('',{},false,(nodes,edges,site)=>{
    for(let line=1;line<=202;line++){
      edges.push({from:0,to:2,kind:'specifies',evidence:[site('sign.ts',line)]});
    }
    return {paired:true};
  });
  ui.catalog.querySelectorAll('button').find(b=>b.text.includes('RS256')).click();
  assert.match(ui.gaps.text,/表示上限/);
  const next=()=>ui.impact.querySelector('.impact-pages').querySelectorAll('button')[1];
  for(let i=0;i<33;i++)next().click();
  assert.equal(next().disabled,true);
  ui.impact.querySelectorAll('.impact-site').at(-1).click();
  assert.match(ui.proof.text,/sign.ts:202:1/);
  ui.back.click();
  assert.match(ui.impact.text,/199–203/);
});

test('migration review does not infer a caller from a declaration or an observation',()=>{
  const {ui}=declaredGraph('active');
  ui.overview.click();
  ui.catalog.querySelectorAll('button').find(b=>b.text.includes('RS256')).click();
  ui.impact.querySelectorAll('button')[1].click();
  assert.doesNotMatch(ui.impact.text,/業務利用|本番|USE2|partner/);
  assert.match(ui.tree.text,/業務利用/);
});

test('inventory-only schemes remain exact, separate and navigable without any static graph',()=>{
  const {ui}=graphReport('',{},true,(_n,_e,site)=>({hints:{limited:true,items:[
    {algorithm:'RSA',site:site('a.cs',1)}, {algorithm:'RSA',site:site('a.cs',1)},
    {algorithm:'RSASSA-PSS',site:site('b.cs',2)}
  ]}}));
  assert.equal(ui.map.hidden,true);
  assert.equal(ui.impact.hidden,true);
  assert.match(ui.catalog.text,/1,000/);
  ui.catalog.querySelectorAll('button').find(b=>b.querySelector('b')?.textContent==='RSA').click();
  assert.equal(ui.unlinked.open,true);
  assert.match(ui.clues.text,/a.cs:1/);
  assert.doesNotMatch(ui.clues.text,/b.cs/);
  assert.equal(ui.clues.children.length,1);
  ui.language.change('en');
  assert.doesNotMatch(ui.clues.text,/b.cs/);
  ui.search.oninput();
  assert.match(ui.clues.text,/b.cs:2/);
  assert.equal(ui.map.hidden,true);
});

test('an implementation may both specify a scheme and call another implementation using it',()=>{
  const {ui}=graphReport('',{},false,(_nodes,edges,site)=>{
    edges.push({from:3,to:2,kind:'specifies',evidence:[site('client.ts',10)]});
    return {paired:true};
  });
  ui.catalog.querySelectorAll('button').find(b=>b.text.includes('RS256')).click();
  assert.match(ui.impact.text,/client.ts:10/);
  ui.impact.querySelectorAll('button')[1].click();
  assert.match(ui.impact.text,/submit.*client.ts:7:1/);
  assert.doesNotMatch(ui.impact.text,/client.ts:10/);
});

test('family review keeps source, inventory and direct evidence distinct and protects filtered CSV', async () => {
  const path = '  =cmd,"note".java';
  const {ui} = graphReport('?lang=en',{},false,(_nodes,_edges,site)=>({
    paired:true,hints:{
      items:[{algorithm:'RS256',site:site('outside.php',7)}],
      tests:[path],review:[['RSA',site(path,6)],['RS256',site('settings.ts',2)]],
      guide:{RS256:{risk:'vulnerable',purpose:'signature',candidates:['ML-DSA']}},
      date:'2026-12-02'
    }
  }));
  const p=ui.families;
  assert.match(p.querySelector('button').text,/RSA.*vulnerable/);
  p.querySelector('button').click();
  const rows=()=>p.querySelectorAll('.review-line');
  assert.equal(rows().length,3);
  assert.match(p.querySelector('.review-total').text,/2 other files · 1 test/);
  assert.doesNotMatch(p.querySelector('.review-files').text,/HS256|client.ts/);
  const [purpose,evidence,file]=p.querySelectorAll('select');
  purpose.change('signature');
  assert.equal(rows().length,2);
  file.change('test');
  assert.equal(rows().length,0);
  assert.equal(p.querySelector('.download').disabled,true);
  purpose.change('');
  evidence.change('source');
  assert.equal(rows().length,1);
  assert.equal(rows()[0].querySelector('button'),null);
  p.querySelector('.download').click();
  const csv=await ui.csv.text();
  assert.ok(csv.includes('"\'  =cmd,""note"".java"'));
  assert.doesNotMatch(csv,/outside.php|ML-DSA|settings.ts|\bHS256\b/);
  file.change('');
  evidence.change('direct');
  rows()[0].querySelectorAll('button').at(-1).click();
  assert.match(ui.impact.text,/ML-DSA/);
  ui.overview.click();
  ui.language.change('ja');
  assert.equal(rows().length,1);
  assert.match(rows()[0].text,/方式の指定/);
});

test('review pagination and saved data preserve evidence gaps and independent sites', () => {
  const {ui}=graphReport('',{},false,(_nodes,_edges,site)=>({
    paired:true,hints:{review:null,limited:true,items:Array.from({length:14},(_,i)=>({algorithm:'RSA',site:site('other.java',i+1)}))}
  }));
  const p=ui.families;
  p.querySelector('.review-options').querySelectorAll('button').find(b=>b.text.includes('RSA')).click();
  assert.match(p.text,/再スキャン/);
  assert.match(p.text,/上限/);
  assert.equal(p.querySelectorAll('.review-line').length,12);
  p.querySelector('.impact-pages').querySelectorAll('button')[1].click();
  assert.equal(p.querySelectorAll('.review-line').length,3);
  p.querySelectorAll('select')[1].change('direct');
  assert.equal(p.querySelectorAll('.review-line').length,1);
  assert.match(p.querySelector('.review-files').text,/settings.ts/);
});

test('a later or stopped API cannot supply the operation of a separate multiline selector', () => {
  const {ui}=graphReport('?lang=en',{},false,(nodes,edges,site)=>{
    nodes.push({id:5,point:{kind:'api',label:'KeyPairGenerator.getInstance'}});
    nodes.push({id:6,point:{kind:'scheme',label:'RSA'}});
    for (const line of [8,9,10,11]) {
      edges.push({from:0,to:5,kind:'calls',evidence:[{...site('other.ts',line),column:line===9?50:1}]});
      edges.push({from:0,to:6,kind:'specifies',evidence:[{...site('other.ts',line),column:30}]});
    }
    edges.push({from:0,to:5,kind:'calls',evidence:[{...site('other.ts',11),column:16}]});
    return {paired:true};
  });
  ui.families.querySelector('button').click();
  const rows=ui.families.querySelectorAll('.review-line');
  assert.match(rows.find(b=>b.text.includes('8:30')).text,/Key generation/);
  for(const line of [9,10,11]) assert.match(rows.find(b=>b.text.includes(line+':30')).text,/Use unknown/);
});

test('reassessment explains source-only omissions even without surviving rows', () => {
  const {ui}=graphReport('?lang=en',{},true,()=>({hints:{items:[],review:null}}));
  assert.equal(ui.families.hidden,false);
  assert.match(ui.families.text,/fresh scan/);
  assert.equal(ui.families.querySelector('button'),null);
});

test('family names recognize PBKDF2 variants and XDH without assigning a KB replacement', () => {
  const {ui}=graphReport('?lang=en',{},true,(_nodes,_edges,site)=>({hints:{
    items:['PBKDF2WithHmacSHA256','PBKDF2WithHmacSHA512','XDH'].map((algorithm,i)=>({algorithm,site:site('registry.java',i+1)}))
  }}));
  for (const [family,count] of [['KDF',2],['EC',1]]) {
    ui.families.querySelectorAll('button').find(b=>b.text.includes(family)).click();
    assert.equal(ui.families.querySelectorAll('.review-line').length,count);
    assert.match(ui.families.querySelector('.review-files').text,/Unassessed/);
  }
});

function schemeGapReport(line, calls, options={}) {
  const path=options.path || 'Example.java';
  return graphReport('?lang=ja',{},false,(nodes,edges,site)=>{
    const owner=nodes.length;
    nodes.push({id:owner,point:{kind:'function',label:'getSignature',site:{...site(path,183),column:18}}});
    const stops=[];
    for(const [label,column,reason] of calls){
      const id=nodes.length,call={...site(path,184),column,byte_start:700+column};
      nodes.push({id,point:{kind:'api',label,site:site(path,2)}});
      edges.push({from:owner,to:id,kind:'calls',evidence:[call]});
      if(reason) stops.push({site:call,reason});
    }
    const snippets=line ? [{path,line:184,first:183,lines:[
      'public Signature getSignature(String sigAlgName) {',line,'}'
    ]}] : [];
    return {paired:true,snippets,stops,...options};
  }).ui;
}

test('a protected wrapper argument guides the reviewer to its caller without changing the graph',()=>{
  const ui=schemeGapReport('return Signature.getInstance(JavaAlgorithm.getJavaAlgorithm(sigAlgName), provider);',
    [['Signature.getInstance',8,'unsupported']]);
  assert.match(ui.gaplist.text,/sigAlgName.*getSignature.*183/);
  ui.gaplist.querySelector('button').click();
  const note=()=>ui.proof.querySelector('.warning-note').text;
  assert.match(note(),/署名・検証.*理由.*sigAlgName.*戻り値.*確認先.*getSignature.*183.*呼び出し元/);
  assert.doesNotMatch(note(),/provider|RSA|ECDSA/);
  assert.equal(ui.gaps.querySelector('.gap-preview').hidden,true);
  ui.close.click();
  assert.equal(ui.gaps.querySelector('.gap-preview').hidden,false);
  ui.gaps.querySelector('button').click();
  assert.match(ui.proof.text,/Example.java:184:8/);
  ui.language.change('en');
  assert.match(note(),/Reason.*return value.*Where to check.*sigAlgName.*getSignature.*183/);
  assert.doesNotMatch(note(),/確認/);
});

test('the gap selector uses the marked column and avoids unrelated calls and settings',()=>{
  const api='Signature.getInstance',prefix=api+'(algorithm); ',line=prefix+api+'(sigAlgName);';
  const ui=schemeGapReport(line,[[api,1,'unsupported'],[api,prefix.length+1,'unsupported']]);
  ui.gaplist.querySelector('button').click();
  const picker=ui.gaps.querySelector('select');
  assert.equal(picker.children.length,2);
  assert.doesNotMatch(ui.proof.querySelector('.warning-note').text,/sigAlgName/);
  picker.change(picker.children[1].value);
  assert.match(ui.gaps.querySelector('.gap-preview').text,/sigAlgName/);
  ui.gaps.querySelector('button').click();
  assert.match(ui.proof.querySelector('.warning-note').text,/sigAlgName/);
  assert.ok(ui.proof.text.includes('Example.java:184:'+(prefix.length+1)));
  const mismatch=schemeGapReport(line,[[api,1,'unsupported']],{stops:[
    {reason:'unsupported',site:{path:'Example.java',line:184,column:1,byte_start:999}},
    {reason:'limit',site:null}
  ]});
  assert.equal(mismatch.gaplist.querySelector('button'),null);
  assert.doesNotMatch(mismatch.catalog.text,/Example.java:184:1/);
  mismatch.search.value='getSignature';
  mismatch.search.oninput();
  mismatch.hits.querySelector('button').click();
  assert.doesNotMatch(mismatch.tree.text,/未解決あり/);
  mismatch.tree.querySelectorAll('button').find(b=>b.text.includes(api)).click();
  assert.equal(mismatch.proof.querySelector('.warning-note'),null);
  assert.equal(mismatch.gaplist.children.length,0);
});

test('scheme checks distinguish visible settings, conditions, masked lines and missing excerpts',()=>{
  const api='Cipher.getInstance';
  for (const [arg,expected] of [
    ['System.getenv([masked-sensitive-value])',/環境変数.*既定値/],
    ['cfg ? first : second',/分岐条件/],
    ['pick(header.getAlgorithm())',/関数の定義/],
    ['[masked-sensitive-value]',/第1引数の暗号方式/],
    ['"UNRELATED_TEXT"',/第1引数の暗号方式/]
  ]){
    const ui=schemeGapReport(api+'('+arg+');',[[api,1,'unsupported']]);
    assert.match(ui.gaplist.text,expected);
    assert.doesNotMatch(ui.gaplist.text,/UNRELATED_TEXT|masked|header|cfg/);
  }
  for(const [label,expected] of [
    ['jwt.sign',/第3引数の algorithm/],['jwt.decode',/algorithms 引数/],
    ['crypto.subtle.wrapKey',/第4引数/],['openssl_verify',/第4引数/],
    ['EVP_DigestInit_ex',/コンテキスト/],['rsa.SignPSS',/第3引数/],
    ['RSA.VerifyData',/パディング/],['Header::new',/第1引数/],['OpenSSL::Digest.new',/第1引数/]
  ]){
    const ui=schemeGapReport(null,[[label,1,'unsupported']]);
    assert.match(ui.gaplist.text,expected);
    ui.gaplist.querySelector('button').click();
    assert.match(ui.proof.text,/ソースの抜粋はありません/);
    assert.match(ui.proof.querySelector('.warning-note').text,expected);
  }
});

test('specific stop reasons take precedence over clues in protected source',()=>{
  for(const [reason,action] of [['limit',/再スキャン/],['ambiguous',/再代入/],
    ['unavailable',/検査範囲/],['dynamic',/実行時/]]){
    const ui=schemeGapReport('Signature.getInstance(sigAlgName);',[['Signature.getInstance',1,reason]]);
    assert.match(ui.gaplist.text,action);
    assert.doesNotMatch(ui.gaplist.text,/sigAlgName/);
    ui.gaplist.querySelector('button').click();
    assert.match(ui.proof.querySelector('.warning-note').text,action);
  }
});

test('redaction before an API or its owner prevents column-based misattribution',()=>{
  const api='Signature.getInstance';
  const prefix='[masked-sensitive-value]; '+api+'(algorithm); ';
  const shifted=schemeGapReport(prefix+api+'(sigAlgName);',[[api,prefix.length+1,'unsupported']]);
  assert.doesNotMatch(shifted.gaplist.text,/sigAlgName/);
  assert.match(shifted.gaplist.text,/第1引数の署名方式/);
  const call=api+'(sigAlgName);';
  const owner=schemeGapReport(call,[[api,1,'unsupported']],{snippets:[
    {path:'Example.java',line:184,first:183,lines:['[masked-content] getSignature(String sigAlgName) {',call]}
  ]});
  assert.match(owner.gaplist.text,/sigAlgName.*代入元/);
  assert.doesNotMatch(owner.gaplist.text,/getSignature/);
});

test('unverified locations keep their explanations and excerpts without a separate Java trace',()=>{
  const api={path:'Example.java',line:184,column:8,byte_start:708};
  const site=line=>({path:'Example.java',line,column:1});
  const hints={items:[
    {site:site(2),algorithm:'PS256'},
    ...[5,5].map(line=>({site:site(line),algorithm:'PS256',compare:api})),
    {site:site(8),algorithm:'PS256',compare:{...api,byte_start:700}}
  ],excerpts:[{...site(5),first:5,lines:['key.setAlgorithm(***)']}]};
  const ui=schemeGapReport('return Signature.getInstance(alg);',[['Signature.getInstance',8,'unsupported']],{hints});
  assert.doesNotMatch(ui.catalog.text,/呼び出し元と分岐/);
  ui.search.value='PS256';ui.search.oninput();
  assert.match(ui.unlinkedTitle.text,/関連が未確認の箇所 · 3/);
  const [branch,lead,other]=ui.clues.children;
  for(const row of [branch,lead,other]){row.open=true;row.ontoggle();}
  assert.match(branch.text,/引数.*抜粋はありません/);
  assert.equal(other.querySelectorAll('button').length,0);
  assert.match(lead.text,/Example.java:5.*読み出す.*setAlgorithm.*比較/);
  lead.querySelector('button').click();
  assert.match(ui.proof.text,/Example.java:184/);
  assert.doesNotMatch(ui.proof.text,/呼び出し元と引数の値|戻り値候補|変換後の候補/);
  ui.language.change('en');
  assert.match(ui.unlinkedTitle.text,/no verified link/);
  assert.doesNotMatch(ui.proof.text,/Callers and argument values|Switch branch/);
});

test('graph distinguishes exclusions from failures even for a completed selection',()=>{
  for(const status of ['complete_within_scope','partial']) {
    const {ui}=graphReport('',{},false,()=>({coverage:{status,excluded_enumerated_files:2,read_failed_files:status==='partial'?1:0}}));
    assert.match(ui.scopeNotice.text,/除外 2/);
    assert.equal(ui.scopeNotice.text.includes('読取失敗 1'),status==='partial');
    ui.language.change('en');
    assert.match(ui.scopeNotice.text,/Excluded 2/);
  }
});

test('dynamic API candidates retain evidence without default traversal or argument advice',async ()=>{
  for (const [path,label,why] of [['x.c','EVP_sha256',/マクロ/],['x.php','hash',/名前空間/]]) {
    const {ui}=graphReport('',{},false,(nodes,edges,site)=>{
      const call=site(path,3);
      nodes.splice(0,nodes.length,{id:0,point:{kind:'function',label:'run',site:site(path,2)}},
        {id:1,point:{kind:'api',label,site:call}});
      edges.splice(0,edges.length,{from:0,to:1,kind:'calls',evidence:[call]});
      return {stops:[{site:call,reason:'dynamic'}]};
    });
    assert.match(ui.catalog.text,/参照候補・未確認/);
    assert.match(ui.families.text,/参照先・条件が未確認/);
    assert.doesNotMatch(ui.families.text,/方式不明/);
    ui.families.querySelector('button').click();
    ui.families.querySelector('.download').click();
    assert.match(await ui.csv.text(),/参照先・条件が未確認.*参照候補・未確認/);
    ui.catalog.querySelectorAll('button').find(b=>b.text.includes(label)).click();
    assert.equal(ui.links.children.length,0);
    assert.match(ui.answer.text,/参照候補/);
    assert.match(ui.proof.text,why);
    assert.doesNotMatch(ui.proof.text,/第1引数|暗号方式の追加/);
    ui.language.change('en');
    assert.match(ui.proof.text,/macro|namespace/);
    assert.doesNotMatch(ui.proof.text,/first argument/);
    assert.equal(ui.links.children.length,0);
  }
});

test('multiple possible targets at one site stay outside the traversal',()=>{
  const {ui}=graphReport('',{},false,(nodes,edges,site)=>{
    const call=site('a.cpp',6);
    for(const label of ['EVP_sha256','EVP_sha384']) {
      const id=nodes.length;
      nodes.push({id,point:{kind:'api',label,site:call}});
      edges.push({from:0,to:id,kind:'calls',evidence:[call]});
    }
    return {stops:[{site:call,reason:'dynamic'}]};
  });
  assert.match(ui.tree.text,/issue/);
  assert.doesNotMatch(ui.tree.text,/EVP_sha/);
  ui.search.value='EVP_sha384';
  ui.search.oninput();
  ui.hits.children[0].click();
  assert.doesNotMatch(ui.tree.text,/issue/);
  assert.match(ui.gaps.text,/マクロ/);
});
