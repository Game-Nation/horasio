package ro.oxihybrid.core;

import java.nio.ByteBuffer;

/**
 * Native method declarations, in one class, so their JVM symbol names are
 * predictable and reviewable.
 *
 * <p><b>The rule this class exists to enforce.</b> A JVM does not bind native
 * methods by a friendly name. It computes exactly one symbol from the declaring
 * class and the method:
 *
 * <pre>
 *   ro.oxihybrid.core.NativeLibrary.afkDecideAll
 *     -&gt; Java_ro_oxihybrid_core_NativeLibrary_afkDecideAll
 * </pre>
 *
 * If that string is not in the shared object, {@code System.load} still
 * succeeds — the library is fine — and the first <em>call</em> throws
 * {@link UnsatisfiedLinkError}. Every caller in this mod catches {@link
 * Throwable} and falls back to Java by design, so the failure mode is not a
 * crash: the server runs, everything works, and the native path is never used.
 * That is the expensive kind of bug, and it is why
 * {@code bench/verify_jni_names.py} compares these declarations against the
 * symbols Rust exports on every push.
 *
 * <p><b>Batching, not per-item calls.</b> Every method here resolves a whole
 * array in one call. A JNI call costs more than the arithmetic it wraps, so one
 * call per tick beats one call per player, though both are correct.
 */
public final class NativeLibrary {

    private NativeLibrary() {
    }

    /**
     * Resolves the idle decision for {@code n} players in one call.
     *
     * @return 0 on success, negative on refusal (in which case every element of
     *         {@code out} is "Java must decide" and the caller runs upstream's
     *         code for every player).
     */
    public static native int afkDecideAll(long[] lastActivity, byte[] notAfk,
                                          byte[] canAutoAfk, byte[] kickExempt,
                                          long now, long autoAfkSecs, long autoKickSecs,
                                          byte[] out, int n);

    // The four spatial-hash methods are NOT declared here, and that is a
    // deliberate boundary: their JVM symbol names derive from the declaring
    // class, and they are declared by `ro.oxihybrid.jni.NativeBindings` in the
    // `hybrid` module. Declaring them here as well would ask the verifier for
    // four symbols (`Java_ro_oxihybrid_core_NativeLibrary_hashedPairs`, ...)
    // that no crate exports -- an invented contract, which is the exact class
    // of mistake this file exists to prevent.

    /**
     * One lit-stove tick, in place.
     *
     * @deprecated not on any hot path yet: the Farmer's Delight patch is not
     *             applied to a jar this build produces, so nothing calls it.
     */
    @Deprecated
    public static native int stoveCookStep(int[] times, int[] totals,
                                           byte[] occupied, byte[] ready, int n);

    /** @deprecated not on any hot path yet; see {@link #stoveCookStep}. */
    @Deprecated
    public static native int stoveCoolStep(int[] times, int[] totals, int n);

    /** @deprecated not on any hot path yet; see {@link #stoveCookStep}. */
    @Deprecated
    public static native int stoveCountReady(byte[] ready, int n);

    /**
     * Compresses {@code input_len} bytes of the direct buffer {@code input}
     * into the direct buffer {@code output}.
     *
     * <p><b>Direct buffers, not arrays.</b> A {@code byte[]} reaching JNI goes
     * through {@code GetByteArrayElements}, which is allowed to COPY. On a
     * packet that copy is exactly the garbage this method exists to prevent, so
     * the buffers here must be direct and are addressed in place. The JVM never
     * moves them.
     *
     * <p>Returns the number of bytes written, or a negative code. On any
     * negative return the caller must compress with the JDK's {@code Deflater}
     * into the same output buffer; nothing was written.
     *
     * <p>The output buffer must have at least {@link #packetBound(int)} bytes;
     * a smaller one is refused rather than truncated.
     */
    public static native int packetDeflate(ByteBuffer input, int inputLen, ByteBuffer output);

    /**
     * Decompresses the zlib stream at the start of {@code input} into
     * {@code output}, using at most {@code outputLen} bytes of the latter.
     *
     * <p>Returns the decompressed length, {@code -2} when the output was too
     * small, {@code -3} when the bytes are not a zlib stream this can read, or
     * another negative code for a refusable call. On {@code -3} the caller must
     * let the JDK raise the error, so the message the player sees stays
     * vanilla's.
     */
    public static native int packetInflate(ByteBuffer input, int inputLen,
                                          ByteBuffer output, int outputLen);

    /**
     * The output size to reserve for {@code inputLen} input bytes -- zlib's
     * {@code compressBound}. Exported so nothing on the Java side hardcodes
     * the formula.
     */
    public static native int packetBound(int inputLen);

