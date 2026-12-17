(() => {
  'use strict';
  const $ = (id) => document.getElementById(id);
  const t = (en, ja) => (document.documentElement.lang === 'ja' ? ja : en);
  const data = JSON.parse($('data').textContent);
  const nodes = data.nodes.map((n) => n.point);
  const html = document.documentElement;
  const fallback = html.lang;
  const requested = new URLSearchParams(window.location.search).get('lang');
  html.lang = ['en', 'ja'].includes(requested) ? requested : fallback;
  $('language').value = html.lang;
  $('theme').value = html.dataset.theme || 'light';
  const scanReport = $('scanReport');
  const target = scanReport && /^#edge-(\d{1,5})-finding-(\d{1,10})$/.exec(window.location.hash);
  const linked = target && data.edges[Number(target[1])];
  function updateReportLink() {
    if (!scanReport) return;
    scanReport.textContent = t('← Scan report', '← スキャンレポートへ');
    // The URL can select only a numeric occurrence in the sibling report.
    const sibling = scanReport.getAttribute('href').split(/[?#]/)[0];
    scanReport.setAttribute('href', sibling + '?lang=' + html.lang + '&theme=' + $('theme').value +
      (linked ? '#finding-' + target[2] : ''));
  }
  function remember() {
    updateReportLink();
    try {
      const url = new URL(window.location.href);
      url.searchParams.set('theme', $('theme').value);
      url.searchParams.set('lang', html.lang);
      history.replaceState(null, '', url);
    } catch {
      /* A local export may have no writable history. */
    }
  }
  $('theme').onchange = () => {
    html.dataset.theme = $('theme').value;
    try {
      localStorage.setItem('pqc-scan-theme', $('theme').value);
    } catch {
      /* Optional. */
    }
    remember();
  };
  function labelsForLanguage() {
    const labels = {
      title: t('PQC migration impact graph', 'PQC移行影響グラフ'),
      languageLabel: t('Language', '言語'),
      themeLabel: t('Theme', '表示'),
      dark: t('Dark', 'ダーク'),
      light: t('Light', 'ライト'),
      prefs: t('Display', '表示設定'),
      both: t('Both directions', '両方向'),
      incoming: t('Callers only', '呼び出し元だけ'),
      outgoing: t('Dependencies only', '依存先だけ'),
      pathTitle: t('Dependency path', '依存経路'),

      close: t('Close', '閉じる'),
      back: t('← Back', '← 戻る'),
      fileLabel: t('File', 'ファイル'),
      reasonLabel: t('Reason', '調査が止まった理由'),
      pathLabel: t('Only locations on the displayed paths', '表示中の経路と位置が一致するものだけ')
    };
    for (const [id, label] of Object.entries(labels)) $(id).textContent = label;
    $('search').placeholder = t('Search schemes, functions or files', '方式・関数・ファイルを検索');
    $('direction').setAttribute(
      'aria-label',
      t('Direction when the view is limited', '表示上限に達したときの方向')
    );
    $('search').setAttribute('aria-label', $('search').placeholder);
    document.title = labels.title + ' | pqc-scan';
    return {
      kinds: {
        function: t('Implementation', '実装'),
        api: t('Crypto API', '暗号API'),
        setting: t('Setting', '設定元'),
        scheme: t('Scheme', '方式'),
        library: t('Library', 'ライブラリ'),
        use: t('Business use', '業務利用')
      },
      reasons: {
        dynamic: t('The call target may depend on runtime values.', '静的解析では呼び出し先を特定できませんでした。'),
        ambiguous: t(
          'A unique, unchanged reference could not be established.',
          '参照先が一つで、途中で変わらないことを確認できませんでした。'
        ),
        unsupported: t(
          'The syntax or options could not be resolved.',
          '構文または設定を解析できませんでした。'
        ),
        limit: t('Analysis stopped at a limit.', '解析上限に達しました。'),
        unavailable: t(
          'The definition could not be identified in the selected files.',
          '検査範囲内で定義を特定できませんでした。'
        ),
        unbound: t(
          'The declaration could not be linked to an implementation.',
          '申告に対応する実装を特定できませんでした。'
        )
      },
      status: {
        active: t('Confirmed', '確認済み'),
        unknown: t('Unconfirmed', '未確認'),
        unused: t('Confirmed unused', '不使用確認済み'),
        conflict: t('Conflicting records', '申告が競合')
      },
      answers: {
        active: t('In use', '利用中'),
        unused: t('Unused', '不使用'),
        planned: t('Planned', '利用予定'),
        test_only: t('Test only', 'テストのみ'),
        unknown: t('Unknown', '不明')
      },
      validity: {
        active: t('Valid', '有効'),
        expired: t('Expired', '期限切れ'),
        future: t('After assessment date', '基準日時より後'),
        validity_unknown: t('Validity unknown', '有効期間不明')
      },
      roles: {
        sign: t('Signing', '署名'),
        verify: t('Verification', '検証'),
        verify_archive: t('Archive verification', '保存済み署名の検証'),
        establish: t('Key establishment', '鍵確立'),
        encrypt: t('Encryption', '暗号化')
      },
      origins: {
        operations: t('Operations', '運用記録'),
        owner: t('Owner', '担当者'),
        review: t('Review', 'レビュー'),
        policy: t('Policy', '方針'),
        supplier: t('Supplier', '提供元'),
        test: t('Test', 'テスト')
      }
    };
  }
  let copy;
  function add(parent, tag, text, cls) {
    const el = document.createElement(tag);
    if (cls) el.className = cls;
    el.textContent = text;
    parent.append(el);
    return el;
  }
  const where = (s) => (s ? s.path + ':' + s.line + ':' + s.column : '');
  const usage = new Map((data.assessment?.uses || []).map((u) => [u.node, u]));
  const scopes = new Map((data.assessment?.scopes || []).map((s) => [s.id, s]));
  const useByPoint = new Map([...usage].map(([id, u]) => [nodes[id], u]));
  const caption = (p) => {
    if (p.kind === 'use') {
      const u = useByPoint.get(p);
      const role = copy.roles[u.role];
      const callers = new Set(u.links.map((l) => l.target));
      if (callers.size !== 1 || u.links[0].target == null) return role;
      const caller = caption(nodes[u.links[0].target]);
      return t(role + ' · ' + caller, caller + ' の' + role);
    }
    if (p.label === '<module>') return t('Module scope', 'モジュール直下');
    if (p.label === '…') return t('Anonymous or hidden name', '無名または名称非表示');
    return p.label;
  };
  const isReference = p => /^(openssl_|OpenSSL::|sodium_crypto_|hash_hmac$|crypto\.subtle\.)/.test(p.label);
  const apiSiteLabel = p => isReference(p) ? t('Reference ', '参照位置 ') : t('Import ', '取り込み位置 ');
  const location = p => (p.kind === 'api' ? apiSiteLabel(p) : '') + where(p.site);
  const name = (p) => [caption(p), location(p)].filter(Boolean).join('  ·  ');
  function environment(u) {
    const env = scopes.get(u.scope)?.environment;
    if (env === 'prod' || env === 'production') return t('Production', '本番');
    return env || t('Environment unknown', '環境不明');
  }

  const atLine = (site) => site.path + ':' + site.line;
  const snippets = new Map((data.snippets || []).map((s) => [atLine(s), s]));
  function showSource(panel, site, label) {
    const snippet = snippets.get(atLine(site));
    if (!snippet) {
      const row = add(panel, 'p', label);
      add(row, 'span', where(site), 'location');
      add(row, 'small', t('Source excerpt unavailable.', 'ソースの抜粋はありません。'));
      return;
    }
    const block = add(panel, 'div', '', 'snippet');
    const header = add(block, 'div', '', 'snippet-head');
    add(header, 'span', label);
    add(header, 'span', where(site), 'location');
    add(header, 'span', t('Source (redacted)', '実ソース（保護処理済み）'), 'protected');
    const code = add(block, 'code', '');
    snippet.lines.forEach((text, i) => {
      const number = snippet.first + i;
      const current = number === site.line;
      const line = add(code, 'span', '', current ? 'line hl' : 'line');
      if (current) line.setAttribute('aria-current', 'location');
      add(line, 'span', String(number), 'ln');
      add(line, 'span', text, 'tx');
    });
  }

  function describeUse(panel, u, edge = null) {
    const status = u.confirmation;
    const context = add(panel, 'div', '', 'context');
    add(context, 'strong', environment(u) + ' · ' + copy.status[status], 'status ' + status);
    add(context, 'span', t('Counterparty: ', '相手先　') + (u.peer || t('Unknown', '不明')));
    for (const r of data.assessment.records) {
      if (r.use !== u.id) continue;
      add(
        context,
        'span',
        [copy.origins[r.source], copy.answers[r.value], copy.validity[r.status]].join(' · ')
      );
    }
    if (status === 'unknown')
      add(
        panel,
        'p',
        t(
          'Check with the owner whether this operation is in use.',
          'この処理を実際に使っているか、業務担当者に確認してください。'
        )
      );
    if (status === 'conflict')
      add(
        panel,
        'p',
        t(
          'Records disagree. Check which one applies with the owner.',
          '利用状況の記録が一致しません。どの記録が該当するか、業務担当者に確認してください。'
        )
      );

    for (const l of u.links) {
      const line = l.caller && atLine(l.caller);
      if (edge && (l.target !== edge.to || line !== atLine(edge.evidence[0]))) continue;
      // A declaration identifies a caller line, not a particular callee.
      // Only summarize a unique call on that line, never infer one from the edit site.
      const calls = callsByLine.get(l.target)?.get(line);
      const link = add(panel, 'div', '', 'use-link');
      if (calls?.length === 1 && !stoppedLines.has(line))
        showSource(link, calls[0].evidence[0], t('Call', '呼び出し'));
      else if (l.caller) add(link, 'p', t('Declared caller · ', '申告された呼び出し元　') + line);
      if (l.target == null) add(link, 'small', copy.reasons.unbound, 'warning-note');
      if (l.site) add(link, 'p', t('Declared change site · ', '申告された修正箇所　') + atLine(l.site));
    }
  }
  // A function can contain independent calls. Attach specifications only
  // to their actual owner, never to a nearby API or another caller.
  const specifications = new Map();
  const callsByLine = new Map();
  for (const e of data.edges) {
    if (e.kind === 'calls' && usage.size) {
      const key = atLine(e.evidence[0]);
      if (!callsByLine.has(e.from)) callsByLine.set(e.from, new Map());
      const lines = callsByLine.get(e.from);
      if (!lines.has(key)) lines.set(key, []);
      lines.get(key).push(e);
    }
    if (e.kind !== 'specifies') continue;
    if (!specifications.has(e.from)) specifications.set(e.from, []);
    specifications.get(e.from).push(e);
  }
  function explain(e) {
    const a = caption(nodes[e.from]),
      b = caption(nodes[e.to]);
    switch (e.kind) {
      case 'calls':
        if (candidates.has(e)) return t('Possible reference to ' + b + ' in ' + a + '.', a + ' に ' + b + ' の参照候補があります。');
        return t(a + ' calls ' + b + '.', a + ' が ' + b + ' を呼び出します。');
      case 'reads':
        return t(a + ' reads ' + b + '.', a + ' が設定 ' + b + ' を参照します。');
      case 'specifies':
        return t(a + ' specifies ' + b + '.', a + ' で ' + b + ' を指定しています。');
      case 'imports':
        return t(a + ' comes from ' + b + '.', a + ' の取り込み元は ' + b + ' です。');
      case 'declared':
        return t(a + ' · Declared use', a + '（業務申告）');
    }
  }
  const fileIssue = ({ site, reason }) => reason !== 'unbound' && site?.byte_start === null && site.line === 1 && site.column === 1;
  // Only stops at the call token can explain a scheme gap. Keep file-level
  // stops and unbound declarations in the scan list, never on an API.
  const siteKey = site => JSON.stringify([where(site), site?.byte_start ?? null]);
  const callSites = new Map(), gapReasons = new Map(), stopsAt = new Map();
  const stoppedLines = new Set();
  const apiCall = e => e.kind === 'calls' && nodes[e.to].kind === 'api';
  data.edges.forEach((e, index) => {
    if (!apiCall(e)) return;
    const key = siteKey(e.evidence[0]);
    callSites.set(key, callSites.has(key) ? null : index);
  });
  for (const stop of data.stops) {
    if (!stop.site) continue;
    stoppedLines.add(atLine(stop.site));
    if (stop.reason === 'unbound' || fileIssue(stop)) continue;
    const key = siteKey(stop.site);
    if (!stopsAt.has(key)) stopsAt.set(key, new Set());
    stopsAt.get(key).add(stop.reason);
    const index = callSites.get(key);
    if (index != null) gapReasons.set(index,stopsAt.get(key));
  }

  // A dynamic stop at the call token preserves a source candidate. It
  // never participates in the default forward or reverse dependency walk.
  const candidates = new Set();
  const candidateNodes = new Map();
  for (const [index, edge] of data.edges.entries()) {
    if (!apiCall(edge)) continue;
    const reasons = stopsAt.get(siteKey(edge.evidence[0]));
    if (!reasons?.has('dynamic') || !/\.(?:php|phtml|c|cc|cpp|cxx|h|hh|hpp|hxx)$/i.test(edge.evidence[0].path)) continue;
    gapReasons.set(index, reasons);
    candidates.add(edge);
    for (const id of [edge.from, edge.to]) {
      if (!candidateNodes.has(id)) candidateNodes.set(id, []);
      candidateNodes.get(id).push(index);
    }
  }
  const adjacency = [new Map(), new Map()];
  data.edges.forEach((e, i) => {
    if (candidates.has(e)) return;
    [e.from, e.to].forEach((id, d) => {
      if (!adjacency[d].has(id)) adjacency[d].set(id, []);
      adjacency[d].get(id).push(i);
    });
  });

  function selectorFor(api) {
    switch (api) {
      case 'jwt.sign': return t('the algorithm option in the third argument', '第3引数の algorithm 設定');
      case 'jwt.verify': return t('the algorithms list in the verification options', '検証オプションの algorithms 一覧');
      case 'jwt.encode': return t('the algorithm argument', 'algorithm 引数');
      case 'jwt.decode': return t('the algorithms argument', 'algorithms 引数');
      case 'JWT.decode': return t('the verification options in the fourth argument', '第4引数の検証オプション');
      case 'EVP_PKEY_keygen_init': case 'EVP_PKEY_keygen':
        return t('the creation of the key generation context', '鍵生成コンテキストの作成箇所');
      case 'RSA.SignData': case 'RSA.VerifyData':
        return t('the hash and padding arguments for this overload', '該当するオーバーロードのハッシュとパディングの引数');
      case 'EVP_DigestInit_ex': case 'EVP_EncryptInit_ex': case 'EVP_DecryptInit_ex':
        return t('the second argument and any previous context initialization', '第2引数と、それ以前のコンテキストの初期化箇所');
      case 'EVP_MD_fetch': case 'EVP_CIPHER_fetch':
        return t('the algorithm name in the second argument', '第2引数の方式名');
      case 'rsa.VerifyPKCS1v15': case 'rsa.VerifyPSS':
        return t('the hash in the second argument', '第2引数のハッシュ指定');
      case 'rsa.SignPKCS1v15': case 'rsa.SignPSS':
      case 'EVP_DigestSignInit': case 'EVP_DigestVerifyInit':
      case 'EVP_DigestSignInit_ex': case 'EVP_DigestVerifyInit_ex':
        return t('the digest in the third argument', '第3引数のハッシュ指定');
      case 'JWT.encode': case 'crypto.subtle.importKey':
        return t('the algorithm in the third argument', '第3引数の方式指定');
      case 'crypto.subtle.wrapKey': case 'crypto.subtle.unwrapKey':
        return t('the wrapping algorithm in the fourth argument', '第4引数のラップ処理の方式指定');
      case 'openssl_sign': case 'openssl_verify':
        return t('the fourth argument or the default if omitted', '第4引数（省略時は既定値）');
      case 'Signature.getInstance': case 'SecurityUtils.getSignature':
        return t('the signature algorithm in the first argument', '第1引数の署名方式');
      case 'Cipher.getInstance':
        return t('the transformation in the first argument', '第1引数の暗号方式・モード・パディング');
      default: return t('the algorithm in the first argument', '第1引数の方式指定');
    }
  }

  // Protected excerpts are presentation hints, never inputs to resolution.
  // Anchor to the exact column and recognise only complete, narrow forms.
  // Never copy free-form arguments, configuration keys or string contents.
  function selectorHint(edge, api) {
    const site = edge.evidence[0], snippet = snippets.get(atLine(site));
    if (!snippet || !/^(?:\w+\.getInstance|SecurityUtils\.getSignature|crypto\.subtle\.(?:sign|verify|generateKey|deriveKey|deriveBits|encrypt|decrypt|digest)|crypto\.create(?:Hash|Hmac|Sign|Verify)|OpenSSL::(?:Digest\.new|HMAC\.digest)|hash_hmac)$/.test(api)) return;
    const line = snippet.lines[site.line - snippet.first];
    if (!line) return;
    // Redaction before a token can shift another call into its original column.
    const chars = Array.from(line);
    if (/\[masked-|\*\*\*/.test(chars.slice(0, site.column - 1).join(''))) return;
    const call = chars.slice(site.column - 1).join('');
    if (!call.startsWith(api)) return;
    const arg = /^\s*\(\s*(.*)$/.exec(call.slice(api.length))?.[1];
    if (!arg) return;
    const owner = nodes[edge.from];
    const names = /^(?:algorithm|algo|alg|sigAlgName|keyAlgorithm|jcaAlgorithmName|javaAlgorithm|digest|subtleAlg|subtleDigest|algorithmName|signatureAlgorithm|cipherName|hashAlgorithm)$/;
    const simple = /^(\w+)\s*[,)]/.exec(arg);
    const mapped = /^(?:\w+\.)*\w+\(\s*(\w+)\s*\)\s*[,)]/.exec(arg);
    const name = (simple || mapped)?.[1];
    if (name && names.test(name)) {
      const declaration = owner.site;
      const prev = snippet.lines[site.line - snippet.first - 1];
      const parameter = site.path.endsWith('.java') && declaration?.path === site.path &&
        declaration.line === site.line - 1 && prev && !/\[masked-|\*\*\*/.test(prev) &&
        Array.from(prev).slice(declaration.column - 1).join('').startsWith(owner.label+'(') &&
        new RegExp('^\\(\\s*String\\s+'+name+'\\s*\\)').test(
          Array.from(prev).slice(declaration.column - 1 + owner.label.length).join('')
        );
      const reason = mapped
        ? t('The first argument is the result of a call with '+name+'. Its return value is unresolved.',
            '方式は '+name+' を渡した関数の戻り値で決まります。この値を特定できませんでした。')
        : t('The first argument is '+name+'. Its value at this call is unknown.',
            '第1引数の '+name+' が、この呼び出しでどの値になるか特定できませんでした。');
      const check = parameter
        ? t('Check what callers pass as '+name+' to '+owner.label+' (line '+declaration.line+').',
            owner.label+'（'+declaration.line+'行目）の呼び出し元で、'+name+' に渡す値を確認してください。')
        : t('Trace assignments to '+name+' and the values supplied by callers.',
            name+' の代入元と、呼び出し元から渡される値を確認してください。');
      return [reason,check];
    }
    if (/^(?:System\.(?:getProperty|getenv)\(|process\.env\.)/.test(arg)) return [
      t('The first argument reads a setting whose value is unknown.', '第1引数が参照する設定値を特定できませんでした。'),
      t('Check the setting or environment variable in the target environment and its fallback.',
        '対象環境の設定・環境変数と、未設定時に使う既定値を確認してください。')
    ];
    if (/^\w+\s*\?\s*\w+\s*:\s*\w+\s*[,)]/.test(arg)) return [
      t('A condition selects the first argument.', '条件によって第1引数の値が変わります。'),
      t('Check the condition and the scheme on each branch.', '分岐条件と、各分岐で渡す方式を確認してください。')
    ];
    if (/^\w+(?:\.\w+)*\s*\(/.test(arg)) return [
      t('The first argument calls a function. Its result could not be resolved.',
        '第1引数にある関数呼び出しの戻り値を特定できませんでした。'),
      t('Check the function in the first argument, its inputs and return paths.',
        '第1引数で呼び出す関数の定義を開き、入力値と各分岐の戻り値を確認してください。')
    ];
  }

  function diagnosis(index, reason) {
    const edge = data.edges[index], api = nodes[edge.to].label;
    if (candidates.has(edge)) {
      if (/\.(php|phtml)$/i.test(edge.evidence[0].path)) return [
        t('The name may resolve to a function in this namespace.', '同じ名前空間の関数が呼ばれる可能性があります。'),
        t('Check for a local definition before assuming a global function.', 'グローバル関数へのフォールバックが成立するか、同名の関数定義を確認してください。')
      ];
      return [
        t('The call depends on a preprocessor condition.', '呼び出しが有効になるかは条件付きコンパイルの設定によります。'),
        t('Check the build flags and macro definitions.', '対象ビルドのコンパイル条件とマクロ定義を確認してください。')
      ];
    }
    const target = selectorFor(api);
    switch (reason) {
      case 'limit': return [copy.reasons.limit, t('Check '+target+'. Scan a smaller scope that includes its definition.',
        target+'を確認し、定義元を含む範囲に絞って再スキャンしてください。')];
      case 'ambiguous': return [copy.reasons.ambiguous, t('Check declarations, imports and reassignments for '+target+'.',
        target+'に関係する宣言、取り込み先、再代入を確認してください。')];
      case 'unavailable': return [copy.reasons.unavailable, t('Locate the definition for '+target+' and check whether the scan includes it.',
        target+'の定義元を調べ、検査範囲に含まれるか確認してください。')];
      case 'dynamic': return [copy.reasons.dynamic, t('Check the runtime selection and '+target+' for each caller.',
        '呼び出し元ごとに実行時の選択条件と'+target+'を確認してください。')];
      default: return selectorHint(edge, api) || [
        t('The analyzer could not resolve the scheme from this call’s arguments or options.',
          'この呼び出しの引数やオプションからは、静的解析で方式を特定できませんでした。'),
        t('Check '+target+' and where its value is supplied.',target+'と、その値を決めている箇所を確認してください。')
      ];
    }
  }
  function explainGap(panel, index) {
    const api = nodes[data.edges[index].to].label;
    const purpose = reviewLabels().purpose[operation(api)];
    const title = candidates.has(data.edges[index]) ? t('Unconfirmed reference', '参照候補・未確認') : t('Check the scheme','暗号方式の追加確認が必要です');
    add(panel,'b',title+' · '+(purpose ? purpose+' · ' : '')+api);
    for (const reason of gapReasons.get(index)) {
      const [why, check] = diagnosis(index,reason);
      for (const [title,text] of [[t('Reason','理由'),why],[t('Where to check','確認先'),check]]) {
        const row = add(panel,'div','','gap-detail');
        add(row,'strong',title);
        add(row,'span',text);
      }
    }
  }

  let syncGap;
  function pathGaps(shown, warnings) {
    const panel = $('gaps');
    panel.replaceChildren();
    syncGap = undefined;
    const indices = [...shown].filter(i => gapReasons.has(i));
    panel.hidden = !warnings.length && !indices.length;
    for (const warning of warnings) add(panel,'p',warning);
    if (!indices.length) return;
    let selectedGap = indices.includes(selection?.index) ? selection.index : indices[0];
    const actions = add(panel,'div','','gap-actions');
    let select;
    if (indices.length > 1) {
      select = add(actions,'select','');
      select.setAttribute('aria-label',t('Calls to review on this path','この経路で確認する呼び出し'));
      for (const index of indices) {
        const edge = data.edges[index];
        add(select,'option',nodes[edge.to].label+' · '+where(edge.evidence[0])).value = String(index);
      }
      select.value = String(selectedGap);
      select.onchange = () => {
        selectedGap = Number(select.value);
        update();
      };
    }
    const jump = add(actions,'button','');
    jump.onclick = () => showProof(selectedGap,data.edges[selectedGap].from,jump);
    const preview = add(panel,'div','','gap-preview');
    syncGap = () => {
      if (select && indices.includes(selection?.index) && selectedGap !== selection.index) {
        selectedGap = selection.index;
        select.value = String(selectedGap);
        update();
      }
      preview.hidden = selection?.index === selectedGap;
    };
    function update() {
      const site = data.edges[selectedGap].evidence[0];
      const action = candidates.has(data.edges[selectedGap]) ? t('Review possible reference', '参照候補の根拠を見る') : t('Check scheme and evidence','方式の確認先と根拠を見る');
      jump.textContent = action+' · '+where(site);
      preview.replaceChildren();
      explainGap(preview,selectedGap);
      preview.hidden = selection?.index === selectedGap;
    }
    update();
  }

  let selection, returnTo;
  function showProof(index, id, trigger) {
    selection = { index, id };
    syncGap?.();
    returnTo = trigger;
    const root = index == null;
    $('inspector').hidden = false;
    $('proof').replaceChildren();
    document
      .querySelectorAll('[data-edge]')
      .forEach((b) => b.setAttribute('aria-pressed', String(!root && +b.dataset.edge === index)));
    if (root) {
      $('evidenceTitle').textContent = caption(nodes[start]) + t(' · Declared use', '（業務申告）');
      describeUse($('proof'), usage.get(start));
    } else {
      $('evidenceTitle').textContent = explain(data.edges[index]);
      evidenceFor(index);
    }
    if (trigger) {
      $('evidenceTitle').focus({ preventScroll: true });
      $('inspector').scrollIntoView({ block: 'nearest' });
    }
  }
  function evidenceFor(index) {
    const e = data.edges[index],
      panel = $('proof');
    if (e.kind === 'declared') {
      describeUse(panel, usage.get(e.from), e);
      return;
    }
    const source = e.evidence.length === 3 && /\.(java|cs|go)$/.test(e.evidence[0].path)
      ? t('Type or package reference', '型・パッケージの参照位置')
      : t('Import location', '取り込み位置');
    const local = e.kind === 'reads' && where(e.evidence[1]) === where(nodes[e.to].site);
    const positions = {
      reads: [t('Read', '参照'), local ? t('Declaration', '宣言') : source, t('Specified value', '指定値')],
      calls: [t('Call', '呼び出し'), ...(e.evidence.length === 3 ? [source] : []), t('Definition', '定義')],
      specifies: [t('Value', '指定値')],
      imports: [isReference(nodes[e.from]) ? t('Reference', '参照位置') : source]
    };
    const locations = e.evidence.map((site, i) => [positions[e.kind][i], site]);
    if (e.kind === 'reads' && specifications.has(e.to)) {
      // A read is anchored at one literal. Show every value declared by that setting.
      locations.pop();
      for (const spec of specifications.get(e.to)) {
        locations.push([positions.reads[2] + ' · ' + caption(nodes[spec.to]), spec.evidence[0]]);
      }
    }
    const primary =
      e.kind === 'reads' && selection.id === e.to
        ? [t('Setting declaration', '設定の宣言'), nodes[e.to].site]
        : locations[0];
    if (gapReasons.has(index)) explainGap(add(panel,'div','','warning-note'),index);
    showSource(panel, primary[1], primary[0]);
    const details = add(panel, 'div', '', 'sites');
    for (const [label, s] of locations) {
      const displayed = where(s) === where(primary[1]);
      const row = displayed ? panel : add(details, 'p', label);
      if (!displayed) add(row, 'span', where(s), 'location');
      if (apiCall(e)) continue;
      for (const reason of stopsAt.get(siteKey(s)) || []) {
        add(row, 'small', copy.reasons[reason], 'warning-note');
      }
    }
    if (e.kind === 'calls' && nodes[e.to].kind === 'api') {
      if (where(nodes[e.to].site) !== where(e.evidence[0]))
        add(add(details, 'p', isReference(nodes[e.to]) ? t('Reference', '参照位置') : source),
          'span', where(nodes[e.to].site), 'location');
    }
    if (e.kind === 'reads' && !local && selection.id !== e.to) {
      add(
        add(details, 'p', t('Setting declaration', '設定の宣言')),
        'span',
        where(nodes[e.to].site),
        'location'
      );
    }
  }
  function dismiss() {
    $('inspector').hidden = true;
    selection = undefined;
    syncGap?.();
    document.querySelectorAll('[data-edge]').forEach((b) => b.setAttribute('aria-pressed', 'false'));
  }
  $('close').onclick = () => {
    dismiss();
    (returnTo?.isConnected ? returnTo : $('subject')).focus();
  };

  const incoming = (id) => (adjacency[1].get(id) || []).map((i) => data.edges[i]);
  const outgoing = (id) => (adjacency[0].get(id) || []).map((i) => data.edges[i]);
  const fileAt = (s) => (s ? s.path.split('/').pop() + ':' + s.line : '');
  const schemeNames = (id) => [...new Set((specifications.get(id) || []).map((e) => caption(nodes[e.to])))];
  const uniqueSources = (edges) => [...new Set(edges.map((e) => e.from))];
  const displayNames = (ids) => {
    if (ids.length > 3) return t(ids.length + ' implementations', ids.length + 'か所の実装');
    const labels = ids.map((i) => caption(nodes[i]));
    return labels
      .map((label, i) =>
        labels.indexOf(label) !== labels.lastIndexOf(label)
          ? label + ' (' + fileAt(nodes[ids[i]].site) + ')'
          : label
      )
      .join(labels.length === 2 ? t(' and ', ' と ') : t(', ', '、'));
  };
  const historyStack = [];
  // Standalone single-setting investigations keep their established entry.
  // A paired report opens the catalog unless it links to a specific finding.
  const hasPaths = nodes.some(p => p.kind === 'library' || p.kind === 'scheme');
  const hasSchemes = nodes.some(p => p.kind === 'scheme');
  const settings = nodes.flatMap((p, i) => p.kind === 'setting' ? [i] : []);
  let start = !scanReport && settings.length === 1 ? settings[0] : -1;
  function catalog() {
    const panel = $('catalog');
    panel.hidden = start >= 0 || (!hasPaths && !candidates.size && !hints.items.some(h => h.algorithm && h.site));
    $('overview').hidden = start < 0;
    $('overview').textContent = t('Migration overview', '移行調査の一覧');
    $('inPath').disabled = start < 0;
    if (start < 0) $('inPath').checked = false;
    if (panel.hidden) return;
    panel.replaceChildren();
    const groups = new Map();
    function item(section, label, detail, id, index) {
      if (!groups.has(section)) groups.set(section, []);
      groups.get(section).push({ label, detail, id, index });
    }
    const schemes = t('Cryptographic schemes', '暗号方式');
    const libraries = t('Libraries', 'ライブラリ');
    const observations = t('Inventory leads without a path', '経路未確認の方式');
    const observed = new Map();
    for (const h of hints.items) {
      if (!h.algorithm || !h.site) continue;
      if (!observed.has(h.algorithm)) observed.set(h.algorithm, new Set());
      observed.get(h.algorithm).add(where(h.site));
    }
    for (const [label, sites] of observed) {
      item(observations, label, t('Inventory locations · ', '棚卸しの観測位置 · ') + sites.size);
    }
    const unknown = candidates.size ? t('API references to review', '確認が必要なAPI参照') : t('API calls with an unknown scheme', '方式を特定できなかった暗号API');
    nodes.forEach((p, id) => {
      if (p.kind === 'scheme' || p.kind === 'library') {
        const sources = incoming(id);
        if (p.kind === 'scheme') {
          const files = new Set(sources.map(e => e.evidence[0].path));
          const detail = t('Files to review · ', '変更候補のファイル · ') + files.size;
          item(schemes, p.label, detail, id);
          return;
        }
        const names = [...new Set(sources.map(e => caption(nodes[e.from])))];
        const detail = names.slice(0, 3).join(' · ') + (names.length > 3 ? ' …' : '');
        item(libraries, p.label, detail, id);
      }
    });
    data.edges.forEach((e, index) => {
      if (gapReasons.has(index)) {
        const prefix = candidates.has(e) ? t('Unconfirmed · ', '参照候補・未確認　') : '';
        item(unknown, nodes[e.to].label, prefix + where(e.evidence[0]), e.from, index);
      }
    });
    for (const section of [schemes, observations, libraries, unknown]) {
      const entries = groups.get(section);
      if (!entries) continue;
      entries.sort((a,b) => a.label.localeCompare(b.label) || a.detail.localeCompare(b.detail));
      const group = add(panel, 'section', '');
      add(group, 'h2', section);
      if (section === observations) {
        add(group, 'p', t(
          'Check these inventory locations separately. No call was linked to them.',
          '呼び出しとの関係を確認できない観測です。変更候補とは別に、該当行を確認してください。'
        ) + hintLimit(), 'impact-note');
      }
      const list = add(group, 'div', '', 'choices');
      let count = 0;
      const more = add(group, 'button', t('Show more', 'さらに表示'), 'more');
      const next = () => {
        for (const entry of entries.slice(count, count + 12)) {
          const b = add(list, 'button', '');
          add(b, 'b', entry.label);
          add(b, 'small', entry.detail);
          b.onclick = () => {
            if (section !== observations) return choose(entry.id, false, entry.index);
            $('search').value = entry.label;
            showHints(entry.label.toLowerCase(), entry.label);
            $('unlinked').open = true;
            $('unlinkedTitle').focus();
          };
          count++;
        }
        more.hidden = count >= entries.length;
      };
      more.onclick = next;
      next();
    }
  }
  $('overview').onclick = () => {
    historyStack.length = 0;
    choose(-1, true);
  };
  function choose(id, back = false, index) {
    if (id !== start && !back) historyStack.push(start);
    start = id;
    $('direction').value = 'both';
    closeSearch();
    $('unlinked').open = false;
    $('coverage').open = false;
    $('file').value = '';
    $('reason').value = '';
    $('inPath').checked = id >= 0;
    if (index !== undefined) prioritize(id, index);
    render(index === undefined ? undefined : {index, id});
    $('subject').focus();
    if (index !== undefined) focusEvidence();
  }
  $('back').onclick = () => choose(historyStack.pop(), true);

  // Only summarize relationships to the selected node. A shared scheme label
  // is not evidence that two implementations use the same setting.
  function introduction(restore) {
    const p = nodes[start];
    $('back').hidden = !historyStack.length || historyStack.at(-1) === -1;
    $('map').hidden = !p;
    reviewOverview();
    catalog();
    if (!p && !hasPaths && candidates.size) {
      $('subject').textContent = t('Unconfirmed API references', '未確認のAPI参照候補');
      $('origin').textContent = '';
      $('answer').textContent = t('Review each reference before treating it as a dependency.', '依存関係を確定できなかったため、各候補の根拠を確認してください。');
      return;
    }
    if (!p && hasPaths) {
      $('subject').textContent = t('PQC migration impact', 'PQC移行の影響範囲');
      $('origin').textContent = '';
      $('answer').textContent = t(
        'Select a scheme to review change sites and trace callers.',
        '移行を検討する暗号方式を選び、変更候補と呼び出し元を確認します。'
      );
      if (!hasSchemes) $('answer').textContent = t(
        'No scheme could be linked. Start with a library or an API call and check its arguments.',
        '方式の指定元を特定できませんでした。ライブラリや暗号APIを選び、呼び出し時の引数を確認してください。'
      );
      return;
    }
    if (!p) {
      $('subject').textContent = t('No dependency paths found', '依存経路を特定できませんでした');
      $('origin').textContent = '';
      $('answer').textContent = usage.size && !hasPaths
        ? t('Search declared uses to review their locations.', '業務申告を検索して、申告された位置を確認できます。')
        : hints.items.length
        ? t(
            'The inventory contains observations that could not be linked to a call.',
            '呼び出しとの関係が分からなかった観測を下に示します。'
          )
        : t(
            'No calls could be linked in the selected source files.',
            '対象のソースファイルで呼び出し関係を確認できませんでした。'
          );
      return;
    }
    const label = caption(p),
      values = schemeNames(start);
    const setting = p.kind === 'setting';
    const readers = uniqueSources(incoming(start).filter((e) => e.kind === 'reads'));
    const callers = uniqueSources(incoming(start).filter((e) => e.kind === 'calls'));
    const subject =
      setting && values.length === 1 ? t('Where ' + values[0] + ' is set', values[0] + ' の設定元') : label;
    $('subject').textContent = subject;
    $('origin').textContent = [copy.kinds[p.kind], subject !== label ? label : '', location(p)]
      .filter(Boolean)
      .join('  ·  ');
    const sentences = [];
    if (setting) {
      if (values.length > 1)
        sentences.push(t('Specified schemes: ', '指定方式は ') + values.join(' / ') + t('.', ' です。'));
      if (readers.length)
        sentences.push(
          t(
            displayNames(readers) + (readers.length === 1 ? ' reads ' : ' read ') + label + '.',
            displayNames(readers) + ' が ' + label + ' を参照しています。'
          )
        );
      if (readers.length === 1) {
        const upstream = uniqueSources(incoming(readers[0]).filter((e) => e.kind === 'calls'));
        if (upstream.length)
          sentences.push(
            t(
              'Callers to check: ' + displayNames(upstream) + '.',
              '変更時は呼び出し元の ' + displayNames(upstream) + ' も確認してください。'
            )
          );
      }
    } else if (p.kind === 'scheme') {
      sentences.push(t(
        'Check each setting or implementation separately. Callers may need testing even if their code stays unchanged.',
        '設定や実装ごとに変更の要否を判断します。呼び出し元では、変更後も動作するかを確認してください。'
      ));
    } else if (usage.has(start)) {
      const u = usage.get(start);
      sentences.push([environment(u), copy.status[u.confirmation]].join(' · '));
      if (!u.links.length)
        sentences.push(
          t('No implementation was declared for this use.', 'この利用に対応する実装は申告されていません。')
        );
      else if (u.links.some((l) => l.target == null)) sentences.push(copy.reasons.unbound);
    } else {
      const next = outgoing(start);
      const selected = data.edges[restore?.index];
      const primary = selected?.from === start ? selected :
        next.find((e) => e.kind === 'reads') || next.find((e) => e.kind === 'calls') || next[0];
      if (primary) sentences.push(explain(primary));
      if (callers.length)
        sentences.push(
          t('Called by ' + displayNames(callers) + '.', '呼び出し元は ' + displayNames(callers) + ' です。')
        );
      if (!primary && !callers.length && incoming(start).length) sentences.push(explain(incoming(start)[0]));
    }
    $('answer').textContent = sentences.join(' ');
  }

  const visibleSites = new Set(),
    connections = [];
  let rootElement;
  const roles = (e, up) => {
    switch (e.kind) {
      case 'calls':
        return up ? t('Caller', '呼び出し元') : t('Callee', '呼び出し先');
      case 'reads':
        return up ? t('Reads setting', '設定を参照') : t('Setting', '設定元');
      case 'specifies':
        return up ? t('Specified by', '指定元') : t('Scheme', '方式');
      case 'declared':
        return up ? t('Declared use', '業務利用') : t('Declared caller', '申告した呼び出し元');
      case 'imports':
        return up ? t('Crypto API', '暗号API') : t('Library', 'ライブラリ');
    }
  };
  function point(parent, id, index, up, cycle) {
    const p = nodes[id],
      edge = data.edges[index],
      u = usage.get(id);
    const kind = edge ? roles(edge, up) : copy.kinds[p.kind];
    const b = add(parent, 'button', '', 'point ' + p.kind + (edge ? '' : ' root'));
    const site = p.kind === 'scheme' && edge?.kind === 'specifies' ? edge.evidence[0] : p.site;
    add(b, 'span', kind, 'kind');
    add(b, 'b', caption(p));
    if (site) add(b, 'small', (p.kind === 'api' ? apiSiteLabel(p) : '') + fileAt(site));
    if (u) {
      add(b, 'small', environment(u) + ' · ' + copy.status[u.confirmation]);
      if (edge && u.links.length > 1) add(b, 'small', fileAt(edge.evidence[0]));
    }
    if (cycle) add(b, 'em', t('Cycle', '循環'));
    const stopped = edge && (apiCall(edge) ? gapReasons.has(index) : stopsAt.has(siteKey(edge.evidence[0])));
    if (stopped) add(b, 'em', t('Unresolved', '未解決あり'));
    if (edge) b.dataset.edge = String(index);
    b.title = [edge ? explain(edge) : caption(p), where(site)].filter(Boolean).join(' · ');
    b.onclick = () => {
      if (edge || u) showProof(index, id, b);
      else {
        const i =
          $('direction').value === 'out'
            ? adjacency[0].get(id)?.[0]
            : (adjacency[1].get(id)?.[0] ?? adjacency[0].get(id)?.[0]);
        if (i !== undefined) showProof(i, id, b);
      }
    };
    if (p.site) visibleSites.add(siteKey(p.site));
    return b;
  }
  // Keep the complete list of specification sites independent of the diagram's
  // display budget. Only the bounded reverse paths can supply indirect checks.
  const reviewPages = new Map();
  function impact(shown, clipped) {
    const panel = $('impact');
    panel.replaceChildren();
    panel.hidden = true;
    const p = nodes[start];
    if (!p) return;
    if (p.kind !== 'scheme') {
      const schemes = new Set((specifications.get(start) || []).map(e => e.to));
      if (!schemes.size) return;
      panel.hidden = false;
      const links = add(panel, 'div', '', 'scheme-links');
      const label = add(links, 'span', t('Review impact by scheme', '方式別の影響範囲'));
      if (schemes.size === 1) {
        const [id] = schemes;
        add(links, 'button', caption(nodes[id])).onclick = () => choose(id);
        return;
      }
      const picker = add(links, 'select', '');
      picker.setAttribute('aria-label', label.textContent);
      for (const id of schemes) add(picker, 'option', caption(nodes[id])).value = String(id);
      add(links, 'button', t('Review', '確認する')).onclick = () => choose(Number(picker.value));
      return;
    }

    const sites = adjacency[1].get(start) || [];
    if (!sites.length) return;
    panel.hidden = false;
    schemeAdvice(panel,p.label);
    const upstream = new Map();
    for (const i of shown) {
      const e = data.edges[i];
      if ((e.kind === 'calls' || e.kind === 'reads') && !upstream.has(e.from))
        upstream.set(e.from, i);
    }
    const state = reviewPages.get(start) || { callers: false, offset: 0 };
    reviewPages.set(start, state);
    const pageSize = 6;
    const controls = add(panel, 'div', '', 'impact-controls');
    const changes = add(controls, 'button', t('Change candidates', '変更候補'));
    const checks = add(controls, 'button', t('Readers and callers', '設定の参照元・呼び出し元'));
    const note = add(panel, 'p', '', 'impact-note');
    const list = add(panel, 'div', '', 'impact-list');
    const pager = add(panel, 'div', '', 'impact-pages');
    const prev = add(pager, 'button', t('Previous', '前へ'));
    const range = add(pager, 'span', '');
    range.setAttribute('role', 'status');
    const next = add(pager, 'button', t('Next', '次へ'));
    function page() {
      const entries = state.callers ? [...upstream.values()] : sites;
      const files = new Set(entries.map(i => data.edges[i].evidence[0].path));
      const summary = state.callers
        ? t('Implementations on the displayed paths', '表示経路上の確認先の実装')
        : t('Scheme locations', '方式の指定箇所');
      changes.setAttribute('aria-pressed', String(!state.callers));
      checks.setAttribute('aria-pressed', String(state.callers));
      note.textContent = entries.length
        ? summary + t(' · ', ' ') + entries.length + t(' across ' + files.size + ' file(s)', '件（' + files.size + 'ファイル）')
        : t('No upstream implementation was traced. Check for callers outside the analyzed paths.',
            '参照元や呼び出し元を追跡できませんでした。解析範囲外の実装も確認してください。');
      if (state.callers && entries.length) note.textContent += t(
        ' · One reference per implementation', '・各実装の参照位置を1件ずつ表示'
      );
      if (state.callers && clipped) note.textContent += t(' · Limited view', '・表示上限あり');
      list.replaceChildren();
      if (state.offset >= entries.length) state.offset = 0;
      for (const i of entries.slice(state.offset, state.offset + pageSize)) {
        const e = data.edges[i], owner = nodes[e.from];
        const b = add(list, 'button', '', 'impact-site');
        add(b, 'span', state.callers ? roles(e, true) : copy.kinds[owner.kind], 'kind');
        add(b, 'b', caption(owner));
        if (testPaths.has(e.evidence[0].path)) add(b, 'span', t('Test path','テスト'), 'kind');
        add(b, 'small', where(e.evidence[0]));
        b.onclick = () => choose(e.from, false, i);
      }
      const end = Math.min(entries.length, state.offset + pageSize);
      pager.hidden = entries.length <= pageSize;
      range.textContent = (state.offset + 1) + '–' + end + ' / ' + entries.length;
      prev.disabled = state.offset === 0;
      next.disabled = end >= entries.length;
    }
    function switchView(callers) {
      state.callers = callers;
      state.offset = 0;
      page();
    }
    changes.onclick = () => switchView(false);
    checks.onclick = () => switchView(true);
    prev.onclick = () => { state.offset -= pageSize; page(); };
    next.onclick = () => { state.offset += pageSize; page(); };
    page();
  }
  // The graph is a readable HTML tree even without the SVG connectors.
  // Measure the actual card boxes after wrapping, zoom and viewport changes.
  function draw() {
    const layer = $('links');
    layer.replaceChildren();
    if ($('map').hidden) return;
    const view = $('viewport');
    const scroll = view.scrollWidth > view.clientWidth + 1 || view.scrollHeight > view.clientHeight + 1;
    $('guide').textContent = scroll
      ? t(
          'Scroll to explore. Select a step for evidence.',
          'スクロールして経路を確認できます。項目を選ぶと根拠を表示します。'
        )
      : t('Select a step to see its evidence', '項目を選ぶと根拠を表示します');
    if (!connections.length) return;
    const bounds = $('canvas').getBoundingClientRect(),
      vertical = matchMedia('(max-width:800px)').matches;
    const curves = connections.map(([a, b]) => {
      const f = a.getBoundingClientRect(),
        t = b.getBoundingClientRect();
      const x1 = (vertical ? f.left + f.width / 2 : f.right) - bounds.left;
      const x2 = (vertical ? t.left + t.width / 2 : t.left - 2) - bounds.left;
      const y1 = (vertical ? f.bottom : f.top + f.height / 2) - bounds.top;
      const y2 = (vertical ? t.top - 2 : t.top + t.height / 2) - bounds.top;
      const mid = vertical ? (y1 + y2) / 2 : (x1 + x2) / 2;
      return (
        'M' +
        x1 +
        ',' +
        y1 +
        ' C' +
        (vertical ? [x1, mid, x2, mid] : [mid, y1, mid, y2]) +
        ',' +
        x2 +
        ',' +
        y2
      );
    });
    for (const curve of curves) {
      const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      path.setAttribute('d', curve);
      path.setAttribute('marker-end', 'url(#arrow)');
      layer.append(path);
    }
  }
  const observer = new ResizeObserver(draw);
  observer.observe($('canvas'));
  window.addEventListener('resize', draw);

  // Expand the nearest references on both sides first. Every branch retains
  // its own ancestry for cycle detection. Never cross to a sibling setting
  // through a shared scheme unless the scheme itself is the starting point.
  function paths() {
    const sides = [[], []],
      direction = $('direction').value;
    const queue = [];
    if (direction !== 'in') queue.push({ up: false, children: sides[0], path: [], id: start });
    if (direction !== 'out') queue.push({ up: true, children: sides[1], path: [], id: start });
    const depths = [0, 0];
    let remaining = 200,
      clipped = false;
    for (const branch of queue) {
      const { up, children, path, id } = branch;
      const next = adjacency[Number(up)].get(id) || [];
      if (!next.length) continue;
      if (path.length >= 32) {
        clipped = true;
        continue;
      }
      for (const i of next) {
        if (!remaining) {
          clipped = true;
          break;
        }
        remaining--;
        depths[Number(up)] = path.length + 1;
        const edge = data.edges[i],
          target = up ? edge.from : edge.to;
        const cycle = path.includes(target) || target === id;
        const child = { i, id: target, up, cycle, children: [], path: [...path, id] };
        children.push(child);
        if (!cycle) queue.push(child);
      }
    }
    return { sides, depths, clipped };
  }
  $('direction').value = 'both';
  $('direction').onchange = () => render();
  function render(restore) {
    syncGap = undefined;
    dismiss();
    connections.length = 0;
    visibleSites.clear();
    $('tree').replaceChildren();
    introduction(restore);
    let focusPoint;
    const shown = new Set();
    const { sides, depths, clipped } = paths();
    $('direction').hidden = !clipped && $('direction').value === 'both';
    $('incoming').disabled = !adjacency[1].has(start);
    $('outgoing').disabled = !adjacency[0].has(start);
    function drawSide(parent, entries) {
      if (!entries.length) return [];
      const group = add(parent, 'div', '', entries[0].up ? 'family in' : 'family out');
      return entries.map(({ i, id, up, children, cycle }) => {
        if (!shown.has(i)) {
          shown.add(i);
          for (const site of data.edges[i].evidence) visibleSites.add(siteKey(site));
        }
        const branch = add(group, 'div', '', 'path');
        const before = up ? drawSide(branch, children) : [];
        const b = point(branch, id, i, up, cycle);
        if (parent === $('tree') && i === restore?.index) focusPoint = b;
        for (const child of before) connections.push([child, b]);
        if (!up) for (const child of drawSide(branch, children)) connections.push([b, child]);
        return b;
      });
    }
    if (start >= 0) {
      const before = drawSide($('tree'), sides[1]);
      rootElement = point($('tree'), start, undefined, false, false);
      for (const child of before) connections.push([child, rootElement]);
      for (const child of drawSide($('tree'), sides[0])) connections.push([rootElement, child]);
      $('tree').style.setProperty('--columns', String(1 + depths[0] + depths[1]));
      draw();
      const view = $('viewport'),
        r = (focusPoint || rootElement).getBoundingClientRect(),
        box = view.getBoundingClientRect();
      view.scrollLeft += r.left + r.width / 2 - box.left - box.width / 2;
      view.scrollTop += r.top + r.height / 2 - box.top - box.height / 2;
    }
    // Make the evidence available at either endpoint without drawing an arrow.
    for (const index of candidateNodes.get(start) || []) {
      shown.add(index);
      visibleSites.add(siteKey(data.edges[index].evidence[0]));
    }
    if (restore && (shown.has(restore.index) || (restore.index == null && usage.has(start))))
      showProof(restore.index, restore.id);
    impact(shown, clipped);
    showStops();
    const warnings = [];
    const inspection = inspectionWarning();
    if (inspection && !nodes.length) warnings.push(inspection);
    const scope = inspection && nodes.length ? [inspection] : [];
    if (data.truncated) {
      const limits = data.stops.filter(s => s.reason === 'limit');
      const files = new Set(limits.map(s => s.site?.path).filter(Boolean)).size;
      const detail = files ? t(' · Limit reached in ' + files + ' file(s)', '・上限に達したファイル ' + files + ' 件') : '';
      scope.push(t('Some dependencies could not be analyzed within the limits', '解析上限により未調査の範囲があります') + detail);
    }
    const filesWithGaps = data.stops.filter(s => fileIssue(s) && s.reason !== 'limit').length;
    if (filesWithGaps) scope.push(t(
      'Files with unresolved declarations or syntax · ' + filesWithGaps,
      '宣言や構文の一部が未解決のファイル ' + filesWithGaps + ' 件'
    ));
    $('scopeNotice').textContent = scope.join(' · ');
    $('scopeNotice').hidden = !scope.length;
    if (clipped)
      warnings.push(
        t(
          'View limit reached. Select a nearer starting point.',
          '表示上限に達しました。近い起点を選んでください。'
        )
      );
    pathGaps(shown,warnings);
  }
  const hints = JSON.parse($('hints').textContent);
  for (const s of hints.excerpts || []) snippets.set(atLine(s), s);
  const pendingTitle = () => t('Locations with no verified link to a crypto operation','暗号処理との関連が未確認の箇所');
  // The review index is separate from graph traversal. Never add edges from
  // an inventory label, a nearby operation or a source-only lead.
  const testPaths = new Set(hints.tests || []);
  const guideByLabel = new Map(Object.entries(hints.guide || {}));
  const riskOrder = ['vulnerable', 'unknown', 'generic_search', 'designed_resistant'];
  const reviewState = {family:'', purpose:'', evidence:'', fileType:'', offset:0};
  const familyPatterns = [
    ['RSA', /^(?:RSA(?:[-/].*)?|RSASSA-PSS|(?:RS|PS)(?:256|384|512)|SHA\d+withRSA)$/i],
    ['EC', /^(?:EC|XDH|ECDH(?:-ES)?|ECDSA|EdDSA|Ed25519|Ed448|X25519|X448|ES(?:256|384|512)|SHA\d+withECDSA)$/i],
    ['AES', /^AES(?:Wrap_\d+|[-/].*)?$/i],
    ['MAC', /^(?:HMAC(?:SHA\d+)?|HS(?:256|384|512))$/i],
    ['KDF', /^(?:HKDF|PBKDF2(?:WithHmacSHA\d+)?|scrypt|Argon2\w*)$/i],
    ['SHA', /^SHA(?:KE)?-?\d+(?:-\d+)?$/i],
    ['PQC', /^(?:ML-KEM|ML-DSA|SLH-DSA)(?:-.*)?$/i]
  ];
  function operation(label) {
    switch (label) {
      case 'KeyPairGenerator.getInstance': case 'crypto.subtle.generateKey': case 'EVP_PKEY_keygen': case 'EVP_PKEY_keygen_init': return 'generate';
      case 'KeyFactory.getInstance': return 'convert';
      case 'Signature.getInstance': case 'SecurityUtils.getSignature': return 'signature';
      case 'KeyAgreement.getInstance': return 'key_establishment';
      case 'openssl_sign': case 'jwt.sign': case 'crypto.subtle.sign': return 'sign';
      case 'openssl_verify': case 'jwt.verify': case 'crypto.subtle.verify': return 'verify';
      case 'Cipher.getInstance': case 'crypto.subtle.encrypt': case 'crypto.subtle.decrypt': return 'encryption';
      default: return '';
    }
  }
  function reviewIndex() {
    const records = new Map(), byLine = new Map();
    const ownerLine = e => e.from + '/' + atLine(e.evidence[0]);
    for (const [index,e] of data.edges.entries()) {
      if (e.kind !== 'calls' && e.kind !== 'specifies') continue;
      const key = ownerLine(e);
      if (!byLine.has(key)) byLine.set(key, {calls:[], selectors:0});
      const group = byLine.get(key);
      if (e.kind === 'specifies') group.selectors++;
      else group.calls.push(index);
    }
    function put(evidence, label, site, index, action = '') {
      const key = JSON.stringify([label, where(site)]);
      if (records.has(key)) return;
      const guide = guideByLabel.get(label);
      const family = evidence === 'candidate' ? 'candidate' : !label ? 'unassigned' : familyPatterns.find(([,re]) => re.test(label))?.[0] || 'other';
      const purpose = action || guide?.purpose || (/^RSA-OAEP(?:-\d+)?$/.test(label) ? 'encryption' : 'unknown');
      records.set(key, {label, site, index, evidence, family, purpose,
        risk:guide?.risk || 'unknown', fileType:testPaths.has(site.path) ? 'test' : 'other'});
    }
    data.edges.forEach((e, i) => {
      const site = e.evidence[0], target = nodes[e.to];
      if (e.kind === 'specifies') {
        const {calls, selectors} = byLine.get(ownerLine(e));
        const call = calls.length === 1 && selectors === 1 && data.edges[calls[0]];
        const at = call && call.evidence[0];
        // A selector can continue from a previous line, before a different call.
        const api = at && at.column <= site.column && !gapReasons.has(calls[0]) && nodes[call.to];
        put('direct', target.label, site, i, api.kind === 'api' ? operation(api.label) : '');
      } else if (gapReasons.has(i)) {
        put(candidates.has(e) ? 'candidate' : 'gap', '', site, i, operation(target.label));
      }
    });
    for (const h of hints.items) if (h.site) put('inventory', h.algorithm || '', h.site);
    for (const [label, site] of hints.review || []) put('source', label, site);
    return [...records.values()].sort((a,b) => a.site.path.localeCompare(b.site.path) ||
      a.site.line - b.site.line || a.site.column - b.site.column || a.label.localeCompare(b.label));
  }
  const reviewIndexRows = reviewIndex();
  function reviewLabels() {
    return {
      family: {candidate:t('Unconfirmed target or condition','参照先・条件が未確認'),unassigned:t('No scheme','方式不明'),other:t('Other schemes','その他の方式')},
      fileType: {test:t('Test path','テスト'),other:t('Other path','テスト以外')},
      purpose: {sign:t('Signing','署名'),verify:t('Verification','署名検証'),signature:t('Signature / verification','署名・検証'),
        key_establishment:t('Key establishment','鍵共有'),generate:t('Key generation','鍵生成'),convert:t('Key conversion','鍵変換'),
        encryption:t('Encryption / decryption','暗号化・復号'),hash:t('Hash','ハッシュ'),unknown:t('Use unknown','用途不明')},
      evidence: {direct:t('Scheme specified','方式の指定'),inventory:t('Inventory lead','棚卸し・経路未確認'),
        source:t('Source lead','ソース・経路未確認'),gap:t('API without scheme','方式不明のAPI'),candidate:t('Unconfirmed reference','参照候補・未確認')},
      risk: {vulnerable:t('Quantum vulnerable','量子脆弱'),generic_search:t('Generic search','汎用探索の影響'),
        designed_resistant:t('Designed for PQC','耐量子設計'),unknown:t('Unassessed','評価未確定')}
    };
  }
  function schemeAdvice(panel, label) {
    const guide = guideByLabel.get(label), words = reviewLabels();
    const parts = [words.risk[guide?.risk || 'unknown'], words.purpose[guide?.purpose || 'unknown']];
    if (guide?.candidates.length) parts.push(t('Candidates for this scheme · ','方式の移行先候補 · ') + guide.candidates.join(' / '));
    add(panel,'p',parts.join('　'),'guidance');
    if (guide?.candidates.length) add(panel,'p',t(
      'Confirm the actual use, protocol, provider, parameters and peer interoperability before planning rollout and tests.',
      '用途、プロトコル、提供元の対応、パラメーター、相手側との互換性を確認し、段階移行とテストを計画してください。'
    ),'impact-note');
  }
  function exportReview(rows, words) {
    function cell(value) {
      const text = String(value);
      const prefix = /^[\s\p{Cf}]*[=+@＝＋－＠-]|^[\t\r\n]/u.test(text) ? "'" : '';
      return '"' + prefix + text.replaceAll('"','""') + '"';
    }
    const header = ['family','scheme','operation_or_purpose','evidence','path_class','file','line','column',
      'scheme_quantum_exposure','scheme_candidates_for_review','kb_date'];
    const values = rows.map(r => [words.family[r.family] || r.family, r.label, words.purpose[r.purpose],
      words.evidence[r.evidence], words.fileType[r.fileType], r.site.path, r.site.line, r.site.column,
      words.risk[r.risk], guideByLabel.get(r.label)?.candidates.join(' / ') || '', hints.date || '']);
    const csv = [header,...values].map(row => row.map(cell).join(',') + '\r\n');
    const url = URL.createObjectURL(new Blob(['\uFEFF', ...csv], {type:'text/csv;charset=utf-8'}));
    const link = document.createElement('a');
    link.download = 'pqc-migration-review.csv';
    link.href = url;
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 30000);
  }
  function reviewOverview() {
    const panel = $('families'), state = reviewState, words = reviewLabels();
    panel.hidden = start >= 0 || (!reviewIndexRows.length && hints.review !== null);
    if (panel.hidden) return;
    panel.replaceChildren();
    if (hints.review === null) add(panel,'p',t('Source-only leads require a fresh scan.',
      '再評価ではソースのみを根拠とする候補を復元できません。必要な場合は再スキャンしてください。'),'impact-note');
    if (!reviewIndexRows.length) return;
    const groups = new Map();
    for (const row of reviewIndexRows) {
      if (!groups.has(row.family)) groups.set(row.family, {files:new Set(), direct:0, rank:4});
      const entry = groups.get(row.family);
      entry.files.add(row.site.path);
      if (row.evidence === 'direct') entry.direct++;
      entry.rank = Math.min(entry.rank, riskOrder.indexOf(row.risk));
    }
    add(panel,'h2',t('Review by algorithm family','方式群から調べる'));
    add(panel,'p',t('Families with a quantum-vulnerable scheme appear first. Select a family to inspect files.',
      '量子脆弱な方式を含む群を先に表示します。方式群を選ぶとファイルを確認できます。') +
      (hints.date ? '  KB · '+hints.date : ''),'impact-note');
    const choices = add(panel,'div','','review-options');
    const buttons = new Map();
    const detail = add(panel,'div','','review-detail');
    function pick(family, title, note) {
      const button = add(choices,'button','');
      buttons.set(family,button);
      add(button,'b',title);
      add(button,'small',note);
      button.onclick = () => {
        Object.assign(state,{family:family === state.family ? '' : family, purpose:'',evidence:'',fileType:'',offset:0});
        show();
      };
    }
    const order = [...groups].sort(([a,x],[b,y]) => x.rank-y.rank || y.direct-x.direct || a.localeCompare(b));
    for (const [family, group] of order) {
      const risk = group.rank === 0 ? t(' · Includes vulnerable schemes','・量子脆弱な方式あり') : '';
      pick(family,(words.family[family] || family) + risk,group.files.size +
        t(' files · '+group.direct+' direct sites','ファイル・方式の指定 '+group.direct+'件'));
    }
    pick('*',t('All families','すべて'),t('Filter or export CSV','絞り込み・CSV出力'));
    function show() {
      for (const [key, b] of buttons) b.setAttribute('aria-pressed',String(key === state.family));
      detail.replaceChildren();
      detail.hidden = !state.family;
      if (!state.family) return;
      const rows = reviewIndexRows.filter(r => state.family === '*' || r.family === state.family);
      const controls = add(detail,'div','','controls');
      const filters = ['purpose','evidence','fileType'];
      const titles = [t('Operation or scheme purpose','操作・方式の用途'),t('Evidence','根拠'),t('File path','ファイルの区分')];
      filters.forEach((key,i) => {
        const selector = add(add(controls,'label',titles[i]),'select','');
        add(selector,'option',t('All','すべて')).value = '';
        for (const value of new Set(rows.map(r => r[key]))) add(selector,'option',words[key][value]).value = value;
        selector.value = state[key];
        selector.onchange = () => {state[key] = selector.value; state.offset = 0; page();};
      });
      const download = add(controls,'button',t('Export filtered CSV','絞り込み結果をCSV出力'),'download');
      add(detail,'p',t(
        'Test paths are inferred from names. A location does not establish production use. Check unlinked leads in the source. Operations use unique same-line API context, otherwise the scheme purpose is shown.',
        'テストはパスから推定します。本番利用の有無は未確認です。経路未確認の箇所はソースを確認してください。同じ実装・行でAPIと指定が一意の場合は操作を、それ以外は方式の用途を示します。'
      ),'impact-note');
      const count = add(detail,'p','','review-total');
      count.setAttribute('role','status');
      const list = add(detail,'div','','review-files');
      const pager = add(detail,'div','','impact-pages');
      const prev = add(pager,'button',t('Previous','前へ'));
      const range = add(pager,'span','');
      const next = add(pager,'button',t('Next','次へ'));
      const size = 12;
      prev.onclick = () => {state.offset -= size; page(); count.focus();};
      next.onclick = () => {state.offset += size; page(); count.focus();};
      count.tabIndex = -1;
      function page() {
        const result = rows.filter(r => filters.every(key => !state[key] || r[key] === state[key]));
        const files = new Set(result.map(r => r.site.path));
        const tests = [...files].filter(path => testPaths.has(path)).length;
        count.textContent = t(result.length+' locations · '+(files.size-tests)+' other files · '+tests+' test files',
          result.length+'箇所・テスト以外 '+(files.size-tests)+'ファイル・テスト '+tests+'ファイル');
        download.disabled = !result.length;
        download.onclick = () => exportReview(result,words);
        list.replaceChildren();
        let current, group;
        for (const row of result.slice(state.offset,state.offset+size)) {
          const {label,site,index} = row;
          if (current !== site.path) {
            current = site.path;
            group = add(list,'section','');
            add(group,'h3',words.fileType[row.fileType]+' · '+current);
          }
          const line = add(group,'div','','review-line');
          const edge = data.edges[index];
          const text = site.line+':'+site.column+'　'+(label || (edge && nodes[edge.to].label) || '—');
          const link = add(line,edge ? 'button' : 'b',text);
          if (edge) link.onclick = () => choose(edge.from,false,index);
          add(line,'span',words.evidence[row.evidence]);
          add(line,'span',words.purpose[row.purpose]);
          add(line,'span',words.risk[row.risk]);
          if (row.evidence === 'direct') add(line,'button',t('View scheme','方式の経路')).onclick = () => choose(edge.to);
          else if (row.evidence === 'inventory' && label) {
            add(line,'button',t('Inventory','棚卸し')).onclick = () => {
              showHints(label.toLowerCase(),label);
              $('unlinked').open = true;
              $('unlinkedTitle').focus();
            };
          }
        }
        pager.hidden = result.length <= size;
        const end = Math.min(result.length,state.offset+size);
        prev.disabled = !state.offset;
        next.disabled = end >= result.length;
        range.textContent = (state.offset+1)+'–'+end+' / '+result.length;
      }
      page();
    }
    show();
    if (hints.limited || hints.reviewLimited || hints.guideLimited) add(panel,'p',t(
      'The review or KB display limit was reached. The list and CSV may be incomplete.',
      '候補またはKB表示が上限に達しました。一覧とCSVには一部の情報が含まれません。'),'impact-note');
  }
  function closeSearch() {
    $('hits').hidden = true;
    $('matches').textContent = '';
  }
  function hintLimit() {
    return hints.limited
      ? t(' Only the first 1,000 observations are shown.', ' 観測は先頭1,000件までが対象です。')
      : '';
  }
  let exactHint;
  function showHints(query, exact) {
    exactHint = exact;
    const list = $('clues'),
      panel = $('unlinked');
    list.replaceChildren();
    const matches = hints.items.filter(
      (h) => exact ? h.algorithm === exact : !query || [h.algorithm, where(h.site), h.rule].some((x) => x?.toLowerCase().includes(query))
    );
    const locations = new Map(matches.map(h => [[h.algorithm,where(h.site)].filter(Boolean).join(' · '),h]));
    panel.hidden = !locations.size && !hints.limited;
    panel.open = !nodes.length;
    $('unlinkedTitle').textContent = pendingTitle() + ' · ' + locations.size;
    $('hintNote').textContent = t('Select a location to check how the detected value is used.',
      '位置を選ぶと、検出した値がどこで使われるかを調べる手掛かりを表示します。') + hintLimit();
    for (const [label,h] of locations) {
      const row = add(list,'details','','lead');
      add(row,'summary',label);
      row.ontoggle = () => {
        if (!row.open || row.children.length > 1) return;
        const near = h.compare && callSites.get(siteKey(h.compare));
        add(row,'div',near == null ? t('No argument or setting read connects this location to a crypto API. Check references to the value and the arguments at the point of use.',
          'この位置から暗号APIの引数や設定の読み取りまでを追えていません。値の参照先と、利用箇所で渡す引数を確認してください。') :
          t('A setter receives this value. Check where the object is read. The signature API in the same method may use an independent setting.',
          '方式を設定しています。このオブジェクトの設定を読み出す箇所を確認してください。同じメソッド内の署名APIにこの値が渡るかは未確認です。'));
        showSource(row,h.site,t('Detected location','検出位置'));
        if (near != null) {
          const e = data.edges[near];
          add(row,'button',t('Compare API in this method','同じメソッド内のAPIと比較')+' · '+nodes[e.to].label+' · '+fileAt(e.evidence[0])).onclick = () => choose(e.from,false,near);
        }
      };
    }
    return locations.size;
  }
  function search() {
    const hits = $('hits'),
      q = $('search').value.trim().toLowerCase();
    $('settings').open = false;
    hits.replaceChildren();
    hits.hidden = false;
    const results = [];
    const seen = new Set();
    if (q)
      for (const e of data.edges) {
        if (e.kind !== 'specifies' || !nodes[e.to].label.toLowerCase().includes(q)) continue;
        const site = where(e.evidence[0]);
        if (seen.has(site)) continue;
        seen.add(site);
        results.push([e.from, caption(nodes[e.to]) + ' · ' + caption(nodes[e.from]), site]);
      }
    nodes.forEach((p, id) => {
      if (q && p.kind === 'scheme' && p.label.toLowerCase().includes(q)) return;
      const u = usage.get(id);
      if (q && ![name(p), u?.id, u?.operation, u?.peer].some((s) => s?.toLowerCase().includes(q))) return;
      results.push([
        id,
        caption(p),
        [
          copy.kinds[p.kind],
          location(p),
          u && environment(u),
          u && copy.status[u.confirmation],
          u?.peer,
          u?.links[0]?.caller && atLine(u.links[0].caller)
        ]
          .filter(Boolean)
          .join(' · ')
      ]);
    });
    let offset = 0;
    function page() {
      const end = Math.min(offset + 12, results.length);
      for (; offset < end; offset++) {
        const [id, label, info] = results[offset];
        const button = add(hits, 'button', label);
        button.tabIndex = -1;
        add(button, 'small', info);
        button.onclick = () => choose(id);
      }
      if (offset < results.length) {
        const more = add(hits, 'button', t('Show more', 'さらに表示'));
        more.tabIndex = -1;
        more.onclick = () => {
          more.remove();
          const at = hits.children.length;
          page();
          hits.children[at].focus();
        };
      }
    }
    page();
    const count = showHints(q);
    $('matches').textContent =
      t('Results: ', '検索結果 ') +
      results.length +
      t(', unverified locations: ', '、関連未確認 ') +
      count;
    if (count) {
      const b = add(hits, 'button', pendingTitle() + ' · ' + count);
      b.tabIndex = -1;
      b.onclick = () => {
        closeSearch();
        $('unlinked').open = true;
        $('unlinkedTitle').focus();
      };
    }
    if (!count && !results.length)
      add(
        hits,
        'p',
        t(
          'No matches. Try another name or file.',
          '一致する項目がありません。別の名前やファイル名で検索してください。'
        )
      );
  }
  $('search').oninput = search;
  $('search').onclick = search;
  $('finder').onkeydown = (e) => {
    if (e.isComposing || e.keyCode === 229) return;
    if ($('hits').hidden && (e.key === 'ArrowDown' || e.key === 'Enter')) search();
    const options = Array.from($('hits').querySelectorAll('button'));
    const i = options.indexOf(e.target);
    if (e.key === 'Enter' && i === -1 && !$('hits').hidden) {
      e.preventDefault();
      options[0]?.click();
    }
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();

      const target = i + (e.key === 'ArrowDown' ? 1 : -1);
      if (target < 0) $('search').focus();
      else options[target]?.focus();
    }
  };
  document.addEventListener('keydown', (e) => {
    if (e.isComposing || e.keyCode === 229 || e.key !== 'Escape') return;
    if (!$('hits').hidden) {
      $('search').focus();
      closeSearch();
    } else if ($('settings').open) {
      $('settings').open = false;
      $('prefs').parentElement.focus();
    } else if (!$('inspector').hidden) $('close').click();
  });
  function leavePanel(e) {
    if (!$('finder').contains(e.target)) closeSearch();
    if (!$('settings').contains(e.target)) $('settings').open = false;
  }
  document.addEventListener('pointerdown', leavePanel);
  document.addEventListener('focusin', leavePanel);
  function inspectionWarning() {
    const c = data.coverage;
    const status = {
      partial: t('Inspection is partial.', '一部の検査が完了していません。'),
      failed: t('Inspection failed.', '検査に失敗しました。'),
      unknown: t('Inspection completeness is unknown.', '検査が完了したかは不明です。')
    }[c.status];
    // Completion is scoped to selected files. Exclusions are not failures.
    const reasons = [];
    if (c.excluded_enumerated_files)
      reasons.push(t('Excluded', '除外') + ' ' + c.excluded_enumerated_files);
    if (!status) return reasons.join(' · ');
    for (const [key, label] of [
      ['unsupported_files', t('Unsupported', '非対応')],
      ['partial_files', t('Partial', '一部検査')],
      ['read_failed_files', t('Read failures', '読取失敗')],
      ['analysis_failed_files', t('Analysis failures', '解析失敗')],
      ['enumeration_failed_entries', t('Enumeration failures', '列挙失敗')],
      ['unknown_files', t('Unknown', '不明')]
    ])
      if (c[key]) reasons.push(label + ' ' + c[key]);
    return [status, reasons.join(' · ')].filter(Boolean).join(' ');
  }
  function unresolved() {
    $('coverage').hidden = !data.stops.length;
    $('scopeTitle').textContent = t('Unresolved locations across the scan · ', '検査範囲全体の未解決箇所 · ') + data.stops.length;
    $('stopNote').textContent = data.stops.length
      ? t(
          'These locations could not be followed further. A known API call can still have an unknown scheme.',
          '次の位置で解析が止まりました。APIが分かっても、方式を特定できなかった場合を含みます。'
        )
      : '';
  }
  function showStops() {
    const list = $('gaplist');
    list.replaceChildren();
    const rows = [];
    for (const stop of data.stops) {
      if ($('file').value && $('file').value !== stop.site?.path) continue;
      if ($('reason').value && $('reason').value !== stop.reason) continue;
      if ($('inPath').checked && !visibleSites.has(siteKey(stop.site))) continue;
      rows.push(stop);
    }
    const more = $('moreStops');
    let count = 0;
    const next = () => {
      for (const stop of rows.slice(count, count + 50)) {
        const row = add(list, 'p', '');
        const fileOnly = fileIssue(stop);
        const index = callSites.get(siteKey(stop.site));
        if (!fileOnly && gapReasons.get(index)?.has(stop.reason)) {
          const edge = data.edges[index];
          const [why, check] = diagnosis(index,stop.reason);
          add(row,'b',nodes[edge.to].label+' · '+why);
          add(row,'span',check,'check-next');
          add(row,'button',where(stop.site)).onclick = () => choose(edge.from,false,index);
          count++;
          continue;
        }
        add(row, 'b', fileOnly && stop.reason !== 'limit'
          ? t('Some declarations or syntax in this file remain unresolved.', 'ファイルの宣言または構文に未解決の箇所があります。')
          : copy.reasons[stop.reason]);
        add(row, 'span', fileOnly ? stop.site.path : where(stop.site) || t('Location unavailable', '位置不明'));
        const actions = {
          ambiguous: t('Check declarations, imports and later assignments.', '宣言、取り込み先、その後の再代入を確認してください。'),
          unavailable: t('Check whether the referenced definition is in the scan scope.', '参照先の定義が検査範囲に含まれるか確認してください。'),
          dynamic: t('Check how the caller selects the target at runtime.', '呼び出し元で実行時に参照先を選ぶ条件を確認してください。'),
          limit: t('Review the excluded portion and retry with a narrower scope.', '未調査の範囲を確認し、対象を絞って再スキャンしてください。'),
          unsupported: fileOnly
            ? t('Review this file’s declarations and imports.', 'このファイルの宣言と取り込み先を確認してください。')
            : t('Check the expression and its inputs at this location.', '該当する式とその入力値を確認してください。'),
          unbound: t('Compare the declared caller location with the implementation.', '申告した呼び出し位置と実装を照合してください。')
        };
        add(row,'small',actions[stop.reason]);
        count++;
      }
      more.hidden = count === rows.length;
      $('gapCount').textContent = t('Stops shown ', '表示中の停止箇所 ') + count + ' / ' + rows.length;
    };
    more.textContent = t('Show more', 'さらに表示');
    more.onclick = next;
    next();
  }
  $('filters').hidden = !data.stops.length;
  $('inPath').disabled = !nodes.length;
  function localize(initial = false) {
    const open = $('unlinked').open;
    copy = labelsForLanguage();
    unresolved();
    for (const [id, values] of [
      ['file', data.stops.map((s) => s.site?.path)],
      ['reason', data.stops.map((s) => s.reason)]
    ]) {
      const selected = $(id).value;
      $(id).replaceChildren();
      add($(id), 'option', t('All', 'すべて')).value = '';
      for (const key of [...new Set(values.filter(Boolean))].sort()) {
        add($(id), 'option', id === 'file' ? key : copy.reasons[key]).value = key;
      }
      $(id).value = selected;
    }
    showHints($('search').value.trim().toLowerCase(), exactHint);
    if (!initial) $('unlinked').open = open;
    render(selection);
  }
  for (const id of ['file', 'reason', 'inPath']) $(id).onchange = () => {
    if (id === 'file' && $('file').value) $('inPath').checked = false;
    showStops();
  };

  $('language').onchange = () => {
    html.lang = $('language').value;
    localize();
    remember();
  };
  function prioritize(id, index) {
    const edges = adjacency[0].get(id);
    if (!edges) return;
    const position = edges.indexOf(index);
    if (position >= 200) edges.unshift(...edges.splice(position, 1));
  }
  function focusEvidence() {
    $('evidenceTitle').focus({ preventScroll: true });
    $('inspector').scrollIntoView({ block: 'nearest' });
  }
  if (linked) {
    start = linked.from;
    const index = Number(target[1]);
    prioritize(start, index);
    selection = { index, id: linked.from };
    $('inPath').checked = true;
  }
  localize(true);
  updateReportLink();
  if (linked) focusEvidence();
  $('coverage').open = !nodes.length && !hints.items.length && !!data.stops.length;
})();
