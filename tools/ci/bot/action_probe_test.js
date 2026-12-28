const assert = require('assert')
const { matchesDigAck, matchesBlockChange, matchesMultiBlockChange } = require('./action_probe')
const pos = { x: -10, y: 63, z: 5 }
const ok = { location: pos, status: 2, successful: true, block: 0 }
assert(matchesDigAck(ok, pos))
// rs-191: on the 20-mod hybrid the ack carries the REMAPPED air state (9),
// not vanilla 0 -- a valid ack may carry any block value.
assert(matchesDigAck({ ...ok, block: 9 }, pos))
for (const bad of [null, { ...ok, successful: false }, { ...ok, status: 0 }, { ...ok, location: { ...pos, x: 10 } }]) {
  assert(!matchesDigAck(bad, pos))
}
console.log('action acknowledgement filter passed')

// block_change: with the pre-dig state, a DIFFERENT type is the landed write
// (rs-191: "air" is remapped on hybrids, type 0 is not the only air signal).
assert(matchesBlockChange({ location: pos, type: 0 }, pos, 9))
assert(matchesBlockChange({ location: pos, type: 9 }, pos, 8))
assert(!matchesBlockChange({ location: pos, type: 9 }, pos, 9), 'same state = resend, not a change')
assert(!matchesBlockChange({ location: { ...pos, x: 10 }, type: 0 }, pos, 9))
assert(matchesBlockChange({ location: pos, type: 9 }, pos), 'no pre-state = any change at our position')
assert(matchesMultiBlockChange({ chunkCoordinates: { x: -1, y: 3, z: 0 }, records: [(6 << 8) | (5 << 4) | 15] }, pos))
assert(!matchesMultiBlockChange({ chunkCoordinates: { x: -1, y: 3, z: 0 }, records: [(1 << 12) | (6 << 8) | (5 << 4) | 15] }, pos))
