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
  matches(selector) { return selector.split(',').some(s=>{s=s.trim();return s.startsWith('.')?this.attrs.class===s.slice(1):s.startsWith('[')?Object.hasOwn(this.attrs,s.slice(1,-1)):this.tagName.toLowerCase()===s;}); }
  querySelectorAll(selector) { return this.children.flatMap(c=>[...(c.matches(selector)?[c]:[]),...c.querySelectorAll(selector)]); }
  querySelector(selector) { return this.querySelectorAll(selector)[0]||null; }
  closest(selector) { for(let p=this;p;p=p.parentElement)if(p.matches(selector))return p;return null; }
  contains(child){for(let p=child;p;p=p.parentElement)if(p===this)return true;return false;}
  addEventListener(type,listener){this.listeners[type]=listener;}
  focus(){this.focused=true;}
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
    rule.append(list);root.append(rule);rules.push(rule);
  }
  const location={hash:''},window={isSecureContext:options.secure !== false,getSelection:()=>selection,listeners:{},addEventListener(k,f){this.listeners[k]=f;}};
  const selection={ranges:[],removeAllRanges(){this.ranges=[];},addRange(range){this.ranges.push(range);}};
  const document={createElement:tag=>new Element(tag),addEventListener(){},documentElement:{lang:'en'},querySelector:s=>root.matches(s)?root:root.querySelector(s),getElementById:id=>[root,...root.querySelectorAll('details')].find(e=>e.attrs.id===id)};
  vm.runInNewContext(fs.readFileSync(path.join(__dirname,'../crates/pqc_scan_report/src/compact.js'),'utf8'),{document,window,location,navigator:{clipboard:options.clipboard}});
  const click=key=>root.listeners.click({target:root.querySelector(`[data-${key}]`)});
  const input=()=>controls.listeners.input();
  return {root,controls,rules,click,input,location,window,document,selection,
    copyFixture() {
      const example=new Element('div',{class:'reference-example'});
      const before=new Element('code');before.textContent='BEFORE_DO_NOT_COPY';
      const after=new Element('pre',{'data-reference-after':'',id:'after-code'});after.id='after-code';
      const code=new Element('code');code.textContent='complete after\nsecond line < > &\n';after.append(code);
      const button=new Element('button',{'data-copy-after':'after-code'});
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
