(() => {
  const initialized = new WeakSet();
  function initialize(root) {
  if (!root || !root.hasAttribute('data-compact-report') || initialized.has(root)) return;
  initialized.add(root);
  const ja = root.lang === 'ja';
  const choose = (en, jp) => ja ? jp : en;
  const controls = root.querySelector('[data-report-controls]');
  const mode = controls.querySelector('[data-mode]');
  const search = controls.querySelector('[data-search]');
  const severity = controls.querySelector('[data-severity]');
  const risk = controls.querySelector('[data-risk]');
  const ruleFilter = controls.querySelector('[data-rule-filter]');
  const fileFilter = controls.querySelector('[data-file-filter]');
  const showTests = controls.querySelector('[data-show-tests]');
  const rules = Array.from(root.querySelectorAll('[data-rule]'));
  const rows = new Map(rules.map(rule => [rule, Array.from(rule.querySelectorAll('[data-finding-id]'))]));
  const tree = root.querySelector('[data-file-tree]');
  const sidebar = root.querySelector('[data-report-sidebar]');
  function panels(filtersOpen, treeOpen) {
    controls.hidden = false;
    controls.open = filtersOpen;
    if (tree) { tree.hidden = false; tree.open = treeOpen; }
    if (sidebar) sidebar.hidden = false;
  }
  panels(true, true);
  const dialog = root.querySelector('[data-rule-dialog]');
  const explanations = root.querySelector('[data-rule-explanations]');
  let ruleOpener = null;
  if (dialog) {
    let backdropPointer = null;
    const outsideDialog = event => {
      if (event.target !== dialog) return false;
      const rect = dialog.getBoundingClientRect();
      return event.clientX < rect.left || event.clientX > rect.right
        || event.clientY < rect.top || event.clientY > rect.bottom;
    };
    const close = dialog.querySelector('[data-close-rule-dialog]');
    close.addEventListener('click', () => dialog.close());
    dialog.addEventListener('pointerdown', event => {
      backdropPointer = dialog.open && event.isPrimary && event.button === 0 && outsideDialog(event)
        ? event.pointerId : null;
    });
    dialog.addEventListener('pointercancel', () => { backdropPointer = null; });
    dialog.addEventListener('click', event => {
      if (backdropPointer !== null && event.button === 0 && event.detail > 0
        && (event.pointerId === undefined || event.pointerId === backdropPointer)
        && outsideDialog(event)) dialog.close();
      backdropPointer = null;
    });
    dialog.addEventListener('close', () => {
      backdropPointer = null;
      ruleOpener?.focus(); ruleOpener = null;
    });
    dialog.addEventListener('keydown', event => {
      if (!dialog.open || event.key !== 'Tab' || event.altKey || event.ctrlKey || event.metaKey) return;
      const links = dialog.querySelector('[data-rule-dialog-body]').querySelectorAll('a[href]');
      const last = links[links.length - 1] || close;
      if ((event.shiftKey && document.activeElement === close) || (!event.shiftKey && document.activeElement === last)) {
        event.preventDefault();
        (event.shiftKey ? last : close).focus();
      }
    });
  }
  function openRule(link) {
    if (!dialog || !explanations || typeof dialog.showModal !== 'function') return false;
    const key = link.dataset.ruleHelp;
    const sources = key === 'all'
      ? explanations.content.querySelectorAll('.rule-guide-intro, .rule-explanation')
      : explanations.content.querySelectorAll(`#rule-${key}`);
    if (!sources.length) return false;
    const body = dialog.querySelector('[data-rule-dialog-body]');
    body.replaceChildren();
    for (const source of sources) {
      const copy = source.cloneNode(true);
      // The explanation is already escaped by the Rust renderer. Avoid duplicate IDs.
      copy.removeAttribute('id');
      copy.querySelectorAll('[id]').forEach(element => element.removeAttribute('id'));
      copy.querySelectorAll('a[href]').forEach(anchor => {
        const hash = anchor.getAttribute('href').split('#')[1];
        if (hash) anchor.setAttribute('href', '#' + hash);
      });
      body.append(copy);
    }
    ruleOpener = link;
    dialog.showModal();
    dialog.querySelector('[data-close-rule-dialog]').focus();
    return true;
  }
  const pages = new Map();
  let page = 0;
  let visibleRules = [];
  const matches = (row, includeFile = true) => {
    const inventory = row.dataset.inventory === 'true';
    return (mode.value === 'all' || (mode.value === 'inventory' ? inventory : !inventory))
      && (!showTests || showTests.checked || row.dataset.test !== 'true')
      && (!severity.value || row.dataset.severity === severity.value)
      && (!risk.value || row.dataset.risk === risk.value)
      && (!ruleFilter.value || JSON.parse(row.dataset.rules || '[]').includes(ruleFilter.value))
      && (!includeFile || !fileFilter.value || row.dataset.file === fileFilter.value)
      && row.dataset.search.toLocaleLowerCase().includes(search.value.trim().toLocaleLowerCase());
  };
  const treeFiles = Array.from(root.querySelectorAll('[data-tree-file]'));
  const treeDirectories = tree ? Array.from(tree.querySelectorAll('summary[title]')) : [];
  const treeTotals = new Map(treeFiles.map(button => [button, button.querySelector('.tree-count').textContent]));
  const directoryTotals = new Map(treeDirectories.map(summary => [summary, summary.querySelector('.tree-count').textContent]));
  function refresh() {
    // Facet counts retain other filters but exclude the selected file itself.
    const fileCounts = new Map(), directoryCounts = new Map();
    for (const all of rows.values()) for (const row of all) {
      if (matches(row, false)) fileCounts.set(row.dataset.file, (fileCounts.get(row.dataset.file) || 0) + 1);
    }
    for (const [file, count] of fileCounts) {
      const parts = file.split('/').filter(Boolean);
      if (parts.length > 64) continue; // Matches the renderer's flattened deep-path representation.
      for (let n = 1; n < parts.length; n++) {
        const path = parts.slice(0, n).join('/');
        directoryCounts.set(path, (directoryCounts.get(path) || 0) + count);
      }
    }
    for (const button of treeFiles) {
      const file = button.dataset.treeFile, count = fileCounts.get(file) || 0;
      button.setAttribute('aria-pressed', String(file === fileFilter.value));
      const description = choose(`${file}, ${count} matching findings (${treeTotals.get(button)} total)`,
        `${file}、表示対象${count}件（全${treeTotals.get(button)}件）`);
      button.setAttribute('aria-label', description);
      const badge = button.querySelector('.tree-count');
      badge.textContent = String(count); badge.title = description;
    }
    for (const summary of treeDirectories) {
      const path = summary.getAttribute('title'), count = directoryCounts.get(path) || 0;
      const description = choose(`${path}, ${count} matching findings (${directoryTotals.get(summary)} total)`,
        `${path}、表示対象${count}件（全${directoryTotals.get(summary)}件）`);
      const badge = summary.querySelector('.tree-count');
      badge.textContent = String(count); badge.title = description;
      summary.setAttribute('aria-label', description);
    }
    let count = 0;
    visibleRules = [];
    for (const rule of rules) {
      const all = rows.get(rule);
      const matched = all.filter(row => matches(row));
      count += matched.length;
      if (matched.length) visibleRules.push(rule);
      const last = Math.max(0, Math.ceil(matched.length / 20) - 1);
      const p = Math.min(pages.get(rule) || 0, last);
      pages.set(rule, p);
      const onPage = new Set(matched.slice(p * 20, (p + 1) * 20));
      all.forEach(row => { row.hidden = !onPage.has(row); });
      rule.querySelector('[data-match-count]').hidden = matched.length === all.length;
      rule.querySelector('[data-match-count]').textContent = `${matched.length} / ${all.length}`;
      rule.querySelector('[data-occ-pager]').hidden = matched.length <= 20;
      rule.querySelector('[data-occ-prev]').disabled = p === 0;
      rule.querySelector('[data-occ-next]').disabled = p === last;
      rule.querySelector('[data-occ-status]').textContent = `${matched.length ? p * 20 + 1 : 0}-${Math.min((p + 1) * 20, matched.length)} / ${matched.length}`;
    }
    const last = Math.max(0, Math.ceil(visibleRules.length / 20) - 1);
    page = Math.min(page, last);
    rules.forEach(rule => { const i = visibleRules.indexOf(rule); rule.hidden = i < page * 20 || i >= (page + 1) * 20; });
    root.querySelector('[data-report-status]').textContent = choose(
      `${visibleRules.length} / ${rules.length} finding groups; ${count} / ${Array.from(rows.values()).reduce((n,r) => n+r.length,0)} findings match the current view.`,
      `表示対象：${visibleRules.length} / ${rules.length}グループ、${count} / ${Array.from(rows.values()).reduce((n,r) => n+r.length,0)}件`);
    const empty = root.querySelector('[data-empty]');
    empty.hidden = count !== 0 || rules.length === 0;
    const selectedRows = Array.from(rows.values()).flat().filter(row => row.dataset.file === fileFilter.value);
    empty.textContent = fileFilter.value && selectedRows.length ? choose(
      `This file has ${selectedRows.length} findings hidden by the current filters. Review the view, search and other filters to display them.`,
      `このファイルの${selectedRows.length}件は現在の条件で非表示です。「表示対象」や検索などの条件を見直してください。`) : choose(
      'No findings match these filters. Clear the filters to see the full report.',
      '条件に一致する検出はありません。条件を解除すると全体の結果を確認できます。');
    root.querySelector('[data-group-pager]').hidden = visibleRules.length <= 20;
    root.querySelector('[data-prev]').disabled = page === 0;
    root.querySelector('[data-next]').disabled = page === last;
    root.querySelector('[data-page]').textContent = `${visibleRules.length ? page * 20 + 1 : 0}-${Math.min((page + 1) * 20, visibleRules.length)} / ${visibleRules.length}`;
  }
  function reset() { if (showTests) showTests.checked = true; mode.value = 'all'; search.value = ''; severity.value = ''; risk.value = ''; ruleFilter.value = ''; fileFilter.value = ''; page = 0; pages.clear(); }
  controls.hidden = false;
  controls.addEventListener('input', () => {
    if (severity.value === 'info' || risk.value === 'quantum-safe') mode.value = 'all';
    page = 0; pages.clear(); refresh();
  });
  function activateTab(occurrence, key, focus = false) {
    if (!occurrence) return;
    const tabs = Array.from(occurrence.querySelectorAll('[data-occ-tab]'));
    if (!tabs.length) return;
    for (const tab of tabs) {
      const selected = tab.dataset.occTab === key;
      tab.setAttribute('aria-selected', String(selected));
      tab.tabIndex = selected ? 0 : -1;
      const panel = document.getElementById(tab.getAttribute('aria-controls'));
      if (panel && occurrence.contains(panel)) panel.hidden = !selected;
      if (selected && focus) tab.focus();
    }
  }
  for (const occurrence of root.querySelectorAll('[data-finding-id]')) {
    const list = occurrence.querySelector('[data-occ-tabs]');
    if (!list) continue;
    list.hidden = false;
    list.setAttribute('role', 'tablist');
    list.setAttribute('aria-label', choose('Finding sections', '検出箇所の情報'));
    for (const tab of list.querySelectorAll('[data-occ-tab]')) {
      tab.setAttribute('role', 'tab');
      const panel = document.getElementById(tab.getAttribute('aria-controls'));
      if (!panel || !occurrence.contains(panel)) continue;
      panel.setAttribute('role', 'tabpanel');
      panel.setAttribute('aria-labelledby', tab.id);
      tab.addEventListener('click', () => activateTab(occurrence, tab.dataset.occTab));
      tab.addEventListener('keydown', event => {
        if (event.altKey || event.ctrlKey || event.metaKey) return;
        const tabs = Array.from(list.querySelectorAll('[data-occ-tab]'));
        const i = tabs.indexOf(tab);
        const next = {ArrowLeft: (i + tabs.length - 1) % tabs.length,
          ArrowRight: (i + 1) % tabs.length, Home: 0, End: tabs.length - 1}[event.key];
        if (next === undefined) return;
        event.preventDefault();
        activateTab(occurrence, tabs[next].dataset.occTab, true);
      });
    }
    activateTab(occurrence, 'overview');
  }
  const copying = new WeakSet();
  async function copyAfter(button) {
    if (copying.has(button)) return;
    const example = button.closest('.reference-example');
    const before = Boolean(button.dataset.copyBefore);
    const scope = button.parentElement || example;
    const after = scope?.querySelector(before ? '[data-reference-before]' : '[data-reference-after]');
    const status = scope?.querySelector('[data-copy-status]');
    if (!after || !status || after.id !== (before ? button.dataset.copyBefore : button.dataset.copyAfter)) return;
    const code = after.querySelector('code');
    if (!code) return;
    copying.add(button);
    button.setAttribute('aria-busy', 'true');
    status.textContent = '';
    try {
      if (!window.isSecureContext || !navigator.clipboard?.writeText) throw new Error('clipboard unavailable');
      await navigator.clipboard.writeText(code.textContent);
      status.textContent = before ? choose('Before example copied.', '変更前の参考例をコピーしました。') : choose('After example copied.', '変更後の参考例をコピーしました。');
    } catch {
      let manual = scope.querySelector('[data-manual-copy]');
      try {
        if (!manual) {
          manual = document.createElement('textarea');
          manual.setAttribute('data-manual-copy', '');
          manual.setAttribute('readonly', '');
          manual.setAttribute('aria-label', before ? choose('Manual copy: before example only', '手動コピー：変更前の参考例だけ') : choose('Manual copy: after example only', '手動コピー：変更後の参考例だけ'));
          manual.setAttribute('aria-describedby', status.id);
          manual.id = after.id + '-manual';
          after.after(manual);
        }
        manual.value = code.textContent;
        after.hidden = true;
        manual.focus();
        manual.select();
        status.textContent = choose(
          'Copy unavailable or denied. The manual-copy field contains the complete after example and is selected. Press Ctrl+C or Command+C.',
          'コピーを利用できないか、許可されませんでした。手動コピー欄の変更後全文を選択しました。Ctrl+CまたはCommand+Cでコピーしてください。');
      } catch {
        (manual || after).focus();
        status.textContent = choose(
          'Copy unavailable or denied. Select the complete after example in the manual-copy field or code block, then copy it manually.',
          'コピーを利用できないか、許可されませんでした。手動コピー欄またはコード欄で変更後の全文を選択し、手動でコピーしてください。');
      }
    } finally {
      if (before) status.textContent = status.textContent.replaceAll('after example', 'before example').replaceAll('変更後', '変更前');
      copying.delete(button);
      button.setAttribute('aria-busy', 'false');
    }
  }
  root.addEventListener('click', event => {
    const link = event.target.closest('a');
    if (link && root.contains(link) && link.matches('a')) {
      if (event.button > 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      if (link.matches('[data-rule-help]') && openRule(link)) { event.preventDefault(); return; }
      if (link.matches('[data-tree-clear]')) { event.preventDefault(); reset(); refresh(); return; }
      if (dialog?.contains(link)) {
        event.preventDefault();
        const hash = link.getAttribute('href');
        ruleOpener = null; dialog.close();
        // A same-hash navigation emits no hashchange event.
        if (location.hash === hash) revealHash();
        else location.hash = hash;
      }
      if (link.getAttribute('href') === location.hash) { event.preventDefault(); revealHash(); return; }
      return;
    }
    const button = event.target.closest('button');
    if (!button || !root.contains(button)) return;
    if (button.matches('[data-copy-after], [data-copy-before]')) { copyAfter(button); return; }
    if (button.matches('[data-tree-file], [data-tree-clear]')) {
      fileFilter.value = button.dataset.treeFile || ''; page = 0; pages.clear();
    } else if (button.matches('[data-reset]')) reset();
    else if (button.matches('[data-prev]')) page--;
    else if (button.matches('[data-next]')) page++;
    else if (button.matches('[data-occ-prev], [data-occ-next]')) {
      const rule = button.closest('[data-rule]');
      pages.set(rule, (pages.get(rule) || 0) + (button.matches('[data-occ-next]') ? 1 : -1));
    } else return;
    refresh();
  });
  function revealHash() {
    let id;
    try { id = decodeURIComponent(location.hash.slice(1)); } catch { return; }
    let target = document.getElementById(id);
    if (target && target.dataset.anchorAlias) target = document.getElementById(target.dataset.anchorAlias) || target;
    if (!target || !root.contains(target)) return;
    const rule = target.closest('[data-rule]');
    if (!rule) {
      for (let element = target; element && element !== root; element = element.parentElement) {
        if (element.tagName === 'DETAILS') element.open = true;
      }
      target.focus();
      target.scrollIntoView({block: 'nearest'});
      return;
    }
    reset();
    page = Math.floor(rules.indexOf(rule) / 20);
    const occurrence = target.closest('[data-finding-id]');
    if (occurrence) pages.set(rule, Math.floor(rows.get(rule).indexOf(occurrence) / 20));
    refresh();
    const panel = target.closest('[data-occ-panel]');
    if (panel) activateTab(occurrence, panel.dataset.occPanel);
    for (let element = target; element && element !== root; element = element.parentElement) {
      if (element.tagName === 'DETAILS') element.open = true;
    }
    (target.querySelector('summary') || target).focus();
    target.scrollIntoView({block: 'nearest'});
  }
  // Print the full report, then restore the reader's open/closed state.
  let beforePrint = null;
  window.addEventListener('beforeprint', () => {
    if (beforePrint) return;
    beforePrint = Array.from(root.querySelectorAll('details'), detail => [detail, detail.open]);
    beforePrint.forEach(([detail]) => { detail.open = true; });
  });
  window.addEventListener('afterprint', () => {
    if (!beforePrint) return;
    beforePrint.forEach(([detail, open]) => { detail.open = open; });
    beforePrint = null;
  });
  const fields = {'data-mode': mode, 'data-search': search, 'data-severity': severity,
    'data-risk': risk, 'data-rule-filter': ruleFilter, 'data-file-filter': fileFilter};
  root.addEventListener('pqc-report-capture', event => {
    Object.assign(event.detail, {tabs: Array.from(root.querySelectorAll('[data-occ-tab][aria-selected=\"true\"]'), tab => tab.id), panels: [controls.open, tree?.open], showTests: showTests?.checked, page, pages: rules.map(rule => [rule.id, pages.get(rule) || 0]),
      fields: Object.fromEntries(Object.entries(fields).map(([key, input]) => [key, input.value]))});
  });
  root.addEventListener('pqc-report-restore', event => {
    const state = event.detail;
    if (!state.fields) return;
    Object.entries(fields).forEach(([key, input]) => { input.value = state.fields[key]; });
    if (state.panels) panels(...state.panels);
    if (showTests && typeof state.showTests === 'boolean') showTests.checked = state.showTests;
    page = state.page;
    pages.clear();
    for (const [id, p] of state.pages) {
      const rule = rules.find(rule => rule.id === id);
      if (rule) pages.set(rule, p);
    }
    for (const id of state.tabs || []) {
      const tab = document.getElementById(id);
      if (tab && root.contains(tab)) activateTab(tab.closest('[data-finding-id]'), tab.dataset.occTab);
    }
    refresh();
  });
  window.addEventListener('hashchange', revealHash);
  refresh();
  if (location.hash) {
    const initialHash = location.hash;
    revealHash();
    let initialAlias;
    try { initialAlias = document.getElementById(decodeURIComponent(initialHash.slice(1))); } catch { /* malformed fragment already ignored */ }
    if (initialAlias?.dataset.anchorAlias) {
      const restoreInitialAliasFocus = () => window.requestAnimationFrame(() => {
        // Native fragment navigation can run after the synchronous reveal.
        // Restore only its lost focus, never a control the reader has chosen.
        if (location.hash === initialHash && (document.activeElement === document.body || document.activeElement === initialAlias)) revealHash();
      });
      if (document.readyState === 'complete') restoreInitialAliasFocus();
      else window.addEventListener('load', restoreInitialAliasFocus, {once: true});
    }
  }
  }
  document.addEventListener('pqc-report-view', event => initialize(event.detail));
  initialize(document.querySelector('[data-compact-report]'));
})();
