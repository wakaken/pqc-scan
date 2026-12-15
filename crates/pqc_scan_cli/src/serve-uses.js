// The browser edits declarations. Rust owns binding, counts and all decisions.
(() => {
  const $ = (id) => document.getElementById(id);
  const params = new URLSearchParams(location.search);
  const job = params.get("job");
  let en = params.get("lang") === "en";
  let page = 0, listing, revision = 0, original, preview;
  const selected = new Map(), urls = [];
  const t = (ja, english) => en ? english : ja;
  const fields = [
    ["system","システム|System"],["environment","環境|Environment"],["configuration","構成|Configuration"],
    ["party","実施者|Party"],["operation","業務処理|Operation"],["role","役割|Role"],
    ["peer","相手（任意）|Peer (optional)"],["caller","呼び出し元（例 send.rs:42）|Caller (send.rs:42)"],
    ["site","修正箇所（例 sign.rs:10）|Change site (sign.rs:10)"]
  ];
  for (const [id, title] of fields) {
    const label = document.createElement("label"), span = document.createElement("span");
    span.dataset.label = title;
    const input = document.createElement(id === "role" ? "select" : "input");
    input.id = id;
    if (id === "role") for (const r of ["sign","verify","verify_archive","establish","encrypt"]) input.add(new Option(r,r));
    label.append(span,input); $("fields").append(label);
  }
  function message(s,error=false) {
    $("message").textContent=s; $("message").className=error?"error":"";
  }
  function invalidate() {
    revision++; preview=null; $("evaluate").disabled=true;
    $("result").replaceChildren(); $("files").replaceChildren();
    urls.splice(0).forEach(url=>URL.revokeObjectURL(url)); message("");
  }
  function localize() {
    document.documentElement.lang=en?"en":"ja";
    for (const el of document.querySelectorAll("[data-label]")) el.textContent=el.dataset.label.split("|")[Number(en)];
    $("lang").textContent=t("English","日本語");
    if (listing) show();
  }
  let diagnosticPage=0;
  function showDiagnostics() {
    const {coverage:c, diagnostics:entries}=listing;
    const total=entries.length, start=10*diagnosticPage;
    $("info").textContent=[
      t("検査範囲 ","Inspection ")+c.status,
      listing.total+t(" 件の観測"," observations"),
      t("読取失敗 ","Read failures ")+(c.read_failed_files??"—"),
      t("解析失敗 ","Analysis failures ")+(c.analysis_failed_files??"—"),
      t("診断 ","Diagnostics ")+total, listing.input.sha256
    ].join(" · ");
    $("scopeInfo").textContent=[
      t("対象ファイル ","Selected files ")+(c.selected_files??"—"),
      t("除外 ","Excluded ")+(c.excluded_enumerated_files??"—"),
      t("ファイル上限（バイト） ","File limit (bytes) ")+(listing.inspection?.max_file_size_bytes??"—"),
      t("Markdown 除外 ","Markdown excluded ")+(listing.inspection?.markdown_excluded??"—"),
      t("Git 無視設定 ","Git ignore ")+(listing.inspection?.git_ignore??"—")
    ].join(" · ");
    $("diagNav").hidden=total<=10;
    $("diagBack").disabled=!start;
    $("diagMore").disabled=start+10>=total;
    $("diagPage").textContent=(diagnosticPage+1)+" / "+Math.max(1,Math.ceil(total/10));
    $("diagnostics").textContent=entries.slice(start,start+10)
      .map((entry,i)=>[start+i+1,entry.code||"—",entry.file].join(" ")).join("\n");
  }
  $("diagMore").onclick=()=>{diagnosticPage++;showDiagnostics();};
  $("diagBack").onclick=()=>{diagnosticPage--;showDiagnostics();};
  function show() {
    showDiagnostics();
    $("items").replaceChildren();
    for (const o of listing.observations) {
      for (const f of o.findings.length?o.findings:[undefined]) {
        const label=document.createElement("label"), box=document.createElement("input");
        const key=o.observation+"/"+(f||"");
        box.type="checkbox"; box.checked=selected.has(key);
        box.onchange=()=>box.checked?selected.set(key,{observation:o.observation,finding:f}):selected.delete(key);
        label.append(box,[o.rule||"—",o.path||"—",o.line||"—",t("観測 ","Observation ")+o.observation, ...(f?[t("検出 ","Finding ")+f]:[])].join(" · "));
        $("items").append(label);
      }
    }
    $("back").disabled=!page; $("more").disabled=(page+1)*20>=listing.total;
    $("page").textContent=(page+1)+" / "+Math.max(1,Math.ceil(listing.total/20));
  }
  async function load(n) {
    if (!/^[0-9]+$/.test(job)) throw Error("invalid_job");
    $("back").disabled=true; $("more").disabled=true;
    const res=await fetch("api/migration/use-evidence?job="+job+"&page="+n+"&limit=20");
    const data=await res.json();
    if(!res.ok) throw Error(data.error);
    if(!listing){
      for(const key of ["load","editor","asof","add","record","preview"]) $(key).disabled=false;
      $("editor").value=JSON.stringify({format:"pqc-scan.migration-uses",version:1,input:data.input,scopes:[],uses:[],locations:[],evidence:[],links:[],records:[]},null,2);
      const now=new Date().toISOString().replace(/\.\d+Z$/,"Z");
      $("asof").value=now<data.as_of?data.as_of:now;
    } else if(listing.input.sha256!==data.input.sha256) throw Error("input_binding_mismatch");
    diagnosticPage=0; listing=data; page=n; show();
  }
  const reportError=err=>message(t("入力を確認してください。","Check the input. ")+(/^[a-z_]+$/.test(err.message)?err.message:"invalid_input"),true);
  $("lang").onclick=()=>{en=!en;invalidate();localize();};
  $("back").onclick=()=>load(page-1).catch(err=>{show();reportError(err);});
  $("more").onclick=()=>load(page+1).catch(err=>{show();reportError(err);});
  const mib=1024*1024;
  $("load").onchange=async()=>{
    invalidate(); const seq=revision;
    if(!listing)return;
    original=null; $("editor").value="";selected.clear();show();
    try {
      const file=$("load").files[0];
      if (!file) return;
      if(file.size>mib) throw Error("resource_limit");
      const raw=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(await file.arrayBuffer());
      if(seq!==revision)return;
      $("editor").value=raw; original=file; selected.clear();show();
    } catch(err){if(seq===revision)reportError(err);}
  };
  $("editor").oninput=()=>{original=null;$("load").value="";invalidate();};
  for(const key of ["asof","previous","inventory","context"]) $(key).oninput=invalidate;
  function register(doc) {
    const val=k=>$(k).value.trim();
    const insert=(arr,obj,prefix)=>{
      const existing=arr.find(row=>Object.keys(obj).every(k=>row[k]===obj[k]));
      if(existing)return existing.id;
      let n=arr.length+1;
      while(arr.some(row=>row.id===prefix+n)) n++;
      arr.push({id:prefix+n,...obj}); return prefix+n;
    };
    const group=Object.fromEntries(fields.slice(0,4).map(([k])=>[k,val(k)]));
    if(!Object.values(group).every(Boolean)||!val("operation")) throw Error("missing_fields");
    const scope=insert(doc.scopes,group,"s");
    const uid=insert(doc.uses,{scope,operation:val("operation"),role:val("role"),peer:val("peer")||undefined},"u");
    const location=k=>{
      if(!val(k))return;
      const match=/^([^:]+):([1-9][0-9]*)$/.exec(val(k));
      if(!match)throw Error("invalid_location");
      return insert(doc.locations,{path:match[1],line:Number(match[2])},"l");
    };
    if(!selected.size&&(val("caller")||val("site")))throw Error("select_evidence");
    if(selected.size>4096)throw Error("resource_limit");
    if(selected.size)doc.links.push({use:uid,caller:location("caller"),site:location("site"),
      evidence:Array.from(selected.values(),v=>insert(doc.evidence,v,"e"))});
    $("uid").value=uid;
    return JSON.stringify(doc,null,2);
  }
  function download(name,blob) {
    const link=document.createElement("a");
    link.href=URL.createObjectURL(blob); urls.push(link.href);
    link.download=name;link.textContent=name;$("files").append(link);
  }
  async function request(format, draft=original||new Blob([$("editor").value])) {
    const parts=[draft,...["context","previous","inventory"].map(id=>$(id).files[0]||new Blob())];
    if(parts.some((p,i)=>p.size>[mib,mib,16*mib,32*mib][i])) throw Error("resource_limit");
    if(parts.slice(1).some((p,i)=>$(["context","previous","inventory"][i]).files.length&&!p.size))throw Error("invalid_input");
    if(!listing)throw Error("invalid_job");
    const res=await fetch("api/migration/use-report?job="+job,{method:"POST",headers:{
      "Content-Type":"application/octet-stream","X-Pqc-Job":job,"X-Pqc-Input":listing.input.sha256,
      "X-Pqc-Lengths":parts.map(p=>p.size).join(","),"X-Pqc-As-Of":$("asof").value,
      "X-Pqc-Language":en?"en":"ja","X-Pqc-Format":format
    },body:new Blob(parts)});
    if(!res.ok)throw Error((await res.json()).error);
    return res.blob();
  }
  function record(doc) {
    const row={kind:"usage",id:$("rid").value.trim(),use:$("uid").value.trim(),value:$("usage").value};
    for(const key of ["source","actor","reference","asserted_at","valid_until"]) {
      if($(key).value.trim())row[key]=$(key).value.trim();
    }
    (doc.records??=[]).push(row);
    return JSON.stringify(doc,null,2);
  }
  $("add").onclick=()=>append(register);
  $("record").onclick=()=>append(record);
  async function append(edit){
    invalidate();const seq=revision;
    try{
      await request("json"); // Validate the raw bytes before JS can discard duplicate keys.
      if(seq!==revision)return;
      const draft=edit(JSON.parse($("editor").value));
      await request("json",new Blob([draft]));
      if(seq!==revision)return;
      $("editor").value=draft;original=null;selected.clear();show();
      message(t("入力に追加しました。プレビューで確認してください。","Added. Preview to check the entry."));
    }catch(e){if(seq===revision)reportError(e);}
  };
  async function run(save) {
    if(save&&!preview)return;
    if(!save)invalidate();
    const seq=revision;
    $("evaluate").disabled=true;
    try{
      message(t("照合中…","Checking…"));
      if(!save){
        const blob=await request("bundle");
        let html=blob, json, md;
        if(blob.type==="application/octet-stream"){
          const header=new DataView(await blob.slice(0,8).arrayBuffer());
          const endJson=8+header.getUint32(0),endMd=endJson+header.getUint32(4);
          if(endJson<=8||endMd<=endJson||endMd>=blob.size)throw Error("invalid_response");
          json=blob.slice(8,endJson,"application/json");
          md=blob.slice(endJson,endMd,"text/markdown");
          html=blob.slice(endMd,blob.size,"text/html");
        }
        const view=new DOMParser().parseFromString(await html.text(),"text/html").querySelector("main");
        if(seq!==revision)return;
        if(!view)throw Error("invalid_response");
        $("result").replaceChildren(view);
        preview={html,json,md};
      }else{
        const {html,json:cachedJson,md:cachedMd}=preview;
        const json=cachedJson||await request("json");
        if(seq!==revision)return;
        const md=cachedMd||await request("md");
        const data=JSON.parse(await json.text());
        if(seq!==revision)return;
        $("files").replaceChildren();
        urls.splice(0).forEach(url=>URL.revokeObjectURL(url));
        download("migration.uses.v"+data.basis.input_version+".json",original||new Blob([$("editor").value],{type:"application/json"}));
        download("migration.use-assessment.v1.json",json);
        download("migration.use-assessment.html",html);
        download("migration.use-assessment.md",md);
      }
      $("evaluate").disabled=false;
      message(save?t("必要なファイルを保存してください。","Save the files below."):t("プレビューを確認し、評価・保存に進んでください。","Review the preview, then evaluate and export."));
    }catch(e){if(seq===revision)reportError(e);}
  }
  $("preview").onclick=()=>run(false);$("evaluate").onclick=()=>run(true);
  for (const el of document.querySelectorAll("#fields input,#fields select,details input,details select,#items")) el.addEventListener("input",invalidate);
  localize();load(0).catch(reportError);
})();
