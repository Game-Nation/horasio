'use strict'

// minecraft-data 3.120.0 exposes 1.16.5 entity_velocity as {velocity:{x,y,z}},
// while Mineflayer 4.20.1's entities plugin reads velocityX/Y/Z. Adapt the
// decoded packet BEFORE Mineflayer sees it; never invent or clamp velocity.
function normalizeVelocity (packet) {
  if (!packet || !packet.velocity || typeof packet.velocity !== 'object') return packet
  const v = packet.velocity
  if (!['x', 'y', 'z'].every(k => Number.isFinite(v[k]))) return packet
  for (const [flat, axis] of [['velocityX', 'x'], ['velocityY', 'y'], ['velocityZ', 'z']]) {
    if (packet[flat] === undefined) packet[flat] = v[axis]
  }
  return packet
}

function installVelocityCompatibility (client) {
  client.prependListener('entity_velocity', normalizeVelocity)
}

module.exports = { normalizeVelocity, installVelocityCompatibility }
