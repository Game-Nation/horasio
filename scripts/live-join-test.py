"""Real login test against a 1.16.5 server (protocol 754), stdlib only.
Connects, sends Handshake(login) + LoginStart, follows Set Compression and
Login Success, waits for Join Game (play 0x26), then disconnects.
Prints JOIN_OK or JOIN_FAIL with the server's own reason. Never kills anything.
Env: JOIN_HOST (default 127.0.0.1), JOIN_PORT (default 25574), JOIN_NAME."""
import os, socket, struct, sys, time, zlib, json

HOST = os.environ.get("JOIN_HOST", "127.0.0.1")
PORT = int(os.environ.get("JOIN_PORT", "25574"))
NAME = os.environ.get("JOIN_NAME", "OxiBot%04d" % (int(time.time()) % 10000))
DEADLINE = time.time() + 30


def vi(n):
    out = b""
    while True:
        b = n & 0x7F
        n >>= 7
        out += bytes([b | (0x80 if n else 0)])
        if not n:
            return out


def enc_str(s):
    b = s.encode()
    return vi(len(b)) + b


def read_varint(buf, i):
    n = 0
    shift = 0
    while True:
        b = buf[i]
        i += 1
        n |= (b & 0x7F) << shift
        shift += 7
        if not (b & 0x80):
            return n, i


class Conn:
    def __init__(self, sock):
        self.s = sock
        self.buf = b""
        self.threshold = -1

    def _fill(self):
        c = self.s.recv(65536)
        if not c:
            raise EOFError("server closed the connection")
        self.buf += c

    def _take(self, n):
        while len(self.buf) < n:
            self._fill()
        out, self.buf = self.buf[:n], self.buf[n:]
        return out

    def _varint_stream(self):
        n = 0
        shift = 0
        while True:
            b = self._take(1)[0]
            n |= (b & 0x7F) << shift
            shift += 7
            if not (b & 0x80):
                return n

    def send(self, body):
        if self.threshold >= 0:
            frame = vi(0) + body if len(body) < self.threshold else vi(len(body)) + zlib.compress(body)
        else:
            frame = body
        self.s.sendall(vi(len(frame)) + frame)

    def recv_packet(self):
        length = self._varint_stream()
        data = self._take(length)
        if self.threshold >= 0:
            dlen, i = read_varint(data, 0)
            data = data[i:] if dlen == 0 else zlib.decompress(data[i:])
        pid, i = read_varint(data, 0)
        return pid, data[i:]


def main():
    s = socket.create_connection((HOST, PORT), timeout=10)
    c = Conn(s)
    host = HOST.encode()
    hs = b"\x00" + vi(754) + vi(len(host)) + host + struct.pack(">H", PORT) + vi(2)
    c.send(hs)
    c.send(b"\x00" + enc_str(NAME))
    state = "login"
    while time.time() < DEADLINE:
        s.settimeout(max(1.0, DEADLINE - time.time()))
        pid, body = c.recv_packet()
        if state == "login":
            if pid == 0x03:
                c.threshold, _ = read_varint(body, 0)
                continue
            if pid == 0x00:
                reason, _ = body.decode("utf-8", "replace"), None
                print("JOIN_FAIL disconnect: " + reason[:300])
                return 1
            if pid == 0x02:
                state = "play"
                print("LOGIN_OK name=%s" % NAME)
                continue
            if pid == 0x01:
                print("JOIN_FAIL server asks for encryption (online-mode); bot needs offline-mode")
                return 1
        else:
            if pid == 0x26:
                eid = struct.unpack(">i", body[:4])[0]
                print("JOIN_OK entity_id=%d name=%s" % (eid, NAME))
                s.close()
                return 0
    print("JOIN_FAIL timeout waiting for Join Game (state=%s)" % state)
    return 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as e:
        print("JOIN_FAIL %s: %s" % (type(e).__name__, e))
        sys.exit(1)
