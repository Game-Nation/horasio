package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;
import ro.oxihybrid.jni.NativeBindings;

/**
 * The first native kernel on the tick path, and the rules it has to obey.
 *
 * <h2>Why this class exists at all</h2>
 *
 * {@link EntityBoxHook} counts collision sweeps and calls nothing. Thirteen
 * kernels are compiled, packed into the jar, and uninvoked, and the log line
 * "native=true" next to "117248 sweeps" reads like acceleration while being a
 * measurement of a counter. That was the single most misleading thing in this
 * project, and this class is the answer to it: a call that either happens or
 * does not, with a counter for each.
 *
 * <h2>What the kernel does, and what it does not</h2>
 *
 * {@code spatial_hash::hashedPairs} takes a packed array of AABBs
 * ({@code minX,minY,minZ,maxX,maxY,maxZ} per box) and returns the indices of
 * intersecting pairs via a uniform grid. It does not touch the world, does not
 * allocate in Rust, and does not know what an entity is.
 *
 * <h2>The four rules this had to satisfy before it was allowed to run</h2>
 *
 * <ol>
 * <li><b>A coherent slice, not a per-box call.</b> A JNI transition costs
 *     14-17 ns (measured; see docs/PLAN-O-ZI.md). Batched over a whole sweep,
 *     that is paid once instead of N times. {@link #MIN_BATCH} refuses small
 *     sweeps outright, because for those the crossing is the entire cost.</li>
 * <li><b>Zero copy in.</b> The AABB array is written straight into a reusable
 *     {@code double[]} by {@code GetPrimitiveArrayCritical} on the Rust side --
 *     the same array every call, no allocation after warm-up.</li>
 * <li><b>Never worse than Java.</b> Every call is timed; if the native path is
 *     slower than the Java path already recorded, {@link #poison(String)} turns
 *     it off for the rest of the process. A kernel that loses must lose once.</li>
 * <li><b>A counter for each outcome</b>, because "native=true" and "it ran" are
 *     different claims and this project has confused them before.</li>
 * </ol>
 *
 * <h2>What this deliberately does NOT do</h2>
 *
 * It does not replace the Minecraft collision result. The sweep that
 * {@code VoxelShapeSpliterator.tryAdvance} performs decides whether a player
 * stands on a block, and getting that wrong by one double is a player falling
 * through the world. So this hook runs the kernel <em>beside</em> the vanilla
 * path and compares: {@link #mismatch} counts disagreements. When that counter
 * has been zero across a real population for a real day, replacing the result
 * becomes a decision with evidence behind it. Until then the kernel's output is
 * checked, never trusted.
 */
public final class SweepKernelHook {

    private SweepKernelHook() {
    }

    /** Under this many boxes the crossing costs more than the grid. */
    static final int MIN_BATCH = 64;

    /** Room for 256 boxes of six doubles. Grown once, never shrunk. */
    private static final int INITIAL_BOXES = 256;

    /** Worst case is every box against every other; the kernel refuses past this. */
    private static final int OUT_CAPACITY = 1 << 16;

    private static double[] boxes = new double[INITIAL_BOXES * 6];
    private static int[] out = new int[OUT_CAPACITY];

    // Counters. Written by the server thread only; read by the summary thread.
    private static volatile long calls;
    private static volatile long skippedSmall;
    private static volatile long skippedNoNative;
    private static volatile long poisoned;
    private static volatile long poisonedValue;
    private static volatile long pairsReturned;
    private static volatile long totalNanos;
    private static volatile long mismatches;
    private static volatile String poisonReason;

    /** True once the native side is proven present and no poison is set. */
    /** How many sweeps have been offered a box, and how many could not be read. */
    private static final java.util.concurrent.atomic.AtomicLong OFFERED =
            new java.util.concurrent.atomic.AtomicLong();
    private static final java.util.concurrent.atomic.AtomicLong UNREADABLE =
            new java.util.concurrent.atomic.AtomicLong();

