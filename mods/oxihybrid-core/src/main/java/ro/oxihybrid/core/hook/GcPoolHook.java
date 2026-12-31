package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

/**
 * GC-free buffer pool call-site (kernel {@code gc_pool}): get/put one buffer per tick.
 *
 * <p>FAZA 1 = receipts-only. Fail-open. Kill switch: {@code OXIHYBRID_DECIDE=0}.
 */
public final class GcPoolHook {

    public static final int POLICY = 1;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    public static volatile long hookCalls;
    public static volatile long kernelCalls;
    public static volatile long refused;
    public static volatile int lastRc;

    private GcPoolHook() {
    }

    public static void atTick() {
        if (disabled || !NativeLibrary.isLoaded()) {
            return;
        }
        try {
            hookCalls++;
            long handle = NativeLibrary.gcPoolGet();
            if (handle <= 0) {
                refused++;
                return;
            }
            int rc = NativeLibrary.gcPoolPut(handle);
            lastRc = rc;
            if (rc != 0) {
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
        return "gc_pool: hook=" + hookCalls + " kernel=" + kernelCalls
                + " refused=" + refused + " rc=" + lastRc + " disabled=" + disabled;
    }
}
