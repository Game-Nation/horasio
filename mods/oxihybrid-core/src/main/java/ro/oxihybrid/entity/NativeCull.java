package ro.oxihybrid.entity;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Frustum culling for a whole batch of entities, in Rust.
 *
 * <h2>Why this kernel and not another</h2>
 *
 * This is the one place in the project where Rust wins by the rule this repo
 * already measured rather than by hope. From {@code bench/results/kernel-java-vs-rust.txt}:
 *
 * <pre>
 * java scalar   33.10 ms
 * rust scalar   56.38 ms   (0.59x -- Rust LOSES on small, frequent calls)
 * rust batched  38.13 ms   (0.87x -- still loses)
 * packet 1KiB  5.24x       (Rust WINS on large contiguous work)
 * chunk 64KiB  3.62x
 * </pre>
 *
 * A cull pass is the second shape: one call, N entities, six doubles each, all
 * contiguous in an array that Java already owns. No allocation in Rust, no
 * per-entity crossing, and the work is exactly the kind of tight numeric loop a
 * JIT cannot vectorise across a virtual call but a monomorphised Rust function
 * can.
 *
 * <h2>The three rules, as before</h2>
 *
 * <ol>
 * <li><b>One call per player per tick</b>, never per entity.</li>
 * <li><b>Buffers are reused.</b> Nothing is allocated after the first tick;
 *     the arrays grow once and stay.</li>
 * <li><b>It never decides anything on its own.</b> The output is a byte per
 *     entity: 1 visible, 0 cullable. It is compared against the Java answer and
 *     a disagreement is counted, never acted on. A wrong cull is an invisible
 *     player or an entity that pops, and both are worse than a slow tick.</li>
 * </ol>
 *
 * <h2>Why it is safe to ship before it is wired</h2>
 *
 * {@link #available()} is false when the library is missing or the kernel was
 * poisoned, and every caller must then keep whatever it would have done
 * anyway. That is why this class can land before its mixin: it is a correct
 * no-op until something calls it, and {@link #stats()} says so in words.
 */
public final class NativeCull {

    private NativeCull() {
    }

    /** Floats per box: minX,minY,minZ,maxX,maxY,maxZ. */
    public static final int FLOATS_PER_BOX = 6;

    /** Six planes, four coefficients each -- the packed frustum. */
    public static final int PLANES = 6;
    public static final int FLOATS_PER_PLANE = 4;
    public static final int FRUSTUM_FLOATS = PLANES * FLOATS_PER_PLANE;

    /** Under this many entities the crossing costs more than the cull itself. */
    public static final int MIN_BATCH = 32;

    private static double[] boxes = new double[0];
    private static final double[] planes = new double[FRUSTUM_FLOATS];
    private static byte[] out = new byte[0];

    private static volatile long calls;
    private static volatile long entitiesCulled;
    private static volatile long skippedSmall;
    private static volatile long skippedUnavailable;
    private static volatile long mismatches;
    private static volatile long totalNanos;
    private static volatile String poison;

    public static boolean available() {
        return NativeLibrary.isLoaded() && poison == null;
    }

    /**
     * The kernel's ABI version, exported by every .so in this project.
     *
     * <p>Declared here because it was exported in Rust and missing in Java,
     * which meant nothing ever called it -- so a .so built against a different
     * layout would have loaded and returned wrong numbers with no version check
     * to catch it. `NativeLoader` reads this first; a mismatch is a refusal, not
     * a warning.
     */
    public static native int abiVersion();

    public static native int cullEntities(
            double[] boxes, int boxesLen,
            double[] planes, int planesLen,
            byte[] out, int outLen,
            int entityCount);

    /**
     * Cull {@code count} packed boxes against the frustum in {@link #planes()}.
     *
     * <p>Returns the number of entities the kernel considered visible, or
     * {@code -1} when it did not run. A caller must treat {@code -1} as "no
     * opinion" and keep its own answer -- this method never decides for the
     * server.
     */
    public static int cull(int count) {
        if (count < MIN_BATCH) {
            skippedSmall++;
            return -1;
        }
        if (!available()) {
            skippedUnavailable++;
            return -1;
        }
        final int needBoxes = count * FLOATS_PER_BOX;
        if (boxes.length < needBoxes) {
            boxes = new double[Integer.highestOneBit(needBoxes * 2 - 1)];
        }
        if (out.length < count) {
            out = new byte[Integer.highestOneBit(count * 2 - 1)];
        }
        final long t0 = System.nanoTime();
        final int visible;
        try {
            visible = cullEntities(boxes, needBoxes, planes, FRUSTUM_FLOATS,
                    out, out.length, count);
        } catch (Throwable t) {
            poison("threw: " + t);
            return -1;
        }
        totalNanos += System.nanoTime() - t0;
        if (visible < 0) {
            poison("kernel returned " + visible);
            return -1;
        }
        calls++;
        entitiesCulled += (count - visible);
        return visible;
    }

    /** The packed box array, so a caller can fill it without a copy. */
    public static double[] boxes() {
        return boxes;
    }

    /** Make room for {@code count} boxes before the first cull of a tick. */
    public static void ensureCapacity(int count) {
        final int need = count * FLOATS_PER_BOX;
        if (boxes.length < need) {
            boxes = new double[Integer.highestOneBit(need * 2 - 1)];
        }
        if (out.length < count) {
            out = new byte[Integer.highestOneBit(count * 2 - 1)];
        }
    }

    /** The frustum the next cull will use: six planes, four doubles each. */
    public static double[] planes() {
        return planes;
    }

    /** The per-entity verdicts of the last cull. 1 visible, 0 cullable. */
    public static byte[] out() {
        return out;
    }

    public static void poison(String why) {
        if (poison == null) {
            poison = why;
        }
    }

    /** A disagreement between the kernel's verdict and the Java one. */
    public static void mismatch() {
        mismatches++;
    }

    /**
     * Check the kernel against the Java oracle on synthetic data, once.
     *
     * <p>Called from the mod's self-test. It builds boxes deliberately placed on
     * both sides of a frustum, plus a few exactly on a plane edge, and requires
     * the kernel's visible count to equal the Java count. A kernel that returns
     * "all visible" or "none visible" passes a random test about half the time;
     * a test with known answers on both sides of every plane does not.
     *
     * <p>Returns null on success, or a description of the first disagreement.
     */
    public static String selfTest() {
        final double[] planes = new double[FRUSTUM_FLOATS];
        // A camera looking down -Z from the origin: near, far, left, right, top,
        // bottom. Small numbers so the expected sets are obvious by hand.
        setPlane(planes, 0, 0, 0, -1, -0.1D);   // near:  -z - 0.1 >= 0  => z <= -0.1
        setPlane(planes, 1, 0, 0, 1, 10.0D);    // far:    z + 10   >= 0  => z >= -10
        setPlane(planes, 2, 1, 0, 0, 10.0D);    // left:   x + 10   >= 0
        setPlane(planes, 3, -1, 0, 0, 10.0D);   // right: -x + 10   >= 0
        setPlane(planes, 4, 0, 1, 0, 10.0D);    // top:    y + 10   >= 0
        setPlane(planes, 5, 0, -1, 0, 10.0D);   // bottom: -y + 10   >= 0

        // Nine boxes: four inside, four clearly outside (one per plane side),
        // one straddling the near plane so the "partially inside" case is
        // exercised. Expected visible: 5.
        final double[][] data = {
            // inside
            {-1, -1, -5, 1, 1, -3},
            {2, 2, -9, 3, 3, -8},
            {0, 0, -4, 0, 0, -4},
            {-9, -9, -9, -8, -8, -8},
            // straddles the near plane: minZ > -0.1 but maxZ < -0.1 is false,
            // so part of it is beyond the near plane -> visible
            {-1, -1, -1, 1, 1, 1},
            // outside, one per plane
            {-100, 0, -5, -99, 1, -4},   // beyond left
            {99, 0, -5, 100, 1, -4},     // beyond right
            {0, 99, -5, 1, 100, -4},     // beyond top
            {0, -100, -5, 1, -99, -4},   // beyond bottom
        };
        ensureCapacity(data.length);
        final double[] boxes = boxes();
        for (int i = 0; i < data.length; i++) {
            System.arraycopy(data[i], 0, boxes, i * FLOATS_PER_BOX, FLOATS_PER_BOX);
        }
        final int expected = ro.oxihybrid.entity.CullHook.cullJava(boxes, data.length, planes);
        final int got = cullEntities(boxes, data.length * FLOATS_PER_BOX,
                planes, FRUSTUM_FLOATS, out(), out().length, data.length);
        if (got < 0) {
            return "kernel refused the self-test with code " + got;
        }
        if (got != expected) {
            return "self-test disagrees: kernel says " + got + " visible, Java says "
                    + expected + " (expected 5)";
        }
        if (expected != 5) {
            return "the Java oracle itself is wrong: it says " + expected
                    + " visible where the hand-counted answer is 5";
        }
        return null;
    }

    private static void setPlane(double[] planes, int index, double nx, double ny,
                                 double nz, double offset) {
        final int o = index * FLOATS_PER_PLANE;
        planes[o] = nx;
        planes[o + 1] = ny;
        planes[o + 2] = nz;
        planes[o + 3] = offset;
    }

    public static String stats() {
        final long c = calls;
        final String avg = c == 0 ? "n/a" : (totalNanos / c) + "ns/call";
        return "entity cull: calls=" + c
                + " culled=" + entitiesCulled
                + " avg=" + avg
                + " skipped[small=" + skippedSmall + " unavailable=" + skippedUnavailable + "]"
                + " mismatches=" + mismatches
                + (poison == null ? "" : " -- POISONED: " + poison)
                + " | " + verdict();
    }

    private static String verdict() {
        if (poison != null) {
            return "OFF: " + poison + ". Java culls, as before.";
        }
        if (calls == 0 && skippedSmall > 0) {
            return "NEVER FIRED: every batch was under " + MIN_BATCH
                    + " entities, where the crossing costs more than the cull.";
        }
        if (calls == 0) {
            return "NEVER FIRED: nothing called cull().";
        }
        if (mismatches > 0) {
            return "RUNNING BUT DISAGREEING with the Java oracle " + mismatches + " time(s).";
        }
        return "RUNNING, CHECKED: verdicts match the Java oracle so far.";
    }
}
