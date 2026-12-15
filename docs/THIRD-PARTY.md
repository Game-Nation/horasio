# Third-party components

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
