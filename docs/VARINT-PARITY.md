# PacketBuffer VarInt: bounded Java/Rust comparisons

This is one protocol primitive, not a Rust server, a replacement for Forge,
or proof of mod/plugin compatibility. The experimental reader is not wired
into a server or JNI; do not deploy it on the strength of these comparisons.

## Local receipt

A locally available CatServer 1.16.5 runtime contained an SRG-mapped server
JAR with SHA-256
`9758a24aa0aa8312ed91e14a7db096f7d87524f2be33edcffbd7d828eaa391d2`;
its accompanying `extra` JAR (including Netty) SHA-256 was
`1892828be0713d0d2b2b8003103e97c9b28b37b916bea54bd18c72e3c18fb683`.
These identify the actual inputs, not independent proof of their upstream
provenance or authenticity. They were not committed or redistributed. This
was a direct invocation of the local mapped `PacketBuffer` class, not a server
boot or a client connection. Oracle Java was AdoptOpenJDK 11.0.10+9; Rust was
1.92.0-nightly, both in disposable build storage. These old/third-party
runtimes are not a production recommendation.

Bytecode query `tools/rea_vanilla.py --jar <srg.jar> net.minecraft.network.PacketBuffer`
identified the exact methods below; mappings in other supplied runtimes may
differ. The local JAR's independent vanilla provenance is not established.

| Java method | Rust function | Local result |
| --- | --- | --- |
| `func_150787_b(int)` | `codec::encode_varint` | 269 byte-for-byte writes matched, seed 1165 |
| `func_150792_a()` | `codec::decode_varint` | 10,523 read values/errors/consumption matched, seed 1165 |

The read input includes empty/truncated buffers, non-canonical representations,
all 256 fifth-byte values, all 256 sixth-byte values, trailing bytes, and 10,000
seeded random byte strings. SHA-256 of the newline-delimited generated hex
input is `75b6c20c9ff4c745e0ab5f6450f3a435a0261e59e46ca1ea390e567fa6e5eacd`.
An incomplete input can consume bytes before failing; a sixth byte is consumed
before the `VarInt too big` error. The Rust API reports this count so callers
can model the Java behavior rather than silently rolling it back. These cases
are a finite sample, not exhaustive proof of all byte strings. There is no
benchmark or before/after performance claim.

## Reproduce with private inputs

Provide a legally acquired, compatible local runtime and Netty classpath. First
query the actual JAR and confirm both method descriptors and behavior; do not
assume SRG names on a differently mapped or modified build. Build the two Cargo
examples for `oxihybrid-net-stage`; compile the two Java oracle sources into a
scratch directory. The full workspace build may need access to its existing
Rust dependencies. Keep all game JARs and compiled output out of Git.

```sh
export ORACLE_RUNTIME_CLASSPATH='/private/srg.jar:/private/extra.jar'
python3 tools/rea_vanilla.py --jar /private/srg.jar net.minecraft.network.PacketBuffer func_150787_b
python3 tools/rea_vanilla.py --jar /private/srg.jar net.minecraft.network.PacketBuffer func_150792_a
cargo build --manifest-path native/Cargo.toml -p oxihybrid-net-stage --example varint_probe --example varint_read_probe
mkdir -p /private/scratch/oracle
javac -d /private/scratch/oracle tools/parity/VarIntOracle.java tools/parity/VarIntReadOracle.java
python3 tools/parity/varint.py --java-classpath "/private/scratch/oracle:$ORACLE_RUNTIME_CLASSPATH" --java-method func_150787_b --rust-probe "$PWD/native/target/debug/examples/varint_probe"
python3 tools/parity/varint_read.py --java-classpath "/private/scratch/oracle:$ORACLE_RUNTIME_CLASSPATH" --java-method func_150792_a --rust-probe "$PWD/native/target/debug/examples/varint_read_probe"
```

The affected-harness gate now requires both `VARINT_WRITE_METHOD` and
`VARINT_READ_METHOD`; it remains fail-closed when the runtime or approval is
not provisioned. No branch protection, CI approval, runtime provisioning, or
regression issue automation is claimed.
