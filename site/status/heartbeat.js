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
  if (typeof module !== 'undefined' && module.exports) module.exports = { elapsed, idleState, eventsToday, fmt };
  if (typeof document === 'undefined') return;
  const $ = id => document.getElementById('hb-' + id);
  let data = null, commit = null, fetchError = false;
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
