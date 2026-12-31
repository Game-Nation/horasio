package ro.oxihybrid.core.hook;

/**
 * Furnace call-site (kernel {@code stove_cook}): the batch cook decision.
 *
 * FAZA 1 = plumbing: the hook calls the kernel with the furnace's real
 * counters and counts receipts, and NEVER writes the answer back — the
 * vanilla tick continues untouched, so zero gameplay change by construction.
 * The receipts prove the wiring compiles, loads and the kernel answers on
 * the owner's pack (Mohist profile: block-entity tick ~36% of the tick —
 * this is where the next real number comes from). FAZA 2 (after receipts)
 * writes cookTime/progress in place and cancels the per-furnace work.
 *
 * Pure: no net.minecraft imports. Fail-open: the first Throwable disables
 * the call-site for the rest of the session, vanilla continues untouched.
 * Kill switch: OXIHYBRID_DECIDE=0 (same switch as physics/AI/hoppers).
 */
public final class StoveCookHook {

    /** Input flag: the furnace is lit (kernel keeps the burn going). */
    public static final int S_OCCUPIED = 1;
    /** Kernel answer: the item is done this tick (vanilla pops the result). */
    public static final int S_READY = 2;

    /** FAZA policy: 1 = pass-through (vanilla every tick, kernel consulted). */
    public static final int POLICY = 1;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    /** Receipts: how many furnace ticks reached the hook. */
    public static volatile long hookCalls;
    /** Receipts: how many of those got a kernel answer. */
    public static volatile long kernelCalls;
    /** Receipts: how many answers said "ready now" (FAZA 2 will act on it). */
    public static volatile long readyAnswers;

    private StoveCookHook() {
    }

    /**
     * One furnace tick. FAZA 1 never changes anything: it books the receipt,
     * consults the kernel once and returns. The fields are the furnace's own
     * cook counters, read by the mixin before the call.
     */
    public static void atTick(final Object furnace, final int cookTime,
                              final int cookTotal, final boolean lit) {
        if (disabled || furnace == null) {
            return;
        }
        try {
            hookCalls++;
            final int[] times = new int[] { cookTime };
            final int[] totals = new int[] { Math.max(cookTotal, 1) };
            final byte[] occupied = new byte[] { (byte) (lit ? S_OCCUPIED : 0) };
            final byte[] ready = new byte[1];
            final int rc = ro.oxihybrid.core.NativeLibrary.stoveCookStep(
                    times, totals, occupied, ready, 1);
            if (rc < 0) {
                disabled = true;
                return;
            }
            kernelCalls++;
            if ((ready[0] & S_READY) != 0) {
                readyAnswers++;
            }
        } catch (final Throwable t) {
            disabled = true;
        }
    }

    /** One line for the boot receipt: the three counters together. */
    public static String receipt() {
        return "stove: hook=" + hookCalls + " kernel=" + kernelCalls
                + " ready=" + readyAnswers + " disabled=" + disabled;
    }
}
