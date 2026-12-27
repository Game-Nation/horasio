// Optional repeatable test motion. It does not seed Minecraft or Mineflayer.
function motionRandom (seed, shard) {
  if (seed === undefined || seed === '') return Math.random
  let state = 2166136261
  for (const c of String(seed) + ':' + String(shard)) {
    state = Math.imul(state ^ c.charCodeAt(0), 16777619) >>> 0
  }
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = state
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}
module.exports = { motionRandom }
