const assert = require('node:assert/strict')
const { EventEmitter } = require('node:events')
const { normalizeVelocity, installVelocityCompatibility } = require('../tools/ci/bot/velocity_compat')
const client = new EventEmitter()
let observed
// Model Mineflayer's existing listener: adapter has to run first.
client.on('entity_velocity', p => { observed = [p.velocityX, p.velocityY, p.velocityZ] })
installVelocityCompatibility(client)
client.emit('entity_velocity', {entityId: 1, velocity: {x: -123, y: 456, z: 0}})
assert.deepEqual(observed, [-123, 456, 0])
const alreadyFlat = {velocityX: 1, velocityY: 2, velocityZ: 3}
assert.equal(normalizeVelocity(alreadyFlat), alreadyFlat)
assert.deepEqual(alreadyFlat, {velocityX: 1, velocityY: 2, velocityZ: 3})
const mixed = {velocityX: 7, velocity: {x: 4, y: 5, z: 6}}
normalizeVelocity(mixed)
assert.deepEqual([mixed.velocityX, mixed.velocityY, mixed.velocityZ], [7, 5, 6])
const invalid = {velocity: {x: NaN, y: 2, z: 3}}
normalizeVelocity(invalid)
assert.equal(invalid.velocityX, undefined)
console.log('velocity compatibility: ordering, numeric components, old packets and invalid inputs passed')
