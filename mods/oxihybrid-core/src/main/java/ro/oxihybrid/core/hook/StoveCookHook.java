package ro.oxihybrid.core.hook;

/**
 * Furnace call-site (kernel {@code stove_cook}): the batch cook decision.
 *
 * <p>FAZA 1 allocated four arrays and crossed JNI once per furnace per tick.
 * FAZA 2 (rs-216) collects furnaces into reused flat buffers and crosses
 * {@code stoveCookStep} once per {@value #BATCH_SIZE} entries (or on explicit
 * {@link #flush()} / {@link #receipt()}), matching the rs-213 hopper pattern:
 * zero heap allocations in steady state, ~256x fewer JNI crossings.
 *
 * <p>Still pass-through: answers are counted in receipts and never written
 * back; vanilla continues untouched, so zero gameplay change by construction.
 *
 * <p>Pure: no net.minecraft imports. Fail-open: the first Throwable or
 * negative return code disables the call-site for the rest of the session.
 * Kill switch: {@code OXIHYBRID_DECIDE=0}.
 */
public final class StoveCookHook {

    /** Input flag: the furnace is lit (kernel keeps the burn going). */
    public static final int S_OCCUPIED = 1;
    /** Kernel answer: the item is done this tick (vanilla pops the result). */
    public static final int S_READY = 2;

    /** FAZA policy: 2 = batched pass-through (reused buffers, receipts only). */
    public static final int POLICY = 2;

    /** Number of furnace ticks batched into a single JNI crossing. */
    private static final int BATCH_SIZE = 256;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    /** Receipts: how many furnace ticks reached the hook. */
    public static volatile long hookCalls;
    /** Receipts: how many batches crossed to the kernel. */
    public static volatile long batchCalls;
    /** Receipts: how many furnace slots were evaluated by the kernel. */
    public static volatile long kernelCalls;
    /** Receipts: how many answers said "ready now" (FAZA 3 will act on it). */
    public static volatile long readyAnswers;
    /** Last kernel return code (negative = refusal), for the boot report. */
    public static volatile int lastRc;

    private static final int[] TIMES = new int[BATCH_SIZE];
    private static final int[] TOTALS = new int[BATCH_SIZE];
    private static final byte[] OCCUPIED = new byte[BATCH_SIZE];
    private static final byte[] READY = new byte[BATCH_SIZE];
    private static int pending;

    private StoveCookHook() {
    }

    /**
     * One furnace tick. Appends into the reused batch buffer and flushes to
     * Rust once {@value #BATCH_SIZE} entries accumulate. Signature unchanged
     * for {@code FurnaceTickMixin}.
     */
    public static void atTick(final Object furnace, final int cookTime,
                              final int cookTotal, final boolean lit) {
        if (disabled || furnace == null) {
            return;
        }
        try {
            hookCalls++;
            TIMES[pending] = cookTime;
            TOTALS[pending] = Math.max(cookTotal, 1);
            OCCUPIED[pending] = (byte) (lit ? S_OCCUPIED : 0);
            READY[pending] = 0;
            pending++;
            if (pending == BATCH_SIZE) {
                flush();
            }
        } catch (final Throwable t) {
            pending = 0;
            disabled = true;
        }
    }

    /** Sends any accumulated furnace ticks across in one JNI call; never throws. */
    public static void flush() {
        final int count = pending;
        pending = 0;
        if (count == 0 || disabled) {
            return;
        }
        try {
            final int rc = ro.oxihybrid.core.NativeLibrary.stoveCookStep(
                    TIMES, TOTALS, OCCUPIED, READY, count);
            lastRc = rc;
            if (rc < 0) {
                disabled = true;
                return;
            }
            batchCalls++;
            kernelCalls += count;
            for (int i = 0; i < count; i++) {
                if ((READY[i] & S_READY) != 0) {
                    readyAnswers++;
                }
            }
        } catch (final Throwable t) {
            disabled = true;
        }
    }

    /** One line for the boot receipt: flushes any trailing lot first. */
    public static String receipt() {
        flush();
        return "stove: hook=" + hookCalls + " batch=" + batchCalls
                + " kernel=" + kernelCalls + " ready=" + readyAnswers
                + " rc=" + lastRc + " disabled=" + disabled;
    }
}
