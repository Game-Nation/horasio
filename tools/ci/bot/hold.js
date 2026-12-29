// Join N bots, hold them, report who is still there.
//
// The one rule: this file never decides whether the SERVER is good.
// It reports what happened to the bots, and the verdict is computed
// from the counters. Fifteen consecutive failures on plain Forge
// taught that a bot bug and a server limit look identical from here.
const mineflayer = require('mineflayer')
const { installVelocityCompatibility } = require('./velocity_compat')
const { installFrameDiagnostic } = require('./frame_diagnostic')
const { motionRandom } = require('./seeded_random')
const { startActionProbe } = require('./action_probe')
const { startPlaceProbe } = require('./place_probe')
const { startRedstoneProbe } = require('./redstone_probe')
const { startResourceMonitor } = require('./resource_monitor')

// A SHARD PREFIX, BECAUSE THE SERVER REJECTS DUPLICATE NAMES.
//
// With the population split across processes, every shard numbered its bots
// from zero -- so "OxiBot01" existed four times, and an offline-mode server
// kicks the duplicates. The run that first shipped this reported "ceruți 400,
// intrați 94": the ladder had been handed to each of four processes in full,
// and most of what did connect was refused for a name that was already taken.
// Both were client bugs wearing a server's clothes.
const SHARD = process.env.BOT_SHARD || ''
const random = motionRandom(process.env.BOT_MOTION_SEED, SHARD)
const nameOf = (i) => 'OxiBot' + (SHARD ? SHARD : '') + String(i).padStart(2, '0')

// FORGE HANDSHAKE, BECAUSE A MODDED SERVER REFUSES A VANILLA CLIENT.
//
// CatServer booted with nine mods and then answered every bot with
// "This server has mods that require Forge to be installed on the client".
// That is not a capacity limit and it is not a bug in the server: Forge 1.13+
// refuses clients that cannot complete the FML network handshake, and
// mineflayer alone speaks vanilla. Arclight's maintainer says the same thing
// in issue 1567 -- 1.12 could take a vanilla client, 1.13+ cannot.
//
// minecraft-protocol-forge is the standard answer (BSD-3, PrismarineJS, 66
// stars, forgeHandshake3.js plus fml3.json for the Forge 1.16-1.20 protocol).
// autoVersionForge reads the server's ping: response.forgeData.d means FML3,
// which is 1.16.5, and it presents the server's own mod list back to it so the
// mod set matches without this file knowing a single mod name.
//
// WHY version:false AND NOT version:'1.16.5'
// -------------------------------------------
// forgeHandshake3 does its work by setting client.tagHost = '\0FML3\0' and
// registering the fml:loginwrapper channel, and node-minecraft-protocol folds
// tagHost into the handshake packet inside setProtocol. With the version passed
// explicitly, setProtocol has already run before this file gets control, so the
// tag is set too late and the server sees a vanilla client -- which is exactly
// what happened: the handler was installed, the channel was registered, and all
// hundred bots still got "requires Forge to be installed on the client".
//
// version:false makes node-minecraft-protocol ping first and run its
// autoVersionHooks, which is the documented path: the hook sees
// response.forgeData.d, installs FML3, and THEN setProtocol runs and picks up
// tagHost. The version is still detected -- just detected in the right order.
//
// Optional on purpose. A plain Paper or vanilla server has no forgeData, the
// hook returns without installing anything, and the holder behaves exactly as
// it did before -- a server that does not need this must not be measured
// through it.
let autoVersionForge = null
try {
  autoVersionForge = require('minecraft-protocol-forge').autoVersionForge
} catch (e) {
  // Reported once, below, rather than per bot: a hundred identical warnings
  // would drown the receipt.
}
const [host, port, count, seconds, label, rampArg] = process.argv.slice(2)
const N = parseInt(count, 10)
const HOLD = parseInt(seconds, 10) * 1000
const CONNECT_SPACING = Math.max(0, Number(process.env.BOT_CONNECT_SPACING_MS) || 0)
// A ramp is the only way this script can answer "how many does it hold".
// One population produces one point, and a point that every server passes
// separates nothing: Paper, Forge and CatServer all held 30/30, and all three
// printed 20.000 TPS, because 30 idle players is not a load. A ramp walks up
// until something breaks and reports the rung where it did.
const RAMP = (rampArg || '').split(',').map(x => parseInt(x, 10)).filter(n => n > 0)
const LADDER = RAMP.length ? RAMP : [N]

