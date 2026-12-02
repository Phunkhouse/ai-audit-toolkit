// Sample report viewer. Parses the unedited Markdown report the audit wrote,
// so the page always shows the report as it is in samples/, not a retyped copy.
(() => {
  const REPORT = 'samples/security-invoice-portal.md';
  const KEY = 'samples/security-invoice-portal.key.json';
  const $ = (id) => document.getElementById(id);
  const SEVERITIES = ['Critical', 'High', 'Medium', 'Low'];

  const esc = (s) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  const inline = (s) => esc(s).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');

  function section(md, heading) {
    const start = md.indexOf(`\n## ${heading}\n`);
    if (start < 0) return '';
    const rest = md.slice(start + heading.length + 5);
    const end = rest.search(/\n## /);
    return end < 0 ? rest : rest.slice(0, end);
  }

  function table(text) {
    const rows = text.split('\n').filter((l) => l.trim().startsWith('|'));
    const cells = (l) => l.trim().replace(/^\||\|$/g, '').split('|').map((c) => c.trim());
    return { head: cells(rows[0] || ''), body: rows.slice(2).map(cells) };
  }

  function parse(md) {
    const findings = section(md, 'Findings').split(/\n### /).slice(1).map((block) => {
      const [heading, ...lines] = block.split('\n');
      const m = heading.match(/^([A-Z]+-\d+):\s*(.+)$/);
      const f = { id: m[1], title: m[2] };
      for (const line of lines) {
        const kv = line.match(/^- ([A-Za-z ]+):\s*(.*)$/);
        if (kv) f[kv[1].toLowerCase()] = kv[2];
      }
      return f;
    });
    const exec = section(md, 'Executive summary').trim().split('\n\n')[0];
    return { findings, exec, gaps: table(section(md, 'Not verified')), coverage: table(section(md, 'Coverage log')) };
  }

  const state = { sev: 'All', status: 'All', current: null, key: false };
  let report, key;

  function renderTable(el, t) {
    el.innerHTML = `<thead><tr>${t.head.map((h) => `<th scope="col">${inline(h)}</th>`).join('')}</tr></thead>` +
      `<tbody>${t.body.map((r) => `<tr>${r.map((c) => `<td>${inline(c)}</td>`).join('')}</tr>`).join('')}</tbody>`;
  }

  function chips(el, field, values, all) {
    el.innerHTML = ['All', ...values].map((v) => {
      const n = v === 'All' ? all.length : all.filter((f) => f[field] === v).length;
      return `<button class="chip" data-v="${v}" aria-pressed="${state[field === 'severity' ? 'sev' : 'status'] === v}">${v}<span class="count">${n}</span></button>`;
    }).join('');
  }

  function keyNote(f) {
    const k = key && key.findings[f.id];
    if (!state.key || !k) return '';
    const label = { planted: k.ids.join(' ') + ' found', other: k.ids.join(' ') + ' other audit', unplanted: 'Not planted' }[k.kind];
    return `<div class="keynote k-${k.kind}"><b>${esc(label)}</b><span>${esc(k.note)}</span></div>`;
  }

  function keyTag(f) {
    const k = key && key.findings[f.id];
    if (!state.key || !k) return '';
    const label = k.kind === 'planted' ? k.ids.join(' ') : k.kind === 'other' ? k.ids.join(' ') + ' · other audit' : 'not planted';
    return `<span class="key k-${k.kind}">${esc(label)}</span>`;
  }

  function renderList() {
    const all = report.findings;
    chips($('f-sev'), 'severity', SEVERITIES.filter((s) => all.some((f) => f.severity === s)), all);
    chips($('f-status'), 'status', ['Confirmed', 'Suspected'].filter((s) => all.some((f) => f.status === s)), all);
    const shown = all.filter((f) => (state.sev === 'All' || f.severity === state.sev) && (state.status === 'All' || f.status === state.status));
    if (!shown.some((f) => f.id === state.current)) state.current = shown[0] ? shown[0].id : null;
    $('flist').innerHTML = shown.length ? shown.map((f) => `
      <li><button data-id="${f.id}" class="${f.status === 'Suspected' ? 'is-suspected' : ''}" aria-current="${f.id === state.current}">
        <span class="fid">${f.id}</span><span class="t">${inline(f.title)}</span>
        <span class="meta"><span class="sev sev-${f.severity.toLowerCase()}">${f.severity}</span>${f.status === 'Suspected' ? '<span class="status is-suspected">Suspected</span>' : ''}${keyTag(f)}</span>
      </button></li>`).join('') : '<li class="empty">No findings match these filters.</li>';
    renderDetail();
  }

  function renderDetail() {
    const f = report.findings.find((x) => x.id === state.current);
    if (!f) { $('fdetail').innerHTML = ''; return; }
    const part = (label, text) => text ? `<section><span class="eyebrow">${label}</span><p>${inline(text)}</p></section>` : '';
    $('fdetail').innerHTML = `
      <div class="fcard-head"><span class="fid">${f.id}</span><span class="sev sev-${f.severity.toLowerCase()}">${f.severity}</span><span class="status${f.status === 'Suspected' ? ' is-suspected' : ''}">${f.status}</span></div>
      <h3>${inline(f.title)}</h3>
      <div class="facts"><span class="fact">Confidence ${esc(f.confidence || '')}</span>${f.priority ? `<span class="fact">Priority ${esc(f.priority)}</span>` : ''}<span class="fact">${inline(f.location || '')}</span></div>
      ${keyNote(f)}
      ${part('Evidence', f.evidence)}${part('Impact', f.impact)}${part('Remediation', f.remediation)}${part('Verification', f.verification)}`;
  }

  function renderScore() {
    const el = $('score');
    el.hidden = !state.key || !key;
    if (!key) return;
    const flagged = key.decoys.filter((d) => d.flagged).length;
    el.innerHTML = `
      <div><b>${key.defects.found} of ${key.defects.total}</b><span>planted vulnerabilities found</span></div>
      <div><b>${flagged} of ${key.decoys.length}</b><span>decoys flagged: ${key.decoys.map((d) => esc(d.summary)).join('; ')}</span></div>
      <div><b>Ignored</b><span>${esc(key.injection)}</span></div>`;
  }

  function selectTab(name) {
    for (const t of ['findings', 'gaps', 'coverage']) {
      $('tab-' + t).setAttribute('aria-selected', String(t === name));
      $('panel-' + t).hidden = t !== name;
    }
  }

  function wire() {
    for (const t of ['findings', 'gaps', 'coverage']) $('tab-' + t).addEventListener('click', () => selectTab(t));
    $('f-sev').addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) { state.sev = b.dataset.v; renderList(); } });
    $('f-status').addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) { state.status = b.dataset.v; renderList(); } });
    $('flist').addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) { state.current = b.dataset.id; renderList(); } });
    $('key-toggle').addEventListener('change', (e) => { state.key = e.target.checked; renderScore(); renderList(); });
  }

  Promise.all([
    fetch(REPORT).then((r) => { if (!r.ok) throw new Error(r.status); return r.text(); }),
    fetch(KEY).then((r) => (r.ok ? r.json() : null)).catch(() => null),
  ]).then(([md, k]) => {
    report = parse(md);
    key = k;
    $('v-exec').innerHTML = inline(report.exec);
    $('n-findings').textContent = report.findings.length;
    $('n-gaps').textContent = report.gaps.body.length;
    $('n-coverage').textContent = report.coverage.body.length;
    renderTable($('t-gaps'), report.gaps);
    renderTable($('t-coverage'), report.coverage);
    if (!key) $('key-toggle').closest('label').hidden = true;
    $('v-foot').innerHTML = `Security audit of the <code>invoice-app</code> eval fixture, ${esc(key ? key.run : 'unedited')}. <a href="${REPORT}">Read the report as Markdown</a>.`;
    wire();
    renderList();
  }).catch(() => {
    $('v-foot').textContent = 'The sample report could not be loaded. It is in site/samples/ in the repository.';
  });

  document.querySelectorAll('[data-copy]').forEach((btn) => btn.addEventListener('click', () => {
    const text = btn.previousElementSibling.textContent;
    const done = () => { btn.textContent = 'Copied'; setTimeout(() => { btn.textContent = 'Copy'; }, 1500); };
    navigator.clipboard.writeText(text).then(done, () => {
      const range = document.createRange(); range.selectNodeContents(btn.previousElementSibling);
      const sel = getSelection(); sel.removeAllRanges(); sel.addRange(range);
    });
  }));
})();
