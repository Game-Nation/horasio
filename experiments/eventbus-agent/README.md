# Experimental early EventBus naming agent — NOT deployed

This is a **server-side experiment**, not a Forge client change and not a
complete mod/plugin solution. Do not install it on a live server or a valuable
world. The modpack, server JARs and upstream EventBus source are not included or
modified. Independently implemented against observed behavior, no upstream code
is copied.

## Evidence and hypothesis

In an earlier, incomplete, network-isolated CatServer 1.16.5 / Forge 36.2.39
diagnostic, three `RuntimeDistCleaner` invalid-dist messages involved
client-only outer renderer classes of a locally supplied mod. The earlier log
also reached `Done`; these warnings **do not by themselves prove server boot
failure**. Their stack goes through `Class.getSimpleName` and
`ASMEventHandler.getUniqueName` during listener wrapper generation. Local
bytecode inspection of separately supplied EventBus 4.0.0 found two
`Class.getSimpleName` calls in that private naming method. The modpack was not
modified and the log does not establish what later gameplay does.

The opt-in Java instrumentation agent replaces only those two calls in the
specified method with a locally implemented binary-name fragment. This avoids
reflectively loading the enclosing class *for wrapper naming*. EventBus's own
unique counter and dispatch mechanism are not replaced. Generated wrapper names
may differ for local, anonymous, nested or array classes; they are not claimed
to have full `Class.getSimpleName` parity. A fixed original target-class SHA-256
and exactly two expected bytecode callsites are required for transformation.
Wrong hash, unexpected method layout or transformer exception emits **NOT
APPLIED** and leaves the original class in place. Java instrumentation may
continue loading an unmodified class; this is **not** a fail-closed server
launcher or a guarantee that the patch ran. The `applied` message means the
transformer returned altered bytes, not proof that later transformers or the
whole server behave correctly.

The agent uses internal JDK ASM with `--add-exports`, early instrumentation,
and a separate bootstrap helper; these are version/classloader-sensitive.
Missing exports, helper or malformed explicit fingerprint can make agent
initialization abort the JVM. An early development attempt put agent transformer
classes on the bootstrap classpath and caused an `IllegalAccessError` and JVM
abort; the current build separates helper and transformer JARs and passed the
local tests below. Do not infer production safety from that correction.

## Local bounded oracle

A separately supplied EventBus 4.0.0 JAR from a local CatServer installation
was used with its runtime libraries; no game or server was started. Observed
EventBus JAR SHA-256:
`8754a57ff4d15dffcab15f50b691f4a9c1108b057fbcfff5c915ce928c41f84e`.
Target `ASMEventHandler.class` SHA-256:
`13575052aa95f2ce6967571ff0008abd1917893196f9d34e140ffc03bdc5de90`.
This is **not** evidence for target Forge 36.2.42 or another EventBus build.

With a synthetic listener class whose enclosing class is deliberately blocked,
using actual local EventBus methods:

1. Unmodified `getUniqueName` failed with `NoClassDefFoundError`; the transformed
   method generated a name. An ordinary synthetic name matched exactly.
2. A deliberately wrong target fingerprint left the baseline failure in place.
3. The real EventBus `ASMEventHandler` constructed a wrapper and invoked the
   synthetic listener once after transformation; baseline wrapper construction
   failed for the blocked outer class.
4. Actual EventBus registration of two synthetic listeners, two event posts and
   unregistration of one listener produced the expected 1/1 then 1/2 counts
   with the transform. Baseline registration failed for the blocked outer class.

The oracle does **not** run the mod that produced the old log, Forge's actual
`RuntimeDistCleaner`, the Minecraft server, any client, world or plugins. It
does not establish registry, mod/plugin, protocol or real-world parity. Other
errors can remain, and the diagnostic itself was incomplete. No performance or
24-hour claim is supported.

Reproduce only in an isolated, authorized environment with full JDK 11 and a
separately supplied local EventBus JAR and its dependency classpath:

```sh
export EVENTBUS_JAR=/private/runtime/eventbus-4.0.0.jar
export ORACLE_RUNTIME_CLASSPATH='/private/runtime/libraries/*'
bash experiments/eventbus-agent/test-oracle.sh
```

The harness compiles only synthetic test classes, builds two temporary agent
JARs, places the selected EventBus first on its classpath, calculates the target
class hash, and removes its scratch directory. No binaries are published. The
separate `tests/test_eventbus_agent.py` uses an entirely synthetic stub instead
of Forge; it also checks disabled mode, wrong fingerprints and no-overwrite
building. Neither test accepts the Minecraft EULA or executes a game.

**Next:** review whether the old log's concrete handler needs registration at
all on a dedicated server, obtain a complete isolated target runtime, assess
all affected listeners and classloader behavior, and test with the actual mod
and unchanged client only after appropriate EULA acceptance and isolation. Do
not bypass the existing candidate launch guard.

Hosted synthetic-stub smoke tests succeeded at `6dce12ac` in [run 49646610615](https://github.com/iZentric/horasio/actions/runs/49646610615); the profile job was skipped. That job did **not** use the actual EventBus JAR, a game, a client or the private modpack. The actual EventBus comparison described above ran locally only.
