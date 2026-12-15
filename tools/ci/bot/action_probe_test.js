const assert = require('assert')
const { matchesDigAck } = require('./action_probe')
const pos = { x: -10, y: 63, z: 5 }
const ok = { location: pos, status: 2, successful: true, block: 0 }
assert(matchesDigAck(ok, pos))
for (const bad of [null, { ...ok, successful: false }, { ...ok, status: 0 }, { ...ok, block: 1 }, { ...ok, location: { ...pos, x: 10 } }]) {
  assert(!matchesDigAck(bad, pos))
}
console.log('action acknowledgement filter passed')
