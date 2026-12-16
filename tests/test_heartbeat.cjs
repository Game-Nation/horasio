const assert = require('node:assert/strict');
const {elapsed, idleState, eventsToday, fmt} = require('../site/status/heartbeat.js');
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
const groups = eventsToday([
  {at:'2026-12-14T12:59:00Z', type:'blocked', reason:'lipsește profilul'},
  {at:'2026-12-13T12:59:00Z', type:'blocked', reason:'ieri'},
  {at:'2026-12-14T14:00:00Z', type:'shipped', reason:'viitor'},
  {at:'2026-12-14T12:00:00Z', type:'toString', reason:'invalid'}
], now);
assert.equal(groups.blocked.length, 1);
assert.equal(groups.shipped.length, 0);
console.log('heartbeat logic: all tests passed');
