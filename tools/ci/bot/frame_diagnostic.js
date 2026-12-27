// Optional, metadata-only diagnostics for synthetic offline clients. Observe
// outgoing frames without changing the stream or logging player data/payloads.
function varint (buffer, offset) {
  let value = 0
  for (let i = 0; i < 5 && offset + i < buffer.length; i++) {
    const b = buffer[offset + i]
    value |= (b & 127) << (7 * i)
    if (!(b & 128)) return { value: value >>> 0, next: offset + i + 1 }
  }
  return null
}
function describe (buffer, compressed) {
  const length = varint(buffer, 0)
  if (!length || length.next + length.value !== buffer.length) return { malformedFrame: true }
  let offset = length.next
  let inflatedSize = null
  if (compressed) {
    const size = varint(buffer, offset)
    if (!size) return { malformedFrame: true }
    inflatedSize = size.value
    offset = size.next
  }
  const packet = inflatedSize ? null : varint(buffer, offset)
  return { frameBytes: length.value, inflatedSize, packetId: packet ? packet.value : null }
}
function installFrameDiagnostic (client) {
  const recent = []
  if (!client || !client.framer || typeof client.framer.on !== 'function') return () => []
  client.framer.on('data', buffer => {
    if (!Buffer.isBuffer(buffer)) return
    const compressed = !!client.compressor
    recent.push({ state: client.state, compressed, ...describe(buffer, compressed) })
    if (recent.length > 12) recent.shift()
  })
  return () => recent.slice()
}
module.exports = { describe, installFrameDiagnostic }