const bots = []
const joinTimeoutMs = Math.max(1, Number(process.env.BOT_JOIN_TIMEOUT_MS) || 45000)
let holding = false
let joined = 0
let errors = []
// COMPAT turn 18: one record per bot that dies DURING the hold, with the
// age of its last received keep_alive at the moment of death. The bisect
// named connectivity-2.4 as the cause; this splits the mechanism: if every
// death shows ka_age ~= 30 s and the loop lag is flat, neither the server
// stall nor this Node process is the cause -- the packets stopped arriving.
const deaths = []
let holdStartedAt = 0
// THE SOCKET TAP, BECAUSE THE PCAP WAS SYSTEMATICALLY BLIND (turn 20).
//
// tcpdump + a full-pcap scanner + a BPF filter all read ZERO keep_alive
// frames even on the healthy minus-conn control, while KA_RX proved the
// client was receiving them. Either the wire form is not `09 20 <epoch>`
// (compression wrapping, id mismatch) or nothing was being sent - and
// those two mean opposite fixes. This taps the raw TCP socket the client
// actually reads: every chunk is counted, small/keep_alive-shaped chunks
// are logged with their first bytes, and TAPSUM reports how many
// keep_alive-shaped chunks arrived pre-hold vs during the hold.
const tap = { preChunks: 0, holdChunks: 0, len9Pre: 0, len9Hold: 0,
  kaShapePre: 0, kaShapeHold: 0, kaShapeId: null,
  len9Ids: {}, len9Lines: 0, sampleLines: 0,
  midApre: 0, midAhold: 0, midBpre: 0, midBhold: 0, midCpre: 0, midChold: 0,
  midLines: 0 }
// v4: keep_alive frames COALESCED MID-CHUNK never start a TCP segment, so
// the start-of-chunk checks (v2/v3) miss them. Scan every byte of every
// chunk for the 7-byte keep_alive shape under all three candidate id bytes:
// 0x00 (what the len9 packets actually show), 0x20 (minecraft-data 754),
// 0x10 (serverbound echo).
const MID_SHAPE_A = Buffer.from([0x09, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00])
const MID_SHAPE_B = Buffer.from([0x09, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00])
const MID_SHAPE_C = Buffer.from([0x09, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00])

function countAll (buf, shape) {
  let n = 0
  let idx = buf.indexOf(shape)
  while (idx >= 0 && n < 1000) {
    n++
    if (tap.midLines < 10) {
      tap.midLines++
      console.log('TAPMID ' + (holding && holdStartedAt && Date.now() >= holdStartedAt ? 'hold' : 'pre') +
                  ' off=' + idx + ' hex=' + buf.slice(idx, idx + 12).toString('hex'))
    }
    idx = buf.indexOf(shape, idx + 1)
  }
  return n
}
const TAP_LEN9_LINES = 300 // len9 lines get their own budget: v2's single
// cap was burned by hold-sample lines and the KA lines never got logged
const TAP_SAMPLE_LINES = 50

function tapOnData (tag) {
  return (buf) => {
    const inHold = holding && holdStartedAt && Date.now() >= holdStartedAt
    if (inHold) tap.holdChunks++; else tap.preChunks++
    const nA = countAll(buf, MID_SHAPE_A)
    const nB = countAll(buf, MID_SHAPE_B)
    const nC = countAll(buf, MID_SHAPE_C)
    if (nA) { if (inHold) tap.midAhold += nA; else tap.midApre += nA }
    if (nB) { if (inHold) tap.midBhold += nB; else tap.midBpre += nB }
    if (nC) { if (inHold) tap.midChold += nC; else tap.midCpre += nC }
    if (buf.length <= 64 && buf[0] === 0x09) {
      const idb = buf[1]
      const key = 'x' + idb
      tap.len9Ids[key] = (tap.len9Ids[key] || 0) + 1
      if (inHold) tap.len9Hold++; else tap.len9Pre++
      // keep_alive SHAPE with any id byte: len 9 + id + long whose top
      // 5 bytes are zero (ids are ~8.4e5 = uptime ms, so 00 00 00 00 00).
      const shape = buf.length >= 7 && buf[2] === 0 && buf[3] === 0 &&
                    buf[4] === 0 && buf[5] === 0 && buf[6] === 0
      if (shape) {
        if (inHold) { tap.kaShapeHold++; tap.kaShapeId = idb } else tap.kaShapePre++
      }
      if (tap.len9Lines < TAP_LEN9_LINES) {
        tap.len9Lines++
        console.log('TAP ' + (inHold ? 'hold' : 'pre') + ' ' + tag +
                    ' len9 id=' + idb + ' shape=' + shape +
                    ' len=' + buf.length + ' hex=' +
                    buf.slice(0, 24).toString('hex'))
      }
    } else if (inHold && tap.sampleLines < TAP_SAMPLE_LINES) {
      tap.sampleLines++
      console.log('TAP hold ' + tag + ' chunk len=' + buf.length +
                  ' hex=' + buf.slice(0, 16).toString('hex'))
    }
  }
}

