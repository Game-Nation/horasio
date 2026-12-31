package ro.oxihybrid.core.hook;

import java.lang.reflect.Method;

/**
 * Hopper call-site (kernel #27): the batch decision for hopper lots.
 *
 * <p>FAZA 1 (rs-167): one JNI crossing per hopper update, synthetic 1-element buffers.
 *
 * <p>FAZA 2 (rs-213): the real lot per tick into reused buffers (zero allocation
 * in steady state, one crossing per tick), still with {@code can = 0}.
 *
 * <p>FAZA 3a (rs-217): feeds real, zero-world-lookup inventory probes using
 * 1.16.5 SRG names confirmed from Mojang {@code server.txt} + Forge {@code joined.tsrg}:
 * <ul>
 *   <li>{@code HopperTileEntity.inventoryFull()} -&gt; {@code func_152105_l()}</li>
 *   <li>{@code IInventory.isEmpty()} -&gt; {@code func_191420_l()}</li>
 * </ul>
 * Still pass-through (never skips, vanilla executes the transfer) until
 * real-server receipts confirm pull/push counts.
 *
 * <p>Pure: no net.minecraft imports. Fail-open: the first Throwable disables
 * the call-site for the rest of the session, vanilla continues untouched.
 * Kill switch: {@code OXIHYBRID_DECIDE=0}.
 */
public final class HopperDecideHook {

    /** Input flag: the hopper can pull (not full). */
    public static final int H_CAN_PULL = 1;
    /** Input flag: the hopper can push (not empty). */
    public static final int H_CAN_PUSH = 2;
    /** Kernel answer: perform the pull this tick (Java then sets cooldown 8). */
    public static final int HO_O_PULL = 1;
    /** Kernel answer: perform the push this tick. */
    public static final int HO_O_PUSH = 2;
    /** Kernel answer: idle (cooldown running or nothing to do). */
    public static final int HO_O_IDLE = 4;

    /** FAZA policy: 3 = real lot + inventory probes, pass-through (vanilla transfers). */
    public static final int POLICY = 3;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    /** Receipts: how many hopper updates reached the hook. */
    public static volatile long hookCalls;
    /** Receipts: how many batches crossed to the kernel (about one per tick). */
    public static volatile long batchCalls;
    /** Receipts: how many hopper slots crossed to the kernel. */
    public static volatile long kernelCalls;
    /** Kernel verdicts counted from `out` (FAZA 3a never applies them). */
    public static volatile long pullAnswers;
    public static volatile long pushAnswers;
    public static volatile long idleAnswers;
    /** Last kernel return code (negative = refusal), for the boot report. */
    public static volatile int lastRc;

    /** 0 = unresolved, 1 = SRG probes ready, -1 = fallback to can=0. */
    private static volatile int probeState;
    private static Method invFullMethod;
    private static Method isEmptyMethod;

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
     * returns false: FAZA 3a never skips, vanilla does the transfer.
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
            can[n] = probeFlags(hopper);
            n++;
            return false;
        } catch (final Throwable t) {
            disabled = true;
            n = 0;
            return false;
        }
    }

    private static byte probeFlags(final Object hopper) {
        if (probeState == 0) {
            resolveProbes(hopper.getClass());
        }
        if (probeState != 1) {
            return 0;
        }
        try {
            byte flags = 0;
            if (!Boolean.TRUE.equals(invFullMethod.invoke(hopper))) {
                flags |= H_CAN_PULL;
            }
            if (!Boolean.TRUE.equals(isEmptyMethod.invoke(hopper))) {
                flags |= H_CAN_PUSH;
            }
            return flags;
        } catch (final Throwable t) {
            probeState = -1;
            return 0;
        }
    }

    private static synchronized void resolveProbes(final Class<?> c) {
        if (probeState != 0) {
            return;
        }
        try {
            Method full = findMethod(c, "func_152105_l");
            Method empty = findMethod(c, "func_191420_l");
            invFullMethod = full;
            isEmptyMethod = empty;
            probeState = 1;
        } catch (final Throwable t) {
            probeState = -1;
        }
    }

    private static Method findMethod(final Class<?> start, final String name)
            throws NoSuchMethodException {
        for (Class<?> cur = start; cur != null; cur = cur.getSuperclass()) {
            try {
                Method m = cur.getDeclaredMethod(name);
                m.setAccessible(true);
                return m;
            } catch (NoSuchMethodException ignored) {
            }
        }
        throw new NoSuchMethodException(start.getName() + "." + name + "()");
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
