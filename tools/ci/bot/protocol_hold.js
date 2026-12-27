'use strict'
// Lightweight 1.16.5 protocol-only diagnostic. Does not emulate Forge mods,
// terrain, physics or actions, and is NOT comparable to Mineflayer gameplay.
const mc = require('minecraft-protocol')
const { autoVersionForge } = require('minecraft-protocol-forge')
const { startResourceMonitor } = require('./resource_monitor')
const { updatePosition, advance } = require('./protocol_motion')
const [host, port, count, seconds, label, rampArg] = process.argv.slice(2)
const N = Number(count), duration = Number(seconds) * 1000
// THE LADDER, SAME AS hold.js: mf_hold hands every shard its own comma list
// ("7,15,25") as argv[6]. Without it the protocol client stopped after rung 1
// and its "HELD 30/30" compared against nothing -- mineflayer holds rung 1 too.
const ladder = (rampArg && String(rampArg).includes(','))
  ? String(rampArg).split(',').map(Number).filter(n => Number.isInteger(n) && n > 0)
  : [N]
const shard = process.env.BOT_SHARD || ''
const spacing = Number(process.env.BOT_CONNECT_SPACING_MS || 0)
const timeoutMs = Number(process.env.BOT_JOIN_TIMEOUT_MS || 120000)
if (!Number.isInteger(N) || N < 1 || !Number.isFinite(duration) || duration < 1000 || !Number.isFinite(spacing) || spacing < 0 || !Number.isFinite(timeoutMs) || timeoutMs < 1) throw Error('invalid arguments')
let joined = 0, holding = false, moves = 0, corrections = 0
const clients = [], errors = new Map()
const alive = () => clients.filter(c => c.spawned && !c.dead).length
const error = value => { const s = String(value).slice(0, 300); errors.set(s, (errors.get(s) || 0) + 1) }
const stopMonitor = startResourceMonitor(label, () => ({ phase: holding ? 'hold' : 'join', requested: N, joined, alive: alive() }))
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms))
function join (i) {
  return new Promise(resolve => {
    let done = false, timer
    const finish = result => { if (!done) { done = true; clearTimeout(timer); resolve(result) } }
    // checkTimeoutInterval = the LIBRARY's own watchdog, raised 30 s -> 120 s.
    // keepAlive stays true: with it false the library returns early and NEVER
    // answers the server's keep_alives, and the server kicked 100/100 bots
    // with 'Timed out' (run 51978158071). With it true the answer is written
    // in the same handler as the watchdog, so the server's kick path keeps
    // working while only the harness's own 30 s death sentence is stretched.
    // Evidence for the original 30 s problem: run 51973697459 lost 33 bots to
    // 'client timed out after 30000 milliseconds' at 4% CPU and zero lag
    // warnings -- the gap peaked at 30471 ms, the watchdog boundary itself.
    const client = mc.createClient({ host, port: Number(port), username: 'OxiBot' + shard + String(i).padStart(2, '0'), auth: 'offline', version: false, hideErrors: true, checkTimeoutInterval: 120000 })
    const c = { client, dead: false, spawned: false, position: null, step: 0 }
    clients.push(c)
    const start = Date.now()
    try { autoVersionForge(client, {}) } catch (e) { error('forge: ' + e.message); c.dead = true; client.end(); finish(null); return }
    client.on('login', () => client.write('settings', { locale: 'en_US', viewDistance: 12, chatFlags: 0, chatColors: true, skinParts: 127, mainHand: 1 }))
    client.on('position', p => {
      try {
        c.position = updatePosition(c.position, p)
        client.write('teleport_confirm', { teleportId: p.teleportId })
        client.write('position_look', { ...c.position, onGround: false })
        if (!c.spawned && !done && !c.dead) { c.spawned = true; joined++; finish(Date.now() - start) } else if (c.spawned) corrections++
      } catch (e) { error('position: ' + e.message); c.dead = true; client.end(); finish(null) }
    })
    client.on('kick_disconnect', p => error('kick: ' + JSON.stringify(p)))
    client.on('error', e => { error('error: ' + e.message); c.dead = true; finish(null) })
    client.on('end', reason => { c.dead = true; error('end: ' + reason); finish(null) })
    timer = setTimeout(() => { c.dead = true; error('join timeout'); client.end(); finish(null) }, timeoutMs)
  })
}
;(async () => {
  console.log('HOLD_INFO protocol-only: no terrain, physics, actions or actual Forge client; not comparable to Mineflayer')
  const rungs = []
  let brokeAt = null
  let curTarget = ladder[0]
  let idx = 0
  const status = () => console.log('HOLD_STATUS ' + JSON.stringify({ label, at: Date.now(), target: curTarget, alive: alive() }))
  let reporter = null
  let mover = null
  for (const target of ladder) {
    curTarget = target
    const times = []
    for (let round = 0; round < 3 && joined < target; round++) {
      const need = target - joined
      const base = idx
      const results = await Promise.all(Array.from({ length: need }, async (_, j) => {
        if (spacing) await sleep((base + j) * spacing)
        return join(base + j)
      }))
      idx += need
      times.push(...results.filter(Number.isFinite))
    }
    holding = true
    status()
    if (!reporter) {
      reporter = setInterval(status, 5000)
      mover = setInterval(() => {
        for (const c of clients) if (c.spawned && !c.dead && c.position) {
          c.position = advance(c.position, c.step++)
          c.client.write('position', { x: c.position.x, y: c.position.y, z: c.position.z, onGround: true })
          moves++
        }
      }, 250)
    }
    await sleep(duration)
    const left = alive()
    rungs.push({ target, joined_now: joined, alive: left, lost: target - left, join_ms: times })
    if (left < target) { brokeAt = target; break }
  }
  holding = false
  if (reporter) clearInterval(reporter)
  if (mover) clearInterval(mover)
  status()
  const last = rungs[rungs.length - 1] || { target: N, alive: 0 }
  const left = last.alive
  const target = brokeAt || last.target
  const result = { label, requested: target, joined, still_connected: left, peak_held: left,
    broke_at: brokeAt, hold_seconds: seconds, rtt_median_ms: null,
    rungs,
    errors: [...errors.keys()].slice(0, 8), error_counts: Object.fromEntries(errors) }
  console.log('HOLD_JSON ' + JSON.stringify(result))
  console.log('PROTOCOL_DIAG ' + JSON.stringify({ label, moves, corrections, scope: 'synthetic movement packets; not physics, actions or real Forge' }))
  console.log('VERDICT ' + label + ': ' + (brokeAt === null ? 'HELD all ' + left + ' for ' + seconds + 's' : 'BROKE at ' + target + ' -- held ' + left + ' of ' + target))
  for (const e of result.errors) console.log('HOLD_ERR ' + e)
  stopMonitor()
  for (const c of clients) { try { c.client.end() } catch (_) {} }
  process.exit(0)
})().catch(e => { console.error(e); process.exit(1) })
