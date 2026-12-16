const assert = require('assert')
const { EventEmitter } = require('events')
const { describe, installFrameDiagnostic } = require('../tools/ci/bot/frame_diagnostic')
// Uncompressed within the compressed protocol: packet 0x12 and 25 data bytes.
const frame = Buffer.concat([Buffer.from([27, 0, 0x12]), Buffer.alloc(25)])
assert.deepStrictEqual(describe(frame, true), { frameBytes: 27, inflatedSize: 0, packetId: 0x12 })
assert.deepStrictEqual(describe(Buffer.from([2, 3]), true), { malformedFrame: true })
const client = { framer: new EventEmitter(), compressor: {}, state: 'play' }
const get = installFrameDiagnostic(client)
for (let i = 0; i < 20; i++) client.framer.emit('data', frame)
assert.strictEqual(get().length, 12)
assert.strictEqual(get()[0].packetId, 0x12)
assert.ok(!JSON.stringify(get()).includes('000000'))
console.log('frame diagnostics: frame parsing and bounded metadata passed')
