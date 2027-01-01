"""Minecraft status ping (read-only, no login) against 127.0.0.1:25574.
Exit 0 only if the reply is a status JSON with version and players."""
import os, socket, struct, sys

def vi(n):
    out = b''
    while True:
        b = n & 0x7f
        n >>= 7
        out += bytes([b | (0x80 if n else 0)])
        if not n:
            return out

HOST = os.environ.get('PING_HOST', '127.0.0.1')
PORT = int(os.environ.get('PING_PORT', '25574'))
host = HOST.encode()
hs = b'\x00' + vi(754) + vi(len(host)) + host + struct.pack('>H', PORT) + vi(1)
s = socket.create_connection((HOST, PORT), timeout=10)
s.sendall(vi(len(hs)) + hs + b'\x01\x00')
buf = b''
try:
    while len(buf) < 8192:
        c = s.recv(8192)
        if not c:
            break
        buf += c
except Exception:
    pass
ok = b'version' in buf and b'players' in buf
print('STATUS_OK' if ok else 'STATUS_FAIL', len(buf))
sys.exit(0 if ok else 1)
