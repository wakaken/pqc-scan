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
