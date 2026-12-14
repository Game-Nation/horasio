// Regression test using a fake Mineflayer transport; no server or network needed.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const cp = require('node:child_process');
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hold-test-'));
try {
  const mod = path.join(dir, 'mineflayer'); fs.mkdirSync(mod);
  fs.writeFileSync(path.join(mod, 'index.js'), `
    const EventEmitter = require('node:events');
    exports.createBot = () => {
      const bot = new EventEmitter(); bot._client={write: () => {}};
      bot.quit = () => { bot.emit('end', 'quit'); };
      bot.physics = {movementSpeedAttribute:'speed', simulatePlayer: s => ({pos: {x: NaN, y: 1, z: 2}})};
      const scenario = process.env.TEST_SCENARIO;
      if (scenario === 'success' || scenario === 'disconnect' || scenario === 'invalid' || scenario === 'invalidphysics' || scenario === 'kick') {
        setTimeout(() => bot.emit('spawn'), 5);
        if (scenario === 'disconnect') setTimeout(() => bot.emit('end', 'lost'), 100);
      }
      if (scenario === 'invalid' || scenario === 'invalidphysics') setTimeout(() => bot._client.write('position_look', { x: 1, yaw: NaN, pitch: 0 }), 100);
      if (scenario === 'invalidphysics') setTimeout(() => bot.physics.simulatePlayer({pos:{x:1,y:2,z:3}, vel:{x:0,y:0,z:0}, yaw:0, pitch:0, onGround:true, control:{forward:true}, attributes:{speed:{value:0.1,modifiers:[]}}}), 100);
      if (scenario === 'kick') setTimeout(() => { bot.emit('kicked', 'problem-' + 'x'.repeat(300)); bot.emit('end', 'lost'); }, 100);
      if (scenario === 'late') setTimeout(() => bot.emit('spawn'), 100);
      return bot;
    };
  `);
  function run(scenario) {
    const output = cp.execFileSync(process.execPath, ['tools/ci/bot/hold.js','localhost','25565','2','1','test','2'], {
      cwd: path.join(__dirname, '..'), encoding:'utf8', timeout:5000,
      env:{...process.env, NODE_PATH:dir, MOTION:'idle', BOT_JOIN_TIMEOUT_MS:'30', TEST_SCENARIO:scenario, BOT_DIAG_BAD_MOVEMENT:'1'}
    });
    return {json:JSON.parse(output.split('\n').find(line=>line.startsWith('HOLD_JSON ')).slice(10)), output};
  }
  const ok = run('success');
  assert.equal(ok.json.joined, 2); assert.equal(ok.json.still_connected, 2); assert.match(ok.output,/VERDICT test: HELD/);
  const disconnected = run('disconnect');
  assert.equal(disconnected.json.joined, 2); assert.equal(disconnected.json.still_connected, 0);
  assert.equal(disconnected.json.dropped_during_hold, 2); assert.match(disconnected.output,/VERDICT test: BROKE/);
  const late = run('late');
  assert.equal(late.json.joined, 0); assert.equal(late.json.still_connected, 0); assert.match(late.output,/VERDICT test: BROKE/);
  const invalid = run('invalid');
  assert.ok(invalid.json.errors.some(e => e.includes('invalid outbound position_look: yaw=NaN')));
  const invalidPhysics = run('invalidphysics');
  assert.ok(invalidPhysics.json.errors.some(e => e.includes('invalid physics input:')));
  const kicked = run('kick');
  assert.ok(kicked.json.errors.some(e => e.length > 120 && e.includes('problem-')));
  assert.ok(Object.values(kicked.json.error_counts).some(n => n === 2));
  console.log('hold bots: 3 scenarios passed (connected, disconnected, late spawn)');
} finally {fs.rmSync(dir, {recursive:true,force:true});}