function attachTap (bot, tag) {
  const sock = bot._client && bot._client.socket
  if (!sock || typeof sock.on !== 'function') return false
  if (!sock.__oxiTapped) {
    sock.__oxiTapped = true
    sock.__oxiTapFn = tapOnData(tag)
    sock.on('data', sock.__oxiTapFn)
    return true
  }
  // nmp may rebind 'data' on state changes; re-add ours if it vanished.
  if (typeof sock.listeners === 'function' &&
      !sock.listeners('data').includes(sock.__oxiTapFn)) {
    sock.on('data', sock.__oxiTapFn)
  }
  return true
}
function recordDeath (bot, i, reason) {
  deaths.push({
    bot: typeof nameOf === 'function' ? nameOf(i) : String(i),
    reason,
    ka_age_ms: bot.lastKeepAliveAt ? Date.now() - bot.lastKeepAliveAt : null,
    hold_t_s: holdStartedAt ? Math.round((Date.now() - holdStartedAt) / 1000) : null,
  })
}
const errorCounts = new Map()
function recordError (value) {
  const message = String(value).slice(0, 512)
  errorCounts.set(message, (errorCounts.get(message) || 0) + 1)
  if (!errors.includes(message) && errors.length < 8) errors.push(message)
}
let rttSamples = []
// Client-side health, reported in HOLD_STATUS. A keepAliveError disconnect
// means this process did not see a keep_alive for 30 s. Two causes look the
// same from the server: the server did not send one (server thread stalled),
// or this Node process could not read it (event loop starved). The lag
// monitor and the largest keep_alive gap say which one happened.
const { monitorEventLoopDelay } = require('perf_hooks')
const loopLag = monitorEventLoopDelay({ resolution: 20 })
loopLag.enable()
let kaGapMaxMs = 0
let versionReported = false
let frameDiagnosticReported = false
const stopResourceMonitor = process.env.BOT_DIAG_RESOURCES === '1'
  ? startResourceMonitor(label, () => ({ phase: holding ? 'hold' : 'join', requested: N,
    joined, alive: bots.filter(b => b.oxiSpawned && !b.endedEarly).length }))
  : () => {}

