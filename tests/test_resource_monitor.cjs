const assert = require('node:assert/strict')
const { startResourceMonitor } = require('../tools/ci/bot/resource_monitor')
const original = console.log
const lines = []
console.log = s => lines.push(s)
const stop = startResourceMonitor('shard', () => ({ phase: 'join', alive: 2 }))
setTimeout(() => {
  try {
    stop(); console.log = original
    const line = lines.find(s => s.startsWith('BOT_RESOURCE '))
    assert.ok(line, 'no resource sample emitted')
    const row = JSON.parse(line.slice('BOT_RESOURCE '.length))
    assert.equal(row.label, 'shard'); assert.equal(row.phase, 'join'); assert.equal(row.alive, 2)
    assert.ok(row.interval_ms >= 4500)
    assert.ok(row.cpu_cores >= 0); assert.ok(row.rss_mb > 0)
    assert.ok(row.event_loop_delay_p99_ms >= 0); assert.ok(row.event_loop_delay_max_ms >= 0)
    assert.ok(row.event_loop_utilization >= 0 && row.event_loop_utilization <= 1)
    console.log('resource monitor: real interval sample, then clean stop')
  } catch (e) { console.error(e); process.exitCode = 1 }
}, 5300)