    /**
     * The whole section-arena surface in one opcode-dispatched call: off-heap
     * chunk-section storage with stable handles (the ForgeRust plan,
     * reimplemented). Returns {@code >= 0} on success (created id, new handle,
     * byte count, moved count or new capacity) and {@code < 0} on refusal.
     * {@code arg} is the arena id, or {@code (id << 32) | handle} for the ops
     * that take both.
     */
    public static native long sectionArena(int op, long arg, byte[] data, int[] out);

    // ---------------------------------------------------------------------
    // State the performance kernels need. Deliberately not a getter chain:
    // three fields and one counter, because a fallback that is never counted is
    // a fallback nobody notices, and the whole point of the counter is that the
    // server can say "the native path declined 40 times" instead of quietly
    // being slow and looking fine.
    // ---------------------------------------------------------------------

    private static volatile boolean loaded;
    private static volatile long perfFallbacks;
    private static volatile String lastPerfFailure;

    /**
     * Whether the native libraries are present and passed their contract check.
     *
     * <p>Set by whatever loads the libraries. Defaults to false, which is the
     * safe direction: a mod jar with no natives behaves like the stock server.
     */
    public static boolean isLoaded() {
        return loaded;
    }

    /** Called by the loader once {@link NativeProbe} has vouched for the ABI. */
    public static void markLoaded() {
        loaded = true;
    }

    /**
     * Record a refusal from the performance path.
     *
     * <p>Not an exception and not a stack trace per call: the first one logs, the
     * rest increment. A per-call stack trace on a path that runs every tick would
     * turn a fallback into an outage.
     */
    public static void notePerfFallback(Throwable cause) {
        perfFallbacks++;
        if (lastPerfFailure == null) {
            lastPerfFailure = cause.getClass().getSimpleName()
                    + (cause.getMessage() == null ? "" : ": " + cause.getMessage());
            java.util.logging.Logger.getLogger("OxiHybrid")
                    .warning("performance kernel declined, Java decides from now on: "
                             + lastPerfFailure);
        }
    }

    /** How many times a performance kernel refused since boot. */
    public static long perfFallbackCount() {
        return perfFallbacks;
    }

    /** The first refusal's cause, or null. */
    public static String lastPerfFailure() {
        return lastPerfFailure;
    }

    /**
     * Block-light propagation over a dense {@code dx*dy*dz} box, in place.
     * {@code light} holds emitted levels on entry. Synthetic parity only; not
     * wired to any tick path (LIGHT-02 in docs/NEXT.md).
     *
     * @return 0 on success, negative on refusal (the caller keeps its own light data).
     */
    public static native int lightPropagate(byte[] opaque, byte[] light, int dx, int dy, int dz);

    /**
     * Full light engine (kernel #23): skylight + block light over one dense
     * box, in place — clean-room on the public Starlight IDEAS (the code is
     * ours, LGPL does not permit copying). {@code light} holds block-source
     * levels on entry; {@code y = dy-1} is the sky boundary of the box.
     * Parity is judged by a Dijkstra oracle on random worlds in CI.
     *
     * @return 0 on success, negative on refusal (caller keeps vanilla light).
     */
    public static native int lightFullPropagate(byte[] opaque, byte[] light, int dx, int dy, int dz);

    // THE OFF-HEAP STORE (static_store, door 2 in docs/RUST-STATUS.md C).
    // The Rust side has exported every one of these since aac8bd1
    // (native/kernels/static_store/src/jni.rs) and NOTHING on the Java side
    // had ever named them -- the exports were dormant, the store had zero
    // call sites, and "off-heap" existed only in prose. Declaring them here
    // is what makes the first live put/get possible; the self-test drives
    // init -> put -> used -> get -> clear on real bytes at boot, and the
    // receipt prints "static_store: used=..." so the number reaches RAPORT.
    public static native int storeInit(long capacity);
    public static native int storePut(long key, java.nio.ByteBuffer src, int len);
    public static native int storeGet(long key, java.nio.ByteBuffer dst, int dstCap);
    public static native int storeRemove(long key);
    public static native int storeEntries();
    public static native long storeUsed();
    public static native long storeCapacity();
    public static native int storeClear();
    public static native int storeAbiVersion();

    // THE REDSTONE ENGINE (kernel #22, patterns from MCHPRS, MIT). The plot is
    // state, so this surface is handles-into-Rust, not byte batches: redstoneNew
    // returns an opaque positive long, every other call takes it back and any
    // stale or freed handle answers a negative code instead of faulting. Block
    // kinds are the ints the Rust decoder (native/kernels/redstone/src/jni.rs)
    // maps one-to-one onto crate::Block; repeat it there, never here.
    /** Redstone plot kind: air (removes). */
    public static final int RS_AIR = 0;
    /** Redstone plot kind: torch, the level-15 source. */
    public static final int RS_TORCH = 1;
    /** Redstone plot kind: wire, power 0..=15. */
    public static final int RS_WIRE = 2;
    /** Redstone plot kind: lamp, lit by incoming power. */
    public static final int RS_LAMP = 3;
    /** Redstone plot kind: repeater, facing/delay each 0..=3. */
    public static final int RS_REPEATER = 4;
    /** Redstone plot kind: solid transmission block. */
    public static final int RS_SOLID = 5;

