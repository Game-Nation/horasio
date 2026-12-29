// Opt-in gameplay probe #3 (loop 161): one bot per shard builds a REAL
// redstone circuit on the hybrid and waits for the SERVER's own simulation
// to light the lamp. Geometry (superflat): the lamp lands on top of the
// ground block in front (direction=1), the torch stands on the ground block
// beside it, same y -> adjacent torch lights the lamp. Confirmation is a
// block_change at the lamp position whose state id differs from the
// placement echo. Mods remap state ids, so ids are compared, never
// hardcoded; the observed pair goes to the log as registry-shift evidence.
// This is the end-to-end surface where modded hybrids historically break
// (Forge redstone events on the wrong thread — the Tenet lesson).
const msSince = (t) => Number(process.hrtime.bigint() - t) / 1e6

function startRedstoneProbe (bots, label) {
  const stats = { label, attempts: 0, placed: 0, lit: 0, failed: 0, no_echo: 0 }
  let running = true
  let busy = false
  let timer
  let diagnostics = 0

  async function step () {
    if (!running) return
    const bot = bots.find(b => b.oxiSpawned && !b.endedEarly && b.entity)
    if (!bot || busy) { if (running) timer = setTimeout(step, 15000); return }
    busy = true
    try {
      bot.setControlState('forward', false)
      const feet = bot.entity.position.offset(0, -1, 0).floored()
      const dir = bot.entity.yaw
      const dx = Math.round(-Math.sin(dir))
      const dz = Math.round(Math.cos(dir))
      const lampGround = feet.offset(dx, 0, dz)       // ground block in front
      const lamp = lampGround.offset(0, 1, 0)          // where the lamp lands
      const torchGround = lampGround.offset(dx, 0, dz) // ground beside it
      const torch = torchGround.offset(0, 1, 0)        // where the torch lands
      stats.attempts++
      const t0 = msSince(process.hrtime.bigint())
      let lampState = -1
      let litState = -1
      let torchEcho = -1
      let wakeLamp, wakeLit, wakeTorch
      const gotLamp = new Promise(r => { wakeLamp = r })
      const gotLit = new Promise(r => { wakeLit = r })
      const gotTorch = new Promise(r => { wakeTorch = r })
      const onChange = packet => {
        if (!packet || !packet.location) return
        const p = packet.location
        const atLamp = p.x === lamp.x && p.y === lamp.y && p.z === lamp.z
        const atTorch = p.x === torch.x && p.y === torch.y && p.z === torch.z
        if (atTorch && torchEcho === -1) {
          torchEcho = packet.type
          if (diagnostics < 8) { diagnostics++; console.log('REDSTONE_DIAG ' + JSON.stringify({ label, at: 'torch', state: packet.type })) }
          wakeTorch()
          return
        }
        if (!atLamp) return
        if (lampState === -1) {
          lampState = packet.type
          if (diagnostics < 8) { diagnostics++; console.log('REDSTONE_DIAG ' + JSON.stringify({ label, at: 'lamp', state: packet.type })) }
          wakeLamp()
        } else if (packet.type !== lampState && litState === -1) {
          litState = packet.type
          wakeLit()
        }
      }
      bot._client.on('block_change', onChange)
      try {
        await bot._client.write('block_place', { location: lampGround, direction: 1,
          heldItem: { blockId: 123 }, cursorX: 0.5, cursorY: 0.5, cursorZ: 0.5 })
        await Promise.race([gotLamp, new Promise(r => setTimeout(r, 5000))])
        if (lampState === -1) { stats.no_echo++; return }
        stats.placed++
        // v3 geometry lesson (rs-162 diag): a floor TORCH does not power a
        // same-level neighbour — the lamp must sit ABOVE the torch, or the
        // source must be a LEVER. We use a lever: it lands on ground+up and
        // toggles on a right-click with an empty hand.
        await bot._client.write('block_place', { location: torchGround, direction: 1,
          heldItem: { blockId: 69 }, cursorX: 0.5, cursorY: 0.5, cursorZ: 0.5 })
        await Promise.race([gotTorch, new Promise(r => setTimeout(r, 2500))])
        if (torchEcho === -1) {
          // split: lever never landed -> placement path broken (not redstone)
          stats.failed++
          console.log('REDSTONE_DIAG ' + JSON.stringify({ label, at: 'lever', state: 'NO_ECHO' }))
          return
        }
        // toggle the lever the PROVEN way: mineflayer's activateBlock
        // (right-click, same as every player; the raw -1 write was my guess).
        const lever = bot.blockAt(torch) || null
        if (!lever) {
          stats.failed++
          console.log('REDSTONE_DIAG ' + JSON.stringify({ label, at: 'lever', state: 'NOT_SYNCED' }))
          return
        }
        await bot.activateBlock(lever)
        await Promise.race([gotLit, new Promise(r => setTimeout(r, 5000))])
        if (litState !== -1) {
          stats.lit++
          const ms = Math.round(msSince(t0) * 100) / 100
          console.log('REDSTONE_CONFIRM ' + JSON.stringify({ label, lampState, litState, torchEcho, ms }))
        } else stats.failed++
      } catch (e) {
        stats.failed++
        if (diagnostics < 8) { diagnostics++; console.log('REDSTONE_ERROR ' + String(e && e.message || e).slice(0, 200)) }
      } finally {
        bot._client.removeListener('block_change', onChange)
      }
    } catch (e) {
      stats.failed++
    } finally {
      busy = false
      if (running) timer = setTimeout(step, 15000)
    }
  }
  timer = setTimeout(step, 12000)
  return function stopRedstoneProbe () {
    running = false
    clearTimeout(timer)
    console.log('REDSTONE_PROBE ' + JSON.stringify(stats))
    return stats
  }
}

module.exports = { startRedstoneProbe }
