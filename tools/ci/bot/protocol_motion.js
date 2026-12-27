'use strict'
// Diagnostic synthetic motion only. No terrain, collision, actions or client mods.
// Preserve server teleports and relative-coordinate flags; never infer terrain.
function updatePosition (old, p) {
  const flags = Number(p.flags)
  if (!Number.isInteger(flags) || !['x', 'y', 'z', 'yaw', 'pitch'].every(k => Number.isFinite(p[k]))) throw new Error('invalid position')
  if (!old && (flags & 31)) throw new Error('relative first position')
  const prev = old || { x: 0, y: 0, z: 0, yaw: 0, pitch: 0 }
  const result = {}
  for (const [key, bit] of [['x', 1], ['y', 2], ['z', 4], ['yaw', 8], ['pitch', 16]]) result[key] = p[key] + ((flags & bit) ? prev[key] : 0)
  return result
}
function advance (p, step) {
  // Tiny bounded back-and-forth displacement; server may correct it. This is
  // intentionally not a physics or gameplay implementation.
  return { ...p, x: p.x + ((step % 40 < 20) ? 0.04 : -0.04) }
}
module.exports = { updatePosition, advance }
