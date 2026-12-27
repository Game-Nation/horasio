const assert = require('assert')
const { matchesDigAck, matchesBlockChange, matchesMultiBlockChange } = require('./action_probe')
const pos = { x: -10, y: 63, z: 5 }
const ok = { location: pos, status: 2, successful: true, block: 0 }
assert(matchesDigAck(ok, pos))
for (const bad of [null, { ...ok, successful: false }, { ...ok, status: 0 }, { ...ok, block: 1 }, { ...ok, location: { ...pos, x: 10 } }]) {
  assert(!matchesDigAck(bad, pos))
}
console.log('action acknowledgement filter passed')

assert(matchesBlockChange({ location: pos, type: 0 }, pos))
assert(!matchesBlockChange({ location: pos, type: 9 }, pos))
assert(matchesMultiBlockChange({ chunkCoordinates: { x: -1, y: 3, z: 0 }, records: [(6 << 8) | (5 << 4) | 15] }, pos))
assert(!matchesMultiBlockChange({ chunkCoordinates: { x: -1, y: 3, z: 0 }, records: [(1 << 12) | (6 << 8) | (5 << 4) | 15] }, pos))
