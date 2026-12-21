#!/usr/bin/env python3
"""Pin loadbot's FML reply bytes to the three sources that settled the format.

WHY
---
Turn 22 pinned the FML2 login-plugin format from live CatServer traces alone.
A second opinion costs nothing and catches drift: this test builds the answer
bytes with an INDEPENDENT naive encoder (below, written from the specs, not
from loadbot) and asserts that both the pure builders AND the real
Client._handle_fml_loginwrapper path emit exactly those bytes.

The three sources, all read for turn 27's byte-diff:

  1. minecraft-data via PrismarineJS node-minecraft-protocol-forge
     (src/client/data/fml2.json + forgeHandshake3.js):
       fml_loginwrapper = {channel: string, data: buffer[varint]}
       fml_handshake.discriminator = varint mapper
         1 ModList, 2 ModListReply, 3 ServerRegistry, 4 ConfigurationData,
         99 Acknowledgement
       ModList       = modNames[], channels[{name,marker}], registries[{name}]
       ModListReply  = modNames[], channels[{name,marker}],
                       registries[{name,marker}]
       Acknowledgement = void
       login_plugin_response (pc/1.16) = {messageId: varint,
                       data: option(restBuffer)}   -> 0x01 + raw bytes
  2. iceiix/stevenarella (Apache-2.0) protocol/src/protocol/forge.rs:
       fml2::FmlHandshake write: VarInt(2) + triple for ModListReply,
       VarInt(99) for Acknowledgement; write_fml2_handshake_plugin_message
       = String("fml:handshake") + VarInt(len) + inner; LoginPluginResponse
       {message_id, successful: bool, data}.
  3. Turn-22 live traces (loadbot run 49130113091): body
       00 10 "fml:loginwrapper" 0d "fml:handshake" ... -- messageId first,
       packet channel as a plain string, then the fml_loginwrapper struct.

DELIBERATE DEVIATION, PINNED TOO
--------------------------------
loadbot answers ModListReply with registries = 0 (empty). Both references
include registries, and they disagree WITH EACH OTHER on the entry shape
(fml2.json says {name, marker}, stevenarella writes name only) - so an empty
count is decodable by either reading and has been green on CatServer since
turn-22. The direct-path builder (request on fml:handshake itself) is
loadbot's own: neither reference implements it (mpf3 logs and ignores,
stevenarella panics). Both shapes are pinned here so any future change is a
 conscious edit with a failing test, not a silent drift.

Run: python3 bench/verify_fml_bytes.py
"""
from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "ci"))

import loadbot  # noqa: E402

checks = 0
failures: list[str] = []


def check(what: str, ok: bool, detail: str = "") -> None:
    global checks
    checks += 1
    if ok:
        print(f"  ok   {what}")
    else:
        print(f"  FAIL {what} {detail}")
        failures.append(what)


# ---------------------------------------------------------------------------
# Independent naive encoder: its own varint/string helpers, field order
# copied from the specs cited in the module docstring. It must never import
# loadbot's helpers - that would test loadbot against loadbot.
def v(n: int) -> bytes:
    out = b""
    while True:
        b = n & 0x7F
        n >>= 7
        out += bytes([b | (0x80 if n else 0)])
        if not n:
            return out


def st(x: str) -> bytes:
    raw = x.encode()
    return v(len(raw)) + raw


def spec_loginwrapper_response(message_id: int, channel: str,
                               disc: int, inner: bytes) -> bytes:
    """messageId + option-present + {channel, buffer[varint](disc+inner)}."""
    hs = v(disc) + inner
    data = st(channel) + v(len(hs)) + hs
    return v(message_id) + b"\x01" + data


def spec_direct_response(message_id: int, disc: int, inner: bytes) -> bytes:
    return v(message_id) + b"\x01" + v(disc) + inner


# Question frame: LoginPluginRequest body = messageId, packet channel string,
# then fml_loginwrapper{channel:"fml:handshake", data: buffer[varint]}.
def spec_question(message_id: int, disc: int, payload: bytes) -> bytes:
    hs = v(disc) + payload
    data = st("fml:handshake") + v(len(hs)) + hs
    return v(message_id) + st("fml:loginwrapper") + data


# ---------------------------------------------------------------------------
# Golden literals, computed once by the independent encoder above and pasted
# here as hex: if either side changes, the test fails instead of agreeing
# with itself.
#
# ModList question (disc=1): mods ["alpha","beta"], channels
# {"ch:x":"1.0"}, registries ["minecraft:worldgen/biome"].
#
# HANDLER reply golden (messageId 0): loadbot's handler answers with
# registries = 0 (see the msg==1 branch: out += varint(0)) - the pinned
# deliberate deviation from both references, safe under either registry
# entry shape. The parsed registries are still RECORDED (asserted below),
# only the reply omits them.
G_WRAPPER_MODLIST = bytes.fromhex(
    "0001"                                   # mid=0, option present
    "0d666d6c3a68616e647368616b65"           # string "fml:handshake"
    "18"                                     # len(hs)=24
    "02"                                     # disc=2 ModListReply
    "02"                                     # 2 mods
    "05616c706861"                           # "alpha"
    "0462657461"                             # "beta"
    "01"                                     # 1 channel
    "0463683a78" "03312e30"                  # "ch:x" -> "1.0"
    "00"                                     # registries: empty (pinned)
)

# Builder-level golden: the SAME reply but with registries echoed (what the
# pure builder emits when handed a non-empty registry list - the generic
# shape mpf3/stevenarella produce). Proves the builder is not hardcoded to
# the empty case either.
G_WRAPPER_MODLIST_ECHOED = bytes.fromhex(
    "0001"
    "0d666d6c3a68616e647368616b65"
    "31"                                     # len(hs)=49
    "02"
    "02" "05616c706861" "0462657461"
    "01" "0463683a78" "03312e30"
    "01" "186d696e6563726166743a776f726c6467656e2f62696f6d65"
)

