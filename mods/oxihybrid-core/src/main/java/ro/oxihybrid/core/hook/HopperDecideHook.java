package ro.oxihybrid.core.hook;

/**
 * Hopper call-site (kernel #27): the batch decision for hopper lots.
 *
 * FAZA 1 (rs-167): one JNI crossing per hopper update, with synthetic
 * one-element buffers and a zero `can` flag — receipts only.
 *
 * FAZA 2 (rs-213): the REAL lot. Every hopper that reaches updateHopper
 * joins the tick's batch with its real cooldown; the batch crosses to
 * hoppersDecideAll in ONE call at the first hopper of the next tick, into
 * buffers reused across ticks (zero allocation in steady state, one
 * crossing per tick instead of one per hopper). Still pass-through: the
 * verdicts are counted, never applied; vanilla does the transfer.
 *
 * The can-pull / can-push probes (the FAZA 3 policy input) need SRG names
 * that are not confirmed yet (hopper inventory field, blocked flag,
 * neighbour inventory lookup). Until then `can` stays 0 and the only real
 * input is the cooldown.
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

    /** FAZA policy: 2 = real lot per tick, pass-through (vanilla transfers). */
    public static final int POLICY = 2;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    /** Receipts: how many hopper updates reached the hook. */
    public static volatile long hookCalls;
    /** Receipts: how many batches crossed to the kernel (about one per tick). */
    public static volatile long batchCalls;
    /** Receipts: how many hopper slots crossed to the kernel. */
    public static volatile long kernelCalls;
    /** Kernel verdicts counted from `out` (FAZA 2 never applies them). */
    public static volatile long pullAnswers;
    public static volatile long pushAnswers;
    public static volatile long idleAnswers;
    /** Last kernel return code (negative = refusal), for the boot report. */
    public static volatile int lastRc;

    /** Upper bound per batch; a bigger lot flushes early instead of growing. */
    private static final int MAX_BATCH = 1 << 16;
    /** Batch scratch: allocated once, reused across ticks, never per hopper. */
    private static int[] cd = new int[256];
    private static byte[] can = new byte[256];
    private static byte[] out = new byte[256];
    private static int n;
    private static long batchTick = Long.MIN_VALUE;

    private HopperDecideHook() {
    }

    /**
     * One hopper update. The hopper joins this tick's batch and the method
     * returns false: FAZA 2 never skips, vanilla does the transfer.
     */
    public static boolean updateSkip(final Object hopper, final int cooldown,
                                     final long tick) {
        if (disabled || hopper == null) {
            return false;
        }
        try {
            hookCalls++;
            if (tick != batchTick) {
                flush();
                batchTick = tick;
            }
            if (n == MAX_BATCH) {
                flush();
            }
            if (n == cd.length) {
                grow();
            }
            cd[n] = cooldown;
            can[n] = 0;
            n++;
            // FAZA 3 reads `out` (PULL/PUSH/IDLE) and may return true here.
            return false;
        } catch (final Throwable t) {
            disabled = true;
            n = 0;
            return false;
        }
    }

    /** Sends the collected lot across in one call; never throws. */
    private static void flush() {
        final int count = n;
        n = 0;
        if (count == 0 || disabled) {
            return;
        }
        try {
            final int rc = ro.oxihybrid.core.NativeLibrary.hoppersDecideAll(
                    cd, can, out, count);
            lastRc = rc;
            if (rc < 0) {
                disabled = true;
                return;
            }
            batchCalls++;
            kernelCalls += count;
            for (int i = 0; i < count; i++) {
                final int v = out[i];
                if ((v & HO_O_PULL) != 0) {
                    pullAnswers++;
                } else if ((v & HO_O_PUSH) != 0) {
                    pushAnswers++;
                } else if ((v & HO_O_IDLE) != 0) {
                    idleAnswers++;
                }
            }
        } catch (final Throwable t) {
            disabled = true;
        }
    }

    /** Doubles all three scratch buffers together (power of two, capped). */
    private static void grow() {
        if (cd.length >= MAX_BATCH) {
            return;
        }
        final int len = Math.min(cd.length * 2, MAX_BATCH);
        final int[] nextCd = new int[len];
        final byte[] nextCan = new byte[len];
        final byte[] nextOut = new byte[len];
        System.arraycopy(cd, 0, nextCd, 0, n);
        System.arraycopy(can, 0, nextCan, 0, n);
        cd = nextCd;
        can = nextCan;
        out = nextOut;
    }

}
