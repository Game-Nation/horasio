'use strict'
const assert = require('node:assert/strict')
const { updatePosition, advance } = require('../tools/ci/bot/protocol_motion')
const p = { x: 1, y: 2, z: 3, yaw: 4, pitch: 5, flags: 0 }
assert.deepEqual(updatePosition(null, p), { x: 1, y: 2, z: 3, yaw: 4, pitch: 5 })
assert.deepEqual(updatePosition(p, { ...p, flags: 31 }), { x: 2, y: 4, z: 6, yaw: 8, pitch: 10 })
assert.throws(() => updatePosition(null, { ...p, flags: 1 }))
assert.throws(() => updatePosition(p, { ...p, x: NaN }))
let point = p
for (let i = 0; i < 40; i++) point = advance(point, i)
assert.ok(Math.abs(point.x - p.x) < 1e-9)
console.log('protocol motion tests passed; not a gameplay or network test')
