const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {elapsed, idleState, eventsToday, fmt, validBestHistory} = require('../site/status/heartbeat.js');
const snapshot = require('../site/status/heartbeat.json');
const page = readFileSync(require('node:path').join(__dirname, '../site/index.html'), 'utf8');
const now = Date.parse('2026-12-14T13:00:00Z');
assert.equal(idleState('2026-12-14T12:29:59Z', null, now), 'idle');
assert.equal(idleState('2026-12-14T12:30:00Z', null, now), 'recent');
assert.equal(idleState('2026-12-14T10:00:00Z', '2026-12-14T12:59:00Z', now), 'recent');
assert.equal(idleState(null, null, now), 'unknown');
assert.equal(idleState('2026-12-15T00:00:00Z', null, now), 'unknown');
assert.equal(elapsed('2026-12-14T11:45:00Z', now), '1 h 15 min');
assert.equal(elapsed(null, now), 'necunoscut');
assert.equal(fmt(null), 'nemăsurat');
assert.equal(fmt(0), '0');
assert.deepEqual(snapshot.best_history, []);
for (const id of ['best-empty', 'best-chart', 'best-table-wrap', 'best-table']) {
  assert.ok(page.includes('id="hb-' + id + '"'), 'status page is missing hb-' + id);
}
const best = {
  scope:'product', kept:true, benchmark_id:'owner-pack-30-v1', date:'2026-12-04',
  commit:'a'.repeat(40), run_url:'https://github.com/iZentric/horasio/actions/runs/12345',
  cpu_host_pct:25, rss_mb:2400, tick_p50_ms:10, tick_p95_ms:35, gc_max_ms:12
};
const later = {...best, date:'2026-12-05', commit:'b'.repeat(40)};
assert.equal(validBestHistory(null).length, 0);
assert.deepEqual(validBestHistory([
  later,
  best,
  {...best, scope:'exploratory', benchmark_id:'public-subset'},
  {...best, scope:'synthetic', benchmark_id:'smoke'},
  {...best, benchmark_id:'other-benchmark'},
  {...best, date:'2026-02-30'},
  {...best, tick_p95_ms:-1},
  {...best, run_url:'https://example.com/not-a-run'}
]), [best, later]);
const groups = eventsToday([
  {at:'2026-12-14T12:59:00Z', type:'blocked', reason:'lipsește profilul'},
  {at:'2026-12-13T12:59:00Z', type:'blocked', reason:'ieri'},
  {at:'2026-12-14T14:00:00Z', type:'shipped', reason:'viitor'},
  {at:'2026-12-14T12:00:00Z', type:'toString', reason:'invalid'}
], now);
assert.equal(groups.blocked.length, 1);
assert.equal(groups.shipped.length, 0);
console.log('heartbeat logic: all tests passed');