    /** Creates a plot; returns its handle (> 0), or 0 if the registry is unusable. */
    public static native long redstoneNew();
    /** Places or replaces one block; facing/delay are read for repeaters only. */
    public static native int redstonePlace(long plot, int x, int y, int z,
                                           int kind, int facing, int delay);
    /** Removes one block (kind AIR semantics) and lets the next update drain it. */
    public static native int redstoneRemove(long plot, int x, int y, int z);
    /** One redstone tick; returns the number of updates processed, or < 0 on refusal. */
    public static native int redstoneTick(long plot);
    /** Current wire/source power at a cell, 0..=15, or -11 on a bad handle. */
    public static native int redstonePowerAt(long plot, int x, int y, int z);
    /** 1 when the cell is a lit lamp, 0 otherwise, -11 on a bad handle. */
    public static native int redstoneIsLit(long plot, int x, int y, int z);
    /** Drops a plot; its handle is permanently invalid afterwards. */
    public static native int redstoneFree(long plot);

    // THE GC-FREE POOL (kernel #24, "GC cannot exist on this path"): one
    // allocation at boot owns every hot byte buffer off-heap; steady state
    // does zero allocations (CI proves it with a counting global_allocator),
    // so the JVM collector has nothing to collect on this path. Fail-open:
    // every call answers a negative code and callers keep Java buffers.
    /** Creates the process-wide pool; 0 ok, 2 already, negative refused. */
    public static native int gcPoolInit(long blocks, int blockBytes);
    /** Takes one block; returns its handle (> 0), -5 exhausted, -6 not init. */
    public static native long gcPoolGet();
    /** Returns a block; 0 ok, negative on bad handle / double-put. */
    public static native int gcPoolPut(long handle);
    /** Blocks currently handed out (boot receipt). */
    public static native long gcPoolUsed();
    /** Total blocks in the pool. */
    public static native long gcPoolBlocks();
    /** Bytes per block. */
    public static native int gcPoolBlockBytes();

    // THE AI DECISION KERNEL (#26, first queue multiplier): ONE call per tick
    // for the whole mob lot — activation range 48, far-AI staggered 1/4 per
    // tick (stable by id), path recompute every 60 ticks with a 4-per-tick
    // budget, urgent bypass (hurt/target), water never throttled. Flags in:
    // 1=goal, 2=hurt(urgent), 4=water, 8=attack(urgent). Flags out:
    // 1=AI now, 2=path now, 4=urgent. Fail-open: negative rc = Java decides.
    public static final int AI_F_GOAL = 1;
    public static final int AI_F_HURT = 2;
    public static final int AI_F_WATER = 4;
    public static final int AI_F_ATTACK = 8;
    public static final int AI_O_AI_NOW = 1;
    public static final int AI_O_PATH_NOW = 2;
    public static final int AI_O_URGENT = 4;
    /** One decision pass over the whole lot; 0 ok, negative = Java decides. */
    public static native int aiDecideAll(int[] dist2, byte[] flags, int[] ids,
                                         long tick, byte[] out, int n);

    // THE PHYSICS DECISION KERNEL (#28, Paper-style "skip sleeping entities",
    // batched): flags in — 1 onGround, 2 velocity-0, 4 hurt(never sleeps),
    // 8 in fluid(never), 16 ridden(never), 32 far; asleepFor kept by Java
    // across ticks (written in place); out — 1 physics now, 2 sleep,
    // 4 staggered. Fail-open: negative rc = Java integrates everything.
    public static final int PH_ON_GROUND = 1;
    public static final int PH_VELOCITY_0 = 2;
    public static final int PH_HURT = 4;
    public static final int PH_IN_FLUID = 8;
    public static final int PH_RIDDEN = 16;
    public static final int PH_FAR = 32;
    public static final int PH_O_NOW = 1;
    public static final int PH_O_SLEEP = 2;
    public static final int PH_O_STAGGER = 4;
    /** One physics decision pass; asleepFor is updated in place. */
    // Hoppers (#27): vanilla 8-tick cooldown, pull-priority, push fallback.
    public static final int HOPPER_COOLDOWN = 8;
    public static final int H_CAN_PULL = 1;
    public static final int H_CAN_PUSH = 2;
    public static final int HO_O_PULL = 1;
    public static final int HO_O_PUSH = 2;
    public static final int HO_O_IDLE = 4;

    public static native int hoppersDecideAll(int[] cooldown, byte[] can,
        byte[] out, int n);

    public static native int physicsDecideAll(byte[] flags, int[] asleepFor,
                                              long tick, byte[] out, int n);
}
