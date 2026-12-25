'use strict'
// Lightweight 1.16.5 protocol-only diagnostic. Does not emulate Forge mods,
// terrain, physics or actions, and is NOT comparable to Mineflayer gameplay.
const mc = require('minecraft-protocol')
const { autoVersionForge } = require('minecraft-protocol-forge')
const { startResourceMonitor } = require('./resource_monitor')
const { updatePosition, advance } = require('./protocol_motion')
const [host, port, count, seconds, label] = process.argv.slice(2)
const N = Number(count), duration = Number(seconds) * 1000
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
    const client = mc.createClient({ host, port: Number(port), username: 'OxiBot' + shard + String(i).padStart(2, '0'), auth: 'offline', version: false, hideErrors: true })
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
  const times = await Promise.all(Array.from({ length: N }, async (_, i) => { if (spacing) await sleep(i * spacing); return join(i) }))
  holding = true
  const status = () => console.log('HOLD_STATUS ' + JSON.stringify({ label, at: Date.now(), target: N, alive: alive() }))
  status()
  const reporter = setInterval(status, 5000)
  const mover = setInterval(() => {
    for (const c of clients) if (c.spawned && !c.dead && c.position) {
      c.position = advance(c.position, c.step++)
      c.client.write('position', { x: c.position.x, y: c.position.y, z: c.position.z, onGround: true })
      moves++
    }
  }, 250)
  await sleep(duration)
  clearInterval(mover); clearInterval(reporter); status(); holding = false
  const left = alive()
  const result = { label, requested: N, joined, still_connected: left, peak_held: left,
    broke_at: left === N ? null : N, hold_seconds: seconds, rtt_median_ms: null,
    rungs: [{ target: N, joined_now: joined, alive: left, lost: N - left, join_ms: times.filter(Number.isFinite) }],
    errors: [...errors.keys()].slice(0, 8), error_counts: Object.fromEntries(errors) }
  console.log('HOLD_JSON ' + JSON.stringify(result))
  console.log('PROTOCOL_DIAG ' + JSON.stringify({ label, moves, corrections, scope: 'synthetic movement packets; not physics, actions or real Forge' }))
  console.log('VERDICT ' + label + ': ' + (left === N ? 'HELD all ' + left + ' for ' + seconds + 's' : 'BROKE at ' + N + ' -- held ' + left + ' of ' + N))
  for (const e of result.errors) console.log('HOLD_ERR ' + e)
  stopMonitor()
  for (const c of clients) { try { c.client.end() } catch (_) {} }
  process.exit(0)
})().catch(e => { console.error(e); process.exit(1) })
