// Opt-in gameplay probe for disposable test worlds only. One bot per shard
// digs natural blocks; an acknowledged air block is counted, not just a swing.
function startActionProbe (bots, label) {
  const stats = { label, attempts: 0, confirmed: 0, failed: 0, no_target: 0 }
  let running = true
  let busy = false
  let timer
  async function step () {
    if (!running) return
    const bot = bots.find(b => b.oxiSpawned && !b.endedEarly && b.entity)
    if (!bot || busy) { if (running) timer = setTimeout(step, 20000); return }
    busy = true
    bot.oxiActionBusy = true
    try {
      bot.setControlState('forward', false)
      bot.setControlState('jump', false)
      const allowed = new Set(['dirt', 'grass_block', 'sand', 'gravel'])
      // findBlocks tests palette entries with no position; canDigBlock needs a
      // real world block with coordinates, so only call it after blockAt.
      const positions = bot.findBlocks({ matching: b => allowed.has(b.name), maxDistance: 4, count: 32 })
      const block = positions.map(pos => bot.blockAt(pos)).find(b => b && bot.canDigBlock(b))
      if (!block) { stats.no_target++ } else {
        stats.attempts++
        let timeout
        try {
          await Promise.race([
            bot.dig(block, true),
            new Promise((_, reject) => { timeout = setTimeout(() => reject(new Error('dig timeout')), 8000) })
          ])
          const after = bot.blockAt(block.position)
          if (after && after.name === 'air') stats.confirmed++
          else stats.failed++
        } catch (_) {
          stats.failed++
          try { bot.stopDigging() } catch (_) {}
        } finally { clearTimeout(timeout) }
      }
    } catch (error) {
      stats.failed++
      stats.attempts++
      console.log('ACTION_ERROR ' + String(error && error.stack || error).slice(0, 1200))
    } finally {
      bot.oxiActionBusy = false
      busy = false
      if (running) timer = setTimeout(step, 20000)
    }
  }
  timer = setTimeout(step, 12000)
  return () => {
    running = false
    clearTimeout(timer)
    console.log('ACTION_PROBE ' + JSON.stringify(stats))
  }
}
module.exports = { startActionProbe }