# ServerRegistry question (disc=3): Ack = disc 99, void, messageId 1.
G_WRAPPER_ACK = bytes.fromhex(
    "0101"
    "0d666d6c3a68616e647368616b65"
    "01"                                     # len(hs)=1
    "63"                                     # disc=99
)

# Direct path (request on fml:handshake itself): ModListReply, idx=5,
# loadbot's registries=0 shape.
G_DIRECT_MODLIST = bytes.fromhex(
    "0501"                                   # mid=5, present
    "02"                                     # disc=2
    "02" "05616c706861" "0462657461"         # mods
    "01" "0463683a78" "03312e30"             # channels
    "00"                                     # registries: empty (pinned)
)

# Direct path Ack, idx=6.
G_DIRECT_ACK = bytes.fromhex("060163")


def fresh_client() -> loadbot.Client:
    """A Client with no socket: fields only, methods called directly."""
    c = object.__new__(loadbot.Client)
    c.fml_mods = []
    c.fml_channels = {}
    c.fml_registries = []
    c.fml_got_modlist = False
    c.fml_acked = 0
    return c


def main() -> int:
    print("verify_fml_bytes: loadbot FML replies vs fml2.json + stevenarella + traces")

    # --- pure builders vs the independent spec encoder --------------------
    mods = ["alpha", "beta"]
    chans = {"ch:x": "1.0"}
    regs = ["minecraft:worldgen/biome"]
    # Field order straight from fml2.json ModList: modNames, channels
    # [{name,marker}], registries [{name}]. Encoded with THIS file's helpers.
    payload = (v(2) + st("alpha") + st("beta")
               + v(1) + st("ch:x") + st("1.0")
               + v(1) + st("minecraft:worldgen/biome"))
    del mods, chans, regs  # the literals above are the oracle, not variables

    got = loadbot.build_loginwrapper_response(0, 2, payload)
    check("builder: loginwrapper ModListReply (registries echoed) == spec",
          got == G_WRAPPER_MODLIST_ECHOED,
          f"\n    got {got.hex()}\n    exp {G_WRAPPER_MODLIST_ECHOED.hex()}")

    got = loadbot.build_loginwrapper_response(1, 99, b"")
    check("builder: loginwrapper Ack == spec",
          got == G_WRAPPER_ACK,
          f"\n    got {got.hex()}\n    exp {G_WRAPPER_ACK.hex()}")

    out3 = (v(2) + st("alpha") + st("beta")
            + v(1) + st("ch:x") + st("1.0")
            + v(0))
    got = loadbot.build_direct_handshake_response(5, 2, out3)
    check("builder: direct ModListReply (registries=0) == spec",
          got == G_DIRECT_MODLIST,
          f"\n    got {got.hex()}\n    exp {G_DIRECT_MODLIST.hex()}")

    got = loadbot.build_direct_handshake_response(6, 99, b"")
    check("builder: direct Ack == spec", got == G_DIRECT_ACK,
          f"\n    got {got.hex()}\n    exp {G_DIRECT_ACK.hex()}")

    # --- the REAL handler path, bytes captured off a socket-less client ----
    c = fresh_client()
    sent: list[tuple[int, bytes]] = []
    c._send = lambda pid, body: sent.append((pid, body))  # type: ignore[assignment]

    q = spec_question(0, 1, payload)
    handled = c._handle_fml_loginwrapper(q)
    check("handler: ModList question handled", handled is True)
    check("handler: parsed mods echo the question",
          c.fml_mods == ["alpha", "beta"] and c.fml_channels == {"ch:x": "1.0"}
          and c.fml_registries == ["minecraft:worldgen/biome"],
          f"mods={c.fml_mods} chans={c.fml_channels} regs={c.fml_registries}")
    check("handler: reply is serverbound 0x02 with golden bytes",
          len(sent) == 1 and sent[0][0] == 0x02
          and sent[0][1] == G_WRAPPER_MODLIST,
          f"sent={[(p, b.hex()) for p, b in sent]}")

    sent.clear()
    c.fml_acked = 0
    handled = c._handle_fml_loginwrapper(spec_question(1, 3, b"\x00" + st("minecraft:worldgen/biome") + b"\x00"))
    check("handler: ServerRegistry -> Ack golden", handled is True
          and len(sent) == 1 and sent[0][1] == G_WRAPPER_ACK
          and c.fml_acked == 1,
          f"sent={[(p, b.hex()) for p, b in sent]} acked={c.fml_acked}")

    # --- direct path (the shape no reference implements) ------------------
    sent.clear()
    c.fml_mods = ["alpha", "beta"]
    c.fml_channels = {"ch:x": "1.0"}
    c._fml_reply(5)
    check("_fml_reply: direct ModListReply golden",
          len(sent) == 1 and sent[0][0] == 0x02 and sent[0][1] == G_DIRECT_MODLIST,
          f"sent={[(p, b.hex()) for p, b in sent]}")

    sent.clear()
    c._fml_ack(6)
    check("_fml_ack: direct Ack golden",
          len(sent) == 1 and sent[0][1] == G_DIRECT_ACK,
          f"sent={[(p, b.hex()) for p, b in sent]}")

    print(f"{checks - len(failures)}/{checks} passed")
    if failures:
        print("FAILED: " + "; ".join(failures))
        return 1
    print("FML reply bytes: triple-sourced and pinned.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
