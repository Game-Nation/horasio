package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Redstone call-site (kernel {@code redstone}): a single synthetic plot per tick.
 *
 * <p>FAZA 1 = receipts-only: the kernel runs on a throwaway plot, answers are
 * counted, vanilla redstone is untouched. Fail-open: any Throwable or negative
 * return disables the call-site for the rest of the session.
 * Kill switch: {@code OXIHYBRID_DECIDE=0}.
 */
public final class RedstoneHook {

    public static final int POLICY = 1;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    public static volatile long hookCalls;
    public static volatile long kernelCalls;
    public static volatile long refused;
    public static volatile int lastRc;

    private RedstoneHook() {
    }

    public static void atTick() {
        if (disabled || !NativeLibrary.isLoaded()) {
            return;
        }
        try {
            hookCalls++;
            long id = NativeLibrary.redstoneNew();
            if (id <= 0) {
                refused++;
                return;
            }
            int rc = 0;
            rc |= NativeLibrary.redstonePlace(id, 0, 0, 0, NativeLibrary.RS_KIND_TORCH, 0, 0);
            rc |= NativeLibrary.redstonePlace(id, 1, 0, 0, NativeLibrary.RS_KIND_WIRE, 0, 0);
            rc |= NativeLibrary.redstonePlace(id, 2, 0, 0, NativeLibrary.RS_KIND_LAMP, 0, 0);
            int tickRc = NativeLibrary.redstoneTick(id);
            int power = NativeLibrary.redstonePowerAt(id, 1, 0, 0);
            int lit = NativeLibrary.redstoneIsLit(id, 2, 0, 0);
            NativeLibrary.redstoneRemove(id, 1, 0, 0);
            NativeLibrary.redstoneFree(id);
            lastRc = tickRc;
            if (rc != 0 || tickRc < 0 || power < 0 || lit < 0) {
                refused++;
                return;
            }
            kernelCalls++;
        } catch (Throwable t) {
            disabled = true;
            refused++;
        }
    }

    public static String receipt() {
        return "redstone: hook=" + hookCalls + " kernel=" + kernelCalls
                + " refused=" + refused + " rc=" + lastRc + " disabled=" + disabled;
    }
}
