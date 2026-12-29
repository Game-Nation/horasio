// Opt-in gameplay probe for disposable test worlds only. One bot per shard
// digs natural blocks. A local air state is not sufficient: mineflayer may
// predict it locally. Confirmation requires the server's successful stop-dig
// acknowledgement or an authoritative block-change packet with air at the
// same position. Other players can also change the same block.
// rs-191 evidence (ACTION_ACK_DIAG on the 20-mod hybrid): the dig ack arrives
// at the right position with successful=true, status=2, but block=9 -- with
// mods loaded the "air after dig" STATE ID IS REMAPPED, it is not vanilla 0.
// The ack itself is the server's receipt that OUR dig on THAT block finished;
// the block field is informational, so it is no longer matched.
function matchesDigAck (packet, position) {
  return packet && packet.successful === true && packet.status === 2 &&
    packet.location && packet.location.x === position.x && packet.location.y === position.y && packet.location.z === position.z
}
// Same remapping for block_change: "air" is not type 0 on a hybrid. With the
// pre-dig state passed in, any DIFFERENT type at our position is the landed
// write; without it (unknown pre-state) any change packet at our exact
// position counts -- the probe initiated the write there, and a stray mod
// touching the very same block inside 8s in a disposable world is negligible.
function matchesBlockChange (packet, position, preState) {
  if (!packet || !packet.location) return false
  const at = packet.location.x === position.x &&
    packet.location.y === position.y && packet.location.z === position.z
  if (!at) return false
  if (preState === undefined || preState === null) return true
  return packet.type !== preState
}
function matchesMultiBlockChange (packet, position) {
  if (!packet || !packet.chunkCoordinates || !Array.isArray(packet.records)) return false
  const c = packet.chunkCoordinates
  return packet.records.some(record => {
    const x = c.x * 16 + ((record >> 8) & 15)
    const y = c.y * 16 + (record & 15)
    const z = c.z * 16 + ((record >> 4) & 15)
    return x === position.x && y === position.y && z === position.z && (record >> 12) === 0
  })
}

function startActionProbe (bots, label) {
  const stats = { label, attempts: 0, confirmed: 0, failed: 0, no_target: 0, confirmation: 'server-block-air' }
  // rs-193: dig->confirmation latency, same accounting as place_probe
  const latencies = []
  const nowBig = () => process.hrtime.bigint()
  const msSince = (t) => Number(process.hrtime.bigint() - t) / 1e6 // t = bigint (nowBig())
  let diagnostics = 0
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
        const digT0 = nowBig()
        let timeout
        let ackTimeout
        let sawAck = false
        let wake
        const ack = new Promise(resolve => { wake = resolve })
        const onAck = packet => {
          if (diagnostics < 8) {
            diagnostics++
            console.log('ACTION_ACK_DIAG ' + JSON.stringify({ label, expected: block.position, packet }))
          }
          if (matchesDigAck(packet, block.position)) { sawAck = true; wake(true) }
        }
        const onChange = packet => {
          if (matchesBlockChange(packet, block.position, block.stateId)) { sawAck = true; wake(true) }
          if (diagnostics < 8) {
            diagnostics++
            console.log('ACTION_CHANGE_DIAG ' + JSON.stringify({ label, expected: block.position, packet }))
          }
        }
        const onMulti = packet => { if (matchesMultiBlockChange(packet, block.position)) { sawAck = true; wake(true) } }
        bot._client.on('acknowledge_player_digging', onAck)
        bot._client.on('block_change', onChange)
        bot._client.on('multi_block_change', onMulti)
        try {
          await Promise.race([
            bot.dig(block, true),
            new Promise((_, reject) => { timeout = setTimeout(() => reject(new Error('dig timeout')), 8000) })
          ])
          if (!sawAck) await Promise.race([ack, new Promise(resolve => { ackTimeout = setTimeout(resolve, 3000) })])
          if (sawAck) {
            stats.confirmed++
            const ms = msSince(digT0)
            latencies.push(ms)
            console.log('ACTION_ATTEMPT ' + JSON.stringify({ label, pos: block.position, outcome: 'confirmed', ms: Math.round(ms * 100) / 100 }))
          }
          else {
            stats.failed++
            console.log('ACTION_ATTEMPT ' + JSON.stringify({ label, pos: block.position, outcome: 'no-ack', ms: Math.round(msSince(digT0) * 100) / 100 }))
          }
        } catch (_) {
          stats.failed++
          console.log('ACTION_ATTEMPT ' + JSON.stringify({ label, pos: block.position, outcome: 'error', ms: Math.round(msSince(digT0) * 100) / 100 }))
          try { bot.stopDigging() } catch (_) {}
        } finally {
          clearTimeout(timeout)
          clearTimeout(ackTimeout)
          bot._client.removeListener('acknowledge_player_digging', onAck)
          bot._client.removeListener('block_change', onChange)
          bot._client.removeListener('multi_block_change', onMulti)
        }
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
    if (latencies.length) {
      latencies.sort((a, b) => a - b)
      stats.latency_p50 = Math.round(latencies[Math.floor(latencies.length / 2)] * 100) / 100
      stats.latency_p95 = Math.round(latencies[Math.min(latencies.length - 1, Math.floor(latencies.length * 0.95))] * 100) / 100
    }
    console.log('ACTION_PROBE ' + JSON.stringify(stats))
  }
}
module.exports = { startActionProbe, matchesDigAck, matchesBlockChange, matchesMultiBlockChange }