function spawnOne(i) {
  return new Promise((resolve) => {
    let done = false
    let timeout = null
    const finish = (why) => {
      if (done) return
      done = true
      if (timeout) clearTimeout(timeout)
      resolve(why)
    }
    const bot = mineflayer.createBot({
      host, port: parseInt(port, 10),
      username: nameOf(i),
      auth: 'offline',
      // false, not '1.16.5': the Forge handshake has to be installed before
      // setProtocol runs. See the note at the top of this file.
      version: false,
      hideErrors: true,
      // checkTimeoutInterval = mineflayer's internal client watchdog, raised
      // 30 s -> 120 s. keepAlive stays true: with it false the library stops
      // answering the server's keep_alives entirely (100/100 bots kicked with
      // 'Timed out', run 51978158071). The answer is sent in the same handler
      // as the watchdog, so only the harness's death sentence is stretched.
      checkTimeoutInterval: 120000,
    })
    if (bot._client && typeof bot._client.prependListener === 'function') {
      installVelocityCompatibility(bot._client)
    }
    // Attach before login so the tap sees the compression setup and every
    // play-state byte; retry because the socket is created asynchronously.
    attachTap(bot, nameOf(i))
    let tapTries = 0
    const tapTimer = setInterval(() => {
      if (attachTap(bot, nameOf(i)) || ++tapTries > 20) clearInterval(tapTimer)
    }, 500)
    if (bot._client && typeof bot._client.on === 'function') {
      bot._client.on('keep_alive', (packet) => {
        const now = Date.now()
        if (bot.lastKeepAliveAt) kaGapMaxMs = Math.max(kaGapMaxMs, now - bot.lastKeepAliveAt)
        bot.lastKeepAliveAt = now
        // The id VALUE tells the wire probe exactly what to look for: vanilla
        // 1.16 keepAliveID = Util.getMillis() (epoch ms, 0x000001.. prefix),
        // so a tcpdump pattern of `09 20 00 00 01` is only valid if that is
        // what actually arrives (turn 20).
        console.log('KA_RX bot=' + nameOf(i) + ' id=' + packet.keepAliveId)
      })
    }
    const frameDiagnostic = process.env.BOT_DIAG_FRAMES === '1'
      ? installFrameDiagnostic(bot._client) : null
    // Diagnostic only: record the first non-finite movement field as sent.
    // Never repair or suppress packets: that would hide a broken workload.
    if (process.env.BOT_DIAG_BAD_MOVEMENT === '1' && bot._client && bot._client.write) {
      const write = bot._client.write
      let reported = false
      bot._client.write = function (packet, data, ...rest) {
        if (!reported && ['position', 'position_look', 'look'].includes(packet) && data) {
          const bad = ['x', 'y', 'z', 'yaw', 'pitch'].filter(k => k in data && !Number.isFinite(data[k]))
          if (bad.length) {
            reported = true
            recordError('invalid outbound ' + packet + ': ' + bad.map(k => k + '=' + String(data[k])).join(','))
          }
        }
        return write.call(this, packet, data, ...rest)
      }
    }
    // Attached before the login packets go out: the handshake happens during
    // login, so a hook installed on 'spawn' is already too late.
    if (autoVersionForge && bot._client) {
      try {
        autoVersionForge(bot._client, {})
      } catch (e) {
        recordError('forge handshake: ' + (e && e.message ? e.message : e))
      }
    } else if (!autoVersionForge && i === 0) {
      recordError('minecraft-protocol-forge missing: a modded server will ' +
                  'refuse these bots and it will look like a capacity limit')
    }
    bots.push(bot)
    const t0 = Date.now()
    bot.once('spawn', () => {
      // A timed-out or disconnected bot is never counted as a late success.
      if (done || bot.endedEarly) return
      bot.oxiSpawned = true
      if (process.env.BOT_DIAG_BAD_MOVEMENT === '1' && bot.physics && bot.physics.simulatePlayer) {
        const simulate = bot.physics.simulatePlayer
        let reported = false
        bot.physics.simulatePlayer = function (state, ...rest) {
          const before = { pos: {...state.pos}, vel: {...state.vel}, yaw: state.yaw,
            pitch: state.pitch, onGround: state.onGround, control: {...state.control},
            speedKey: this.movementSpeedAttribute,
            speedAttribute: state.attributes && state.attributes[this.movementSpeedAttribute] }
          const result = simulate.call(this, state, ...rest)
          if (!reported && result && result.pos && ['x', 'y', 'z'].some(k => !Number.isFinite(result.pos[k]))) {
            reported = true
            recordError('invalid physics input: ' + JSON.stringify(before))
          }
          return result
        }
      }
      joined++
      finish('joined in ' + ((Date.now() - t0) / 1000).toFixed(1) + 's')
    })
    // WHAT VERSION DID WE ACTUALLY SPEAK, AND DID FORGE ENGAGE?
    // ------------------------------------------------------
    // version:false pings first and then picks a protocol. Nothing logged which
    // one it picked, so when the server answers 'socket closed by the server'
    // there is no way to tell a protocol mismatch from a handshake bug from a
    // server limit. Three days went into that ambiguity.
    //
    // join_ms in the receipt has room for one token per bot. This puts the
    // detected version and the FML handshake outcome into that token, once, on
    // the first bot -- not per bot, because a hundred identical lines is how a
    // receipt stops being read.
    bot.on('login', () => {
      if (versionReported) return
      versionReported = true
      const v = (bot.version && (bot.version.minecraftVersion || bot.version)) || '?'
      const fml = autoVersionForge ? 'fml=applied' : 'fml=ABSENT'
      console.log('HOLD_INFO version=' + v + ' ' + fml)
    })
    bot.on('error', (e) => {
      // `write EPIPE` IS NOT THE BUG, IT IS THE SOCKET CLOSING.
      // ----------------------------------------------------
      // Every failed run reported exactly this and nothing else. The socket is
      // closed by the server while the bot is still writing its login, which
      // on a Forge server means one of two things: the tagHost/version
      // handshake never ran (protocol-forge absent or too late), or Forge
      // answered and disconnected a "vanilla" peer. Both send a disconnect
      // packet first, so the reason is captured here if it arrives, and named
      // as unknown if it does not.
      const msg = String((e && e.message) || e)
      if (!done) {
        const why = /EPIPE|ECONNRESET/.test(msg)
          ? 'socket closed by the server while logging in (' + msg + ')' +
            ' -- a Forge server refusing a vanilla handshake looks exactly like this'
          : 'error: ' + msg
        bot.endedEarly = true
        finish(why)
        try { bot.quit() } catch (ignored) {}
      }
    })
    bot.on('end', (reason) => {
      if (reason && reason !== 'quit') recordError('end: ' + String(reason).slice(0, 120))
      if (reason) bot.endReason = String(reason).slice(0, 80)
    })
    bot.on('kicked', (r) => {
      const why = typeof r === 'string' ? r : JSON.stringify(r)
      recordError('kicked: ' + why.slice(0, 500))
      if (frameDiagnostic && !frameDiagnosticReported && why.includes('DecoderException')) {
        frameDiagnosticReported = true
        console.log('HOLD_FRAME_DIAG ' + JSON.stringify({ bot: nameOf(i), frames: frameDiagnostic() }))
      }
      if (holding && bot.oxiSpawned && !bot.endedEarly) {
        bot.disconnectedDuringHold = true
        recordDeath(bot, i, 'kicked: ' + why.slice(0, 80))
      }
      bot.endedEarly = true
      finish('kicked')
    })
    bot.on('end', () => {
      if (holding && bot.oxiSpawned && !bot.endedEarly) {
        bot.disconnectedDuringHold = true
        recordDeath(bot, i, bot.endReason || 'ended')
      }
      bot.endedEarly = true
      if (!done) finish('ended before spawn')
    })
    timeout = setTimeout(() => {
      bot.endedEarly = true
      finish('no spawn in ' + joinTimeoutMs + 'ms')
      try { bot.quit() } catch (ignored) {}
    }, joinTimeoutMs)
  })
}