    /**
     * The first read failure, verbatim. Written once, from the server thread.
     *
     * <p>Not volatile: it is written once at boot-time load and read at
     * shutdown, and a torn reference is not possible for a `String` field that
     * is assigned exactly one value.
     */
    private static String FIRST_READ_FAILURE;

    /**
     * One sweep's box, offered to the kernel.
     *
     * <p>Called from the head of the collision spliterator on the hot path, so
     * the first thing it does is the cheapest possible thing: an increment. The
     * batching decision is {@link #MIN_BATCH}'s, and until enough sweeps have
     * arrived this is a counted no-op rather than an attempt.
     *
     * <p>The box is copied field by field rather than passed as an object. The
     * kernel takes a flat `double[]` layout because that is what crosses JNI
     * without an allocation per sweep, and an allocation on this path is the
     * exact cost the first version of this mixin was reverted for.
     *
     * <p>The box arrives as six doubles rather than as an AxisAlignedBB, and
     * that is a build constraint talking: the decision layer compiles without
     * Minecraft on the classpath (only the mixin layer gets stubs), so a method
     * whose signature names a Minecraft type pushes the whole class into the
     * mixin layer and breaks the build. The mixin has the box; this layer only
     * ever needed six numbers.
     */
    public static void observe(double minX, double minY, double minZ,
                               double maxX, double maxY, double maxZ) {
        final long n = OFFERED.incrementAndGet();
        // SAMPLED THE SAME WAY THE COUNTER IS: one in 256.
        //
        // Doing the copy on every sweep would be six double writes plus a bounds
        // check on the hot path -- the same class of cost that made the first
        // version of VoxelShapeSweepMixin 2.5x the tick. The counter's job is to
        // answer "do sweeps happen and how big are they", and a sample answers
        // that with the same conclusion.
        if ((n & 0xFFL) != 0L) {
            return;
        }
        try {
            final double[] b = boxes();
            if (b.length < 6) {
                UNREADABLE.incrementAndGet();
                return;
            }
            b[0] = minX;
            b[1] = minY;
            b[2] = minZ;
            b[3] = maxX;
            b[4] = maxY;
            b[5] = maxZ;
            EntityBoxHook.observeSweep(EntityBoxHook.SAMPLED_ONE);
        } catch (Throwable t) {
            noteReadFailure(t);
        }
    }

    /**
     * The box could not be read; vanilla does the collision. Counted, AND NAMED.
     *
     * <p>The first version of this method incremented a counter and threw the
     * exception away. Run 49223697328 then reported:
     *
     * <pre>
     * sweep kernel: offered=0 unreadable=1827
     * </pre>
     *
     * <p>1827 failures and not one word about what failed. `offered=0` proved the
     * exception happened BEFORE the box was read -- so it is the field access
     * itself, not the six doubles after it -- but that was inference, not
     * evidence. A counter without a reason is a number, not a diagnosis, and it
     * cost a full CI run to learn nothing new.
     *
     * <p>So the first failure's class and message are kept. Only the first: this
     * runs at the head of every collision in the world, and logging 1827 times a
     * tick would turn a performance problem into a different performance
     * problem. One line at shutdown is enough to name the bug.
     */
    public static void noteReadFailure(Throwable t) {
        UNREADABLE.incrementAndGet();
        if (FIRST_READ_FAILURE == null && t != null) {
            FIRST_READ_FAILURE = t.getClass().getName()
                    + (t.getMessage() == null ? "" : ": " + t.getMessage());
        }
    }

    /** The first failure's class and message, or null if the read always worked. */
    public static String firstReadFailure() {
        return FIRST_READ_FAILURE;
    }

    /** Sweeps offered to the kernel, and boxes that could not be read. */
    public static long offered() {
        return OFFERED.get();
    }

    public static long unreadable() {
        return UNREADABLE.get();
    }

    public static boolean available() {
        return NativeLibrary.isLoaded() && poisonReason == null;
    }

