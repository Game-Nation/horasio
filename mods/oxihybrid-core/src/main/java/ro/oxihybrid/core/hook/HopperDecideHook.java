package ro.oxihybrid.core.hook;

/**
 * Hopper call-site (kernel #27): the batch decision for hopper lots.
 *
 * FAZA 1 = plumbing: the hook calls the kernel and counts receipts, and
 * NEVER skips vanilla (the skip stays false) — zero gameplay change by
 * construction. The receipts prove the wiring compiles, loads and the
 * kernel answers on the owner's pack. FAZA 2 (after receipts) adds the
 * can-pull/can-push probes and the stagger policy on top of `out`.
 *
 * Pure: no net.minecraft imports. Fail-open: the first Throwable disables
 * the call-site for the rest of the session, vanilla continues untouched.
 * Kill switch: OXIHYBRID_DECIDE=0 (same switch as physics/AI).
 */
public final class HopperDecideHook {

    /** Input flag: the hopper can pull (item above / entity in range). */
    public static final int H_CAN_PULL = 1;
    /** Input flag: the hopper has somewhere to push. */
    public static final int H_CAN_PUSH = 2;
    /** Kernel answer: perform the pull this tick (Java then sets cooldown 8). */
    public static final int HO_O_PULL = 1;
    /** Kernel answer: perform the push this tick. */
    public static final int HO_O_PUSH = 2;
    /** Kernel answer: idle (cooldown running or nothing to do). */
    public static final int HO_O_IDLE = 4;

    /** FAZA policy: 1 = pass-through (vanilla every tick, kernel consulted). */
    public static final int POLICY = 1;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    /** Receipts: how many hopper updates reached the hook. */
    public static volatile long hookCalls;
    /** Receipts: how many of those got a kernel answer. */
    public static volatile long kernelCalls;

    private HopperDecideHook() {
    }

    /**
     * One hopper update. Returns true only when FAZA 2 policy says skip;
     * FAZA 1 always returns false after the kernel consult.
     */
    public static boolean updateSkip(final Object hopper, final int cooldown,
                                     final long tick) {
        if (disabled || hopper == null) {
            return false;
        }
        try {
            hookCalls++;
            final int[] cd = new int[] { cooldown };
            final byte[] can = new byte[] { 0 };
            final byte[] out = new byte[1];
            final int rc = ro.oxihybrid.core.NativeLibrary.hoppersDecideAll(cd, can, out, 1);
            if (rc < 0) {
                disabled = true;
                return false;
            }
            kernelCalls++;
            // FAZA 2 reads `out` (PULL/PUSH/IDLE) and may return true here.
            return false;
        } catch (final Throwable t) {
            disabled = true;
            return false;
        }
    }
}
