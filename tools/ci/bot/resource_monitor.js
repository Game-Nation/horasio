// Opt-in benchmark diagnostics; this never controls or repairs a client.
const { monitorEventLoopDelay, performance } = require('node:perf_hooks')
const fs = require('node:fs')
function startResourceMonitor (label, population) {
  let cpus = 'unavailable'
  try { cpus = /^Cpus_allowed_list:\s*(.+)$/m.exec(fs.readFileSync('/proc/self/status', 'utf8'))?.[1] || cpus } catch (_) {}
  console.log('BOT_AFFINITY ' + JSON.stringify({ label, cpus }))
  const delay = monitorEventLoopDelay({ resolution: 20 })
  delay.enable()
  let cpu = process.cpuUsage()
  let time = process.hrtime.bigint()
  let elu = performance.eventLoopUtilization()
  const timer = setInterval(() => {
    const nextTime = process.hrtime.bigint()
    const nextCpu = process.cpuUsage()
    const elapsedUs = Number(nextTime - time) / 1000
    const cpuUs = nextCpu.user + nextCpu.system - cpu.user - cpu.system
    const nextElu = performance.eventLoopUtilization()
    const intervalElu = performance.eventLoopUtilization(nextElu, elu)
    const ms = n => Number.isFinite(n) && n >= 0 ? +(n / 1e6).toFixed(2) : null
    const record = {
      label, at: Date.now(), ...population(),
      interval_ms: +(elapsedUs / 1000).toFixed(1),
      cpu_cores: elapsedUs > 0 ? +(cpuUs / elapsedUs).toFixed(3) : null,
      rss_mb: +(process.memoryUsage().rss / 1048576).toFixed(1),
      event_loop_utilization: +intervalElu.utilization.toFixed(3),
      event_loop_delay_p99_ms: ms(delay.percentile(99)),
      event_loop_delay_max_ms: ms(delay.max)
    }
    console.log('BOT_RESOURCE ' + JSON.stringify(record))
    delay.reset(); cpu = nextCpu; time = nextTime; elu = nextElu
  }, 5000)
  timer.unref()
  return () => { clearInterval(timer); delay.disable() }
}
module.exports = { startResourceMonitor }
