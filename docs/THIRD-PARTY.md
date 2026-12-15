# Third-party components

## Horizon packet compression kernel

Repository history (`5e2fb5fb6ebd4a56d5de7d6dc02785794ecf6de0`)
records that `native/kernels/packet_zlib/src/lib.rs` originally copied the
`deflate`, `inflate`, thread-local state and bound from
[pirut/horizon](https://github.com/pirut/horizon), `crates/horizon-accel/src/zlib.rs`,
then modified them. The exact upstream revision used for that original copy was
not recorded. The project's MIT copyright and permission notice is retained in
`third-party/licenses/pirut-horizon-MIT.txt` (retrieved from the GitHub license
API; upstream main observed as `9827e4ae692e7b760916ef9934c634fa75e2b99c`).
This notice does not resolve the missing original-revision provenance. `flate2`
and `zlib-rs` are separate dependencies with their own license terms and notices;
review all dependency notices when distributing a binary.

## Feather (Track B)

[feather-rs/feather](https://github.com/feather-rs/feather/tree/4b152224ca8308c331a00e70dea97e98f6cab9bd),
revision `4b152224ca8308c331a00e70dea97e98f6cab9bd`, is distributed under
Apache-2.0. License: `third-party/licenses/feather-APACHE-2.0.txt`. The build
script fetches the upstream sources locally; the Track B overlay modifies its
login handler. Feather's libcraft and Quill components, minecraft-data
submodule, and transitive crates have their own license notices; audit them
before distributing a compiled server. No Mojang server code is included.

The original project's README describes client/world support, not a guarantee
of compatibility with Forge, the owner's mods or Bukkit plugins.

## FML2 protocol reference

`experiments/track-b/overlay/forge_probe.rs` is an independent experimental
implementation informed by the documented wire format at
https://wiki.vg/Minecraft_Forge_Handshake and the Forge 1.16.5 API documentation
for `net.minecraftforge.fml.network.FMLHandshakeHandler`. It contains no Forge
or Mojang source code. The protocol reference is incomplete and is not a
compatibility guarantee. MinecraftForge 1.16.x describes its own source as
LGPL-2.1 with separate MCP-data restrictions; no Forge or MCP code/data has been
copied by this change.

The wrapper's length-delimited inner-packet layout was cross-checked against
PrismarineJS `node-minecraft-protocol-forge`, revision
`3d86a35acbb50c5a56e8e0ca5db5496230ad4362`, whose `package.json` declares
BSD-3-Clause. No PrismarineJS source or schema was copied into this project;
this is a wire-format observation, not a verified implementation.

Feather license verification for this work: pinned `LICENSE.md` at
`4b152224ca8308c331a00e70dea97e98f6cab9bd`, Git blob
`f49a4e16e68b128803cc2dcea614603632b04eac`, SHA-256
`43070e2d4e532684de521b885f385d0841030efa2b1a20bafb76133a5e1379c1`,
identical to the retained Apache notice above. The upstream `region.rs` has no
file-specific license header. `tools/track-b/apply_overlay.py` changes the
locally fetched `feather/base/src/anvil/region.rs` to add a compressed-sector
boundary guard and adds our independent `region_length.rs`; upstream code is
not vendored in this commit. No other upstream license has been verified for
new copying in this work. Forge, assets, transitive dependencies and generated
data have separate terms; this is not a whole-product license audit.