// ---------------------------------------------------------------------------
// MOTION: the difference between a connected bot and a player
// ---------------------------------------------------------------------------
// Walk in short legs inside the chunks the server actually sent -- never into
// unloaded terrain, which is what makes a bot fall through the world and get
// counted as a disconnect. Legs are short so that pathfinding, which is
// CPU-bound and shares the shard's thread with every other bot's physics, never
// stalls the loop. This mirrors what the Sorvia swarm does for the same reason.
const MOTION = (process.env.MOTION || 'idle').toLowerCase()
let motionTimer = null

function legTarget (bot) {
  const p = bot.entity.position
  const a = random() * Math.PI * 2
  const d = 3 + random() * 5
  return bot.entity.position.offset(Math.cos(a) * d, 0, Math.sin(a) * d)
}

function startMotion (bots, mode) {
  if (motionTimer) return
  const step = () => {
    for (const b of bots) {
      if (!b.entity || b.endedEarly || b.oxiActionBusy) continue
      try {
        if (mode === 'dig') {
          // swing only: a real block break needs the chunk, and a failed break
          // looks like a disconnect. The packet cost is what is being measured.
          b.swingArm()
        } else {
          const t = legTarget(b)
          b.lookAt(t.offset(0, 1.6, 0), true)
          b.setControlState('forward', true)
          b.setControlState('jump', random() < 0.2)
          setTimeout(() => {
            try { b.setControlState('forward', false); b.setControlState('jump', false) } catch (e) {}
          }, 220 + random() * 300)
        }
      } catch (e) { /* a dead bot is counted elsewhere, not here */ }
    }
    motionTimer = setTimeout(step, 400)
  }
  step()
}

