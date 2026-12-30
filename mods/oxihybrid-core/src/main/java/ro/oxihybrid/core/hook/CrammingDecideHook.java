package ro.oxihybrid.core.hook;

/**
 * Cramming call-site (kernel #31): the batch decision for mob pushes.
 *
 * FAZA 1 = plumbing: the hook calls the kernel with a synthetic one-entity
 * batch and counts receipts — zero gameplay change by construction (the
 * answer is discarded and vanilla pushes). The SRG call-site
 * {@code func_85033_bc} (LivingEntity.pushEntities) was confirmed by the
 * official join in srg-research (server.txt 41285beda x joined.tsrg,
 * descriptor-matched). FAZA 2 (after receipts) fills the boxes/positions
 * from the real pushable set, one batched call per tick, and applies the
 * deltas on top of {@code out}.
 *
 * The kernel consult is throttled to every 64th call: pushEntities runs once
 * per living entity per tick, and a JNI crossing per entity would tax the
 * 2-core box for a receipt that a sampled consult proves just as well.
 *
 * Pure: no net.minecraft imports. Fail-open: the first Throwable disables
 * the call-site for the rest of the session, vanilla continues untouched.
 * Kill switch: OXIHYBRID_DECIDE=0 (same switch as physics/AI/hopper).
 */
public final class CrammingDecideHook {

    /** FAZA policy: 1 = pass-through (vanilla every tick, kernel consulted). */
    public static final int POLICY = 1;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    /** Receipts: how many push ticks reached the hook. */
    public static volatile long hookCalls;
    /** Receipts: how many of those got a kernel answer (throttled 1/64). */
    public static volatile long kernelCalls;
    /** Last kernel return (negative = refusal), for the boot report. */
    public static volatile int lastRc;

    private CrammingDecideHook() {
    }

    /**
     * One push tick. FAZA 1 always returns false after the kernel consult:
     * vanilla pushes, the kernel only answers into a scratch buffer.
     */
    public static boolean pushSkip(final Object self, final long tick) {
        if (disabled || self == null) {
            return false;
        }
        try {
            hookCalls++;
            if ((hookCalls & 63) != 1) {
                return false;
            }
            final double[] oneBox = new double[6];
            final double[] zero = new double[1];
            final double[] out = new double[3];
            final int rc = ro.oxihybrid.core.NativeLibrary.crammingTick(
                    oneBox, zero, zero, out, 1);
            lastRc = rc;
            if (rc < 0) {
                disabled = true;
                return false;
            }
            kernelCalls++;
            // FAZA 2 fills the real batch and may return true here.
            return false;
        } catch (final Throwable t) {
            disabled = true;
            return false;
        }
    }
}
