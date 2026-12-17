/* A static snapshot plus a live view of the public branch. Never treat a poll
   or the snapshot's generation time as work or a measurement. */
(function (root) {
  'use strict';
  const BRANCH = 'arena/2d96bd1f-horasio';
  const API = 'https://api.github.com/repos/iZentric/horasio';
  const snapshotUrl = API + '/contents/site/status/heartbeat.json?ref=' + encodeURIComponent(BRANCH);
  const commitUrl = API + '/commits/' + encodeURIComponent(BRANCH);
  const time = value => { const n = Date.parse(value); return Number.isFinite(n) ? n : null; };
  const elapsed = (value, now) => {
    const t = time(value);
    if (t === null || t > now + 60000) return 'necunoscut';
    const m = Math.floor(Math.max(0, now - t) / 60000);
    return m < 60 ? m + ' min' : Math.floor(m / 60) + ' h ' + (m % 60) + ' min';
  };
  function idleState(activity, measurement, now) {
    const times = [activity, measurement].map(time).filter(t => t !== null && t <= now + 60000);
    if (!times.length) return 'unknown';
    return now - Math.max(...times) > 30 * 60000 ? 'idle' : 'recent';
  }
  function eventsToday(events, now) {
    const day = new Date(now).toISOString().slice(0, 10);
    const result = { shipped: [], reverted: [], blocked: [] };
    for (const event of Array.isArray(events) ? events : []) {
      const t = time(event.at);
      if (t !== null && t <= now && new Date(t).toISOString().slice(0, 10) === day &&
          Object.hasOwn(result, event.type) && typeof event.reason === 'string') result[event.type].push(event);
    }
    return result;
  }
  const fmt = value => typeof value === 'number' && Number.isFinite(value) && value >= 0 ? String(value) : 'nemăsurat';
  const BEST_METRICS = [
    ['cpu_host_pct', 'CPU (% din host)', '%'],
    ['rss_mb', 'RSS proces server', 'MB'],
    ['tick_p50_ms', 'Tick p50', 'ms'],
    ['tick_p95_ms', 'Tick p95', 'ms'],
    ['gc_max_ms', 'Pauza GC maximă', 'ms']
  ];
  function validBestHistory(entries) {
    if (!Array.isArray(entries)) return [];
    const out = [];
    let benchmark = null;
    for (const row of entries) {
      const date = row && typeof row.date === 'string' && /^[0-9]{4}-[0-9]{2}-[0-9]{2}$/.test(row.date)
        ? new Date(row.date + 'T00:00:00.000Z') : null;
      if (!row || row.scope !== 'product' || row.kept !== true ||
          typeof row.benchmark_id !== 'string' || !row.benchmark_id ||
          !date || !Number.isFinite(date.getTime()) || date.toISOString().slice(0, 10) !== row.date ||
          typeof row.commit !== 'string' || !/^[0-9a-f]{7,40}$/i.test(row.commit) ||
          typeof row.run_url !== 'string' ||
          !/^https:\/\/github\.com\/iZentric\/horasio\/actions\/runs\/[0-9]+$/.test(row.run_url) ||
          BEST_METRICS.some(([key]) => typeof row[key] !== 'number' || !Number.isFinite(row[key]) || row[key] < 0)) continue;
      if (benchmark === null) benchmark = row.benchmark_id;
      if (row.benchmark_id === benchmark) out.push(row);
    }
    return out.sort((a, b) => a.date.localeCompare(b.date) || a.commit.localeCompare(b.commit));
  }
  if (typeof module !== 'undefined' && module.exports) module.exports = { elapsed, idleState, eventsToday, fmt, validBestHistory };
  if (typeof document === 'undefined') return;
  const $ = id => document.getElementById('hb-' + id);
  let data = null, commit = null, fetchError = false, renderedBestHistory = null;
  function svgElement(name, attrs) {
    const element = document.createElementNS('http://www.w3.org/2000/svg', name);
    for (const [key, value] of Object.entries(attrs || {})) element.setAttribute(key, String(value));
    return element;
  }
  function renderBestHistory(entries) {
    const root = $('best-chart'), empty = $('best-empty');
    const wrap = $('best-table-wrap'), body = $('best-table');
    if (!root || !empty || !wrap || !body) return;
    const rows = validBestHistory(entries);
    root.replaceChildren(); body.replaceChildren();
    if (!rows.length) {
      root.hidden = true; wrap.hidden = true; empty.hidden = false;
      return;
    }
    root.hidden = false; wrap.hidden = false; empty.hidden = true;
    for (const [key, label, unit] of BEST_METRICS) {
      const panel = document.createElement('div'); panel.className = 'hb-best-panel';
      const heading = document.createElement('strong'); heading.textContent = label;
      panel.appendChild(heading);
      const chart = svgElement('svg', {viewBox:'0 0 640 132', role:'img', 'aria-label':label + ' over time; lower is better'});
      const max = Math.max(1, ...rows.map(row => row[key]));
      const left = 46, right = 622, top = 14, bottom = 94;
      chart.appendChild(svgElement('line', {x1:left, y1:bottom, x2:right, y2:bottom, stroke:'#526170', 'stroke-width':1}));
      const values = rows.map((row, i) => {
        const x = rows.length === 1 ? (left + right) / 2 : left + (right - left) * i / (rows.length - 1);
        const y = bottom - row[key] / max * (bottom - top);
        return {row, x, y};
      });
      if (values.length > 1) {
        chart.appendChild(svgElement('polyline', {
          points: values.map(point => point.x.toFixed(1) + ',' + point.y.toFixed(1)).join(' '),
          fill:'none', stroke:'#6db8ff', 'stroke-width':2
        }));
      }
      for (const point of values) {
        const dot = svgElement('circle', {cx:point.x, cy:point.y, r:4, fill:'#4ade80'});
        const title = svgElement('title', {});
        title.textContent = point.row.date + ' · ' + point.row.commit.slice(0, 8) + ' · ' + point.row[key] + ' ' + unit;
        dot.appendChild(title); chart.appendChild(dot);
        const tick = svgElement('text', {x:point.x, y:116, 'text-anchor':'middle', fill:'#b9c5d3', 'font-size':10});
        tick.textContent = point.row.date.slice(5) + ' / ' + point.row.commit.slice(0, 7);
        chart.appendChild(tick);
      }
      const topLabel = svgElement('text', {x:2, y:top + 4, fill:'#8a98a8', 'font-size':10});
      topLabel.textContent = max.toFixed(1) + ' ' + unit;
      chart.appendChild(topLabel);
      panel.appendChild(chart); root.appendChild(panel);
    }
    for (const row of rows) {
      const tr = document.createElement('tr');
      const date = document.createElement('td'); date.textContent = row.date; tr.appendChild(date);
      const commitCell = document.createElement('td'); commitCell.textContent = row.commit.slice(0, 8); tr.appendChild(commitCell);
      const sourceCell = document.createElement('td');
      const link = document.createElement('a'); link.href = row.run_url; link.rel = 'noopener';
      link.textContent = 'run'; sourceCell.appendChild(link); tr.appendChild(sourceCell);
      for (const [key] of BEST_METRICS) {
        const cell = document.createElement('td'); cell.textContent = row[key].toFixed(2); tr.appendChild(cell);
      }
      body.appendChild(tr);
    }
  }
  function display() {
    const now = Date.now();
    if (!data) { $('state').textContent = 'Nu știm încă ce se întâmplă'; $('state').className = 'hb-status hb-unknown'; return; }
    const task = data.task || {}, activity = data.last_activity || {}, measure = data.last_measurement || {};
    const state = idleState(activity.at, measure.at, now);
    $('state').textContent = state === 'idle' ? 'IDLE >30 min · Nicio activitate notată' : state === 'recent' ? 'Activitate notată recent' : 'Nu avem activitate notată';
    $('state').className = 'hb-status ' + (state === 'idle' ? 'hb-idle' : state === 'recent' ? 'hb-recent' : 'hb-unknown');
    $('task').textContent = (Number.isInteger(task.item) && task.item >= 1 && task.item <= 5 ? 'Pasul ' + task.item + ' din 5: ' : '') + (task.step || 'necunoscut');
    $('activity').textContent = elapsed(activity.at, now) + ' · ' + (activity.description || 'neînregistrată');
    const ms = v => typeof v === 'number' && Number.isFinite(v) && v >= 0 ? fmt(v) + ' ms' : 'nu a fost măsurată';
    $('speed').textContent = 'Mediana: ' + ms(measure.mspt_p50) + ' · p95: ' + ms(measure.mspt_p95);
    $('tps').textContent = typeof measure.tps === 'number' ? fmt(measure.tps) + ' TPS' : 'Nu a fost măsurat';
    $('ram').textContent = typeof measure.ram_mb === 'number' ? fmt(measure.ram_mb) + ' MB · procesul serverului' : 'Nu a fost măsurată';
    $('measurement-time').textContent = measure.at ? (measure.timestamp_kind || 'măsurare') + ': ' + measure.at + ' · acum ' + elapsed(measure.at, now) + ' · ' + (measure.description || '') : 'Nicio măsurare înregistrată';
    const link = $('measurement-source');
    if (typeof measure.source === 'string' && /^https:\/\/github\.com\//.test(measure.source)) { link.href = measure.source; link.hidden = false; } else link.hidden = true;
    $('commit').textContent = commit && commit.date ? elapsed(commit.date, now) + ' · ' + commit.sha.slice(0, 8) : 'Nu putem verifica acum pe GitHub';
    const grouped = eventsToday(data.events, now);
    for (const key of ['shipped', 'reverted', 'blocked']) {
      $(key).textContent = grouped[key].length + (grouped[key].length ? ' — ' + grouped[key].map(e => e.reason).join('; ') : ' — nimic notat');
    }
    const rows = $('curve'); rows.replaceChildren();
    const curve = Array.isArray(data.daily_curve) ? data.daily_curve : [];
    for (const row of curve) {
      const tr = document.createElement('tr');
      for (const v of [row.date, row.ours_mspt, row.ours_ram_mb, row.reference_name, row.reference_mspt, row.reference_ram_mb]) {
        const td = document.createElement('td'); td.textContent = typeof v === 'number' ? fmt(v) : (typeof v === 'string' && v ? v : 'nemăsurat'); tr.appendChild(td);
      }
      rows.appendChild(tr);
    }
    $('curve-empty').hidden = curve.length > 0;
    $('curve-table').hidden = curve.length === 0;
    if (data.best_history !== renderedBestHistory) {
      renderBestHistory(data.best_history);
      renderedBestHistory = data.best_history;
    }
    $('snapshot').textContent = 'Ultima actualizare a datelor: ' + (data.updated_at || 'nu știm') + (fetchError ? ' · Nu putem verifica GitHub acum; arătăm ultima copie disponibilă' : '') + '. Nu vedem automat fiecare activitate. Avertismentul se bazează doar pe ce a fost notat; fișierul se actualizează manual.';
  }
  async function refresh() {
    try {
      const [snapshot, c] = await Promise.allSettled([
        fetch(snapshotUrl, {cache: 'no-store', headers: {'Accept':'application/vnd.github.raw+json'}}).then(r => { if (!r.ok) throw Error(r.status); return r.json(); }),
        fetch(commitUrl, {cache: 'no-store'}).then(r => { if (!r.ok) throw Error(r.status); return r.json(); })
      ]);
      if (snapshot.status === 'fulfilled' && snapshot.value.version === 1) { data = snapshot.value; fetchError = false; }
      else {
        fetchError = true;
        if (!data) { const r = await fetch('/status/heartbeat.json', {cache:'no-store'}); if (r.ok) data = await r.json(); }
      }
      commit = c.status === 'fulfilled' && c.value.commit && c.value.commit.committer ? {date: c.value.commit.committer.date, sha: c.value.sha} : null;
    } catch (_) { fetchError = true; }
    display();
  }
  refresh(); setInterval(refresh, 10 * 60 * 1000); setInterval(display, 1000);
})(typeof globalThis === 'undefined' ? this : globalThis);