function stopMotion () {
  if (motionTimer) { clearTimeout(motionTimer); motionTimer = null }
}

;(async () => {
  const rungs = []
  let joinedTotal = 0
  let rttSamples = []

  for (const target of LADDER) {
    // add only the difference: the bots already standing there stay standing,
    // which is what a server actually experiences as players arrive
    const need = target - bots.length
    // JOIN THEM TOGETHER, NOT ONE BY ONE.
    //
    // This used to be `await spawnOne(); await sleep(250)` in a loop, and it is
    // why every server in the 12-08 round "held" 0 to 4 of 50. Fifty bots at
    // roughly a second each, plus 250 ms of deliberate spacing, is a minute of
    // joining -- and the hold window started counting before the last bot got
    // in. The number being reported was not a server limit, it was this loop.
    //
    // Real players arrive together. They are spawned concurrently now, which is
    // both what actually happens on a server and the only way the ladder means
    // anything: a rung of 50 is 50 connections in flight, not 50 sequential
    // handshakes with a queue behind them.
    // bots.length grows inside spawnOne, so it must be read ONCE. Asking for it
    // per iteration produced 4, 6, 8 and duplicate usernames -- and a duplicate
    // name is a kick, which would have looked like a server limit all over again.
    const base = bots.length
    const results = await Promise.all(
      Array.from({ length: need }, async (_, k) => {
        if (CONNECT_SPACING) await new Promise(r => setTimeout(r, k * CONNECT_SPACING))
        return spawnOne(base + k)
      })
    )
    const gotIn = results.filter(r => r.startsWith('joined')).length
    joinedTotal += gotIn

    // Hold. Keep-alive is mineflayer's job; ours is only to notice.
    //
    // BUT A BOT STANDING STILL IS NOT A PLAYER, AND THAT TOOK A CITATION TO SEE.
    // ------------------------------------------------------------------------
    // A public load test on Paper measured, with 40 bots that SPRINT AND JUMP:
    //
    //   bots  tick avg   worst tick   TPS
    //      0    0.2 ms      0.4 ms    20.0
    //     10    5.3 ms     14.5 ms    20.0
    //     20   10.4 ms     53.7 ms    20.0   <- already past the 50 ms budget
    //     40   23.0 ms     81.5 ms    20.0
    //
    // and noted that players feel those spiked ticks as rubber-banding even
    // while TPS still reads 20.0. Every receipt this project has produced said
    // "100/100 HELD, Can't keep up: 0" with a hundred bots standing in the void.
    // That is a measurement of a server nobody plays on, and it is more
    // flattering than the truth. Movement is what costs: physics on the client
    // is nothing, but every move is a packet, every packet a position check,
    // and every checked position is chunk work on the main thread.
    //
    // MOTION=walk makes each bot walk in short legs. MOTION=idle keeps the old
    // behaviour, because the old behaviour is a valid control: the difference
    // between the two runs is the cost of people actually playing.
    holding = true
    holdStartedAt = Date.now()
    const reportStatus = () => console.log('HOLD_STATUS ' + JSON.stringify({
      label, at: Date.now(), target,
      alive: bots.filter(b => b.oxiSpawned && !b.endedEarly).length,
      loop_lag_max_ms: Math.round(loopLag.max / 1e6),
      loop_lag_p99_ms: Math.round(loopLag.percentile(99) / 1e6),
      keepalive_gap_max_ms: kaGapMaxMs,
      // Silence, not arrival-gap: kaGapMaxMs only records when the NEXT
      // keep_alive closes a gap, so a dead-silent sender reads 0 forever
      // (repro 50441348808: gap 0 while all five bots died at ka_age 30 s).
      keepalive_silence_max_ms: Math.max(0, ...bots.map(b =>
        b.lastKeepAliveAt ? Date.now() - b.lastKeepAliveAt : 0)),
    }))
    loopLag.reset()
    kaGapMaxMs = 0
    reportStatus()
    const statusTimer = setInterval(reportStatus, 5000)
    const end = Date.now() + HOLD
    const stopActionProbe = process.env.BOT_ACTION_PROBE === '1' ? startActionProbe(bots, label) : null
    const stopPlaceProbe = process.env.BOT_PLACE_PROBE === '1' ? startPlaceProbe(bots, label) : null
    const stopRedstoneProbe = process.env.BOT_REDSTONE_PROBE === '1' ? startRedstoneProbe(bots, label) : null
    if (MOTION !== 'idle') {
      startMotion(bots, MOTION)
      console.log('MOTION ' + MOTION + ' on ' + bots.length + ' bots')
    }
    while (Date.now() < end) {
      await new Promise(r => setTimeout(r, 500))
      for (const b of bots) if (b.player && b.player.ping) rttSamples.push(b.player.ping)
    }
    reportStatus()
    clearInterval(statusTimer)
    holding = false
    if (stopActionProbe) { typeof stopActionProbe === 'function' ? stopActionProbe() : stopActionProbe.stop() }
    if (stopPlaceProbe) { typeof stopPlaceProbe === 'function' ? stopPlaceProbe() : stopPlaceProbe.stop() }
    if (stopRedstoneProbe) { typeof stopRedstoneProbe === 'function' ? stopRedstoneProbe() : stopRedstoneProbe.stop() }
    stopMotion()

    const here = bots.filter(b => b.oxiSpawned && !b.endedEarly).length
    rungs.push({
      target, joined_now: gotIn, alive: here,
      lost: bots.length - here,
      join_ms: results.filter(r => r.startsWith('joined in '))
        .map(r => Math.round(parseFloat(r.slice(10)) * 1000)),
      join_outcomes: results.slice(0, 3),
    })
    console.log('RUNG ' + label + ' target=' + target + ' alive=' + here +
                ' lost=' + (bots.length - here))
    if (here < target) {
      console.log('RUNG-STOP ' + label + ' first break at ' + target +
                  ' (' + (target - here) + ' gone)')
      break
    }
  }

  const alive = bots.filter(b => b.oxiSpawned && !b.endedEarly).length
  const droppedDuringHold = bots.filter(b => b.disconnectedDuringHold).length
  const peak = rungs.length ? rungs[rungs.length - 1].alive : 0
  const broke = rungs.find(r => r.alive < r.target)
  const out = {
    label, requested: LADDER[LADDER.length - 1], joined: joinedTotal,
    still_connected: alive, peak_held: peak,
    broke_at: broke ? broke.target : null,
    rungs, hold_seconds: seconds,
    dropped_during_hold: droppedDuringHold,
    rtt_median_ms: rttSamples.length
      ? rttSamples.sort((a, b) => a - b)[Math.floor(rttSamples.length / 2)]
      : null,
    errors: errors.slice(0, 8),
    error_counts: Object.fromEntries(errorCounts),
  }
  console.log('HOLD_JSON ' + JSON.stringify(out))
  console.log('HOLD_DEATHS ' + JSON.stringify(deaths))
  // The wire question in one line: how many keep_alive-shaped chunks did
  // the raw socket deliver, before vs during the hold?
  console.log('TAPSUM ' + JSON.stringify(tap))

  // THE VERDICT NAMES WHO FAILED.
  let verdict
  if (broke) verdict = 'BROKE at ' + broke.target + ' -- held ' + peak + ' of ' +
                LADDER[LADDER.length - 1]
  else if (peak < LADDER[LADDER.length - 1]) verdict = 'SERVER-REFUSED ' +
                (LADDER[LADDER.length - 1] - peak) + ' of ' + LADDER[LADDER.length - 1]
  else verdict = 'HELD all ' + alive + ' for ' + seconds + 's'
  console.log('VERDICT ' + label + ': ' + verdict)
  // THE REASON, ON ITS OWN LINES.
  // ----------------------------
  // The verdict says how many held; it never said why the rest did not, and a
  // report that reads "BROKE at 30, held 0 of 30" with no cause is a number
  // nobody can act on. Every recorded error is printed here as it was recorded,
  // one per line, so the receipt carries the refusal message the server sent.
  if (out.errors.length) {
    for (const e of out.errors) console.log('HOLD_ERR ' + String(e).slice(0, 240))
  } else {
    console.log('HOLD_ERR (none recorded -- the bots never reached the server)')
  }
  stopResourceMonitor()
  for (const b of bots) { try { b.quit() } catch (e) {} }
  process.exit(0)
})()
