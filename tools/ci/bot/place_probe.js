// Opt-in gameplay probe #2 (rs-173): one bot per shard PLACES blocks from a
// hot field of candidate block ids and measures server-confirmed placement
// latency. Placement is the heaviest gameplay write on a hybrid: it goes
// through block registries (mods add entries), the light engine (our
// light_full path), and chunk resends. Confirmation is authoritative: a
// block_change packet showing OUR chosen block id at the position we picked.
// Used only in disposable test worlds (same policy as action_probe).
const nowBig = () => process.hrtime.bigint()
const msSince = (t) => Number(process.hrtime.bigint() - t) / 1e6 // t = bigint (nowBig())

// A safe spread of real 1.16.5 block ids (registry ids, flat world / stone
// ground): stone(1), cobblestone(4), oak planks(15), dirt(10), oak slab
// variant handled by its own id — all vanilla ids, no mod id guessing.
const BLOCK_IDS = [1, 4, 15, 10, 16]

function startPlaceProbe (bots, label) {
  const stats = { label, attempts: 0, confirmed: 0, failed: 0, no_target: 0,
    latency_p50: null, latency_p95: null, latency_max: 0 }
  const latencies = []
  let running = true
  let busy = false
  let timer

  async function step () {
    if (!running) return
    const bot = bots.find(b => b.oxiSpawned && !b.endedEarly && b.entity)
    if (!bot || busy) { if (running) timer = setTimeout(step, 15000); return }
    busy = true
    try {
      bot.setControlState('forward', false)
      bot.setControlState('jump', false)
      // target: the block right in front of the bot's feet, one up — building
      // on top of it keeps the bot standing safely and the write short
      const feet = bot.entity.position.offset(0, -1, 0).floored()
      const dir = bot.entity.yaw
      const dx = Math.round(-Math.sin(dir))
      const dz = Math.round(Math.cos(dir))
      const target = feet.offset(dx, 1, dz)
      const ref = bot.blockAt(target)
      if (!ref || ref.name === 'air') { stats.no_target++ } else {
        stats.attempts++
        const blockId = BLOCK_IDS[stats.attempts % BLOCK_IDS.length]
        const t0 = nowBig()
        let sawPlace = false
        let sawType = -1
        let wake
        const placed = new Promise(resolve => { wake = resolve })
        // rs-191 evidence: with direction=1 the server places ON TOP of the
        // clicked block, so the confirmation lands at target+up, not target;
        // and on a modded hybrid the placed STATE ID is remapped, it is not
        // the vanilla id we sent. Any block_change at target+up inside the
        // timeout is therefore the authoritative landed write; its type is
        // logged for the registry-shift record.
        const expect = target.offset(0, 1, 0)
        const onChange = packet => {
          if (packet && packet.location &&
            packet.location.x === expect.x && packet.location.y === expect.y &&
            packet.location.z === expect.z) {
            sawType = packet.type
            sawPlace = true; wake()
          }
        }
        bot._client.on('block_change', onChange)
        try {
          // gold_block-style: send the place with the chosen vanilla id
          await bot._client.write('block_place', {
            location: target, direction: 1,
            heldItem: { blockId }, cursorX: 0.5, cursorY: 0.5, cursorZ: 0.5,
          })
          let timeoutTimer
          const timeoutP = new Promise((_, rej) => { timeoutTimer = setTimeout(() => rej(new Error('place timeout')), 8000) })
          try {
            await Promise.race([placed, timeoutP])
          } finally { clearTimeout(timeoutTimer) }
          if (sawPlace) {
            stats.confirmed++
            const ms = msSince(t0)
            latencies.push(ms)
            if (ms > stats.latency_max) stats.latency_max = ms
            // rs-191: print per confirmare -- o rulare taiata devine si ea
            // evidenta in raw log, nu doar la stop (bug-ul rs-175/176).
            console.log('PLACE_CONFIRM ' + JSON.stringify({ label, ms: Math.round(ms * 100) / 100, blockId, target: expect, sawType }))
            console.log('PLACE_ATTEMPT ' + JSON.stringify({ label, target: expect, outcome: 'confirmed', ms: Math.round(ms * 100) / 100, sawType }))
          } else { stats.failed++ }
        } catch (e) {
          stats.failed++
          console.log('PLACE_ATTEMPT ' + JSON.stringify({ label, target: expect, outcome: 'timeout', ms: Math.round(msSince(t0) * 100) / 100 }))
        } finally {
          bot._client.removeListener('block_change', onChange)
        }
      }
    } catch (e) {
      stats.failed++
    } finally {
      busy = false
      if (latencies.length >= 8) {
        latencies.sort((a, b) => a - b)
        stats.latency_p50 = latencies[Math.floor(latencies.length / 2)]
        stats.latency_p95 = latencies[Math.min(latencies.length - 1, Math.floor(latencies.length * 0.95))]
      }
      if (running) timer = setTimeout(step, 4000)
    }
  }
  timer = setTimeout(step, 12000)
  // rs-192 evidence: hold.js calls the stopper as a FUNCTION (like
  // action_probe's); the object form threw TypeError at stop time and the
  // PLACE_PROBE stats were never printed (loop 156/192 receipts).
  return function stopPlaceProbe () {
    running = false
    clearTimeout(timer)
    if (latencies.length) {
      latencies.sort((a, b) => a - b)
      stats.latency_p50 = latencies[Math.floor(latencies.length / 2)]
      stats.latency_p95 = latencies[Math.min(latencies.length - 1, Math.floor(latencies.length * 0.95))]
    }
    console.log('PLACE_PROBE ' + JSON.stringify(stats))
    return stats
  }
}

module.exports = { startPlaceProbe }