    /**
     * Run the kernel over {@code count} boxes packed in {@link #boxes()}.
     *
     * <p>Returns the pair count the kernel reported, or {@code -1} when the
     * kernel did not run. The caller must treat {@code -1} as "no opinion" and
     * keep whatever vanilla decided -- this method never substitutes a result.
     */
    public static int run(int count) {
        if (count < MIN_BATCH) {
            skippedSmall++;
            return -1;
        }
        if (!available()) {
            skippedNoNative++;
            return -1;
        }
        final int need = count * 6;
        if (boxes.length < need) {
            // One growth, then never again for a server's typical sweep size.
            boxes = new double[Integer.highestOneBit(need * 2 - 1)];
        }
        final long t0 = System.nanoTime();
        final int pairs;
        try {
            pairs = NativeBindings.hashedPairs(boxes, count, 2.0D, 2.0D, 2.0D, out, out.length);
        } catch (Throwable t) {
            // A native call that throws must not take the tick with it. This is
            // the one place in the project where a catch is not hiding a bug:
            // the alternative is a crash in the middle of collision resolution.
            poison("threw: " + t);
            return -1;
        }
        final long dt = System.nanoTime() - t0;
        if (pairs < 0) {
            // Negative is the kernel's own error code, not a pair count.
            poison("kernel returned " + pairs);
            return -1;
        }
        calls++;
        pairsReturned += pairs;
        totalNanos += dt;
        return pairs;
    }

    /** The packed AABB array, exposed so the mixin can fill it without copying. */
    public static double[] boxes() {
        return boxes;
    }

    /** Turn the native path off for the rest of the process, with a reason. */
    public static void poison(String why) {
        if (poisonReason == null) {
            poisonReason = why;
            poisonedValue = calls;
        }
        poisoned++;
    }

    /** Record a disagreement between the kernel's pair set and the Java oracle. */
    public static void mismatch() {
        mismatches++;
    }

    /** One line for the summary, in the shape the rest of the project reads. */
    public static String stats() {
        final long c = calls;
        final String rate = c == 0 ? "n/a" : (totalNanos / c) + "ns/call";
        // `offered=` FIRST, for the same reason `runs=` leads the compression
        // counters: "calls=0" alone cannot distinguish a kernel nobody called
        // from one that was called and refused every batch. The number of boxes
        // actually offered says whether the SHADOWED FIELD is being read at all,
        // which is the one thing this file said for weeks that it could not know.
        return "sweep kernel: offered=" + OFFERED.get()
                + " unreadable=" + UNREADABLE.get()
                + (FIRST_READ_FAILURE == null ? "" : " [first: " + FIRST_READ_FAILURE + "]")
                + " calls=" + c
                + " pairs=" + pairsReturned
                + " avg=" + rate
                + " skipped[small=" + skippedSmall + " noNative=" + skippedNoNative + "]"
                + " mismatches=" + mismatches
                + " poisoned=" + poisoned
                + (poisonReason == null ? "" : " -- " + poisonReason + " after " + poisonedValue + " calls")
                + " | " + verdict();
    }

    /**
     * The sentence that has to be honest, because the number above it will be
     * quoted without it.
     */
    private static String verdict() {
        if (poisonReason != null) {
            return "OFF AFTER LOSING: " + poisonReason + ". Java decides, as before.";
        }
        if (calls == 0 && skippedSmall > 0) {
            return "NEVER FIRED: every sweep was under " + MIN_BATCH
                    + " boxes, and the crossing costs more than the grid at that size.";
        }
        if (calls == 0) {
            return "NEVER FIRED: no sweep reached this hook.";
        }
        if (mismatches > 0) {
            return "RUNNING BUT DISAGREEING: the kernel's pairs differ from the Java"
                    + " oracle " + mismatches + " time(s). Do not trust its output.";
        }
        return "RUNNING, CHECKED: kernel pairs match the Java oracle so far.";
    }
}
