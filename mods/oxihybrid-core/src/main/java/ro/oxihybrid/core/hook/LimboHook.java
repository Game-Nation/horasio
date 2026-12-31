package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

/**
 * OxiLimbo packet encoder call-site (kernel {@code limbo}).
 *
 * <p>FAZA 1 = receipts-only. Fail-open. Kill switch: {@code OXIHYBRID_DECIDE=0}.
 */
public final class LimboHook {

    public static final int POLICY = 1;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    public static volatile long hookCalls;
    public static volatile long kernelCalls;
    public static volatile long refused;
    public static volatile int lastRc;

    private LimboHook() {
    }

    public static void atTick() {
        if (disabled || !NativeLibrary.isLoaded()) {
            return;
        }
        try {
            hookCalls++;
            byte[] out = new byte[512];
            int ka = NativeLibrary.limboKeepalive754(out, 42L);
            int jg = NativeLibrary.limboJoinGame754(out, 7);
            int pos = NativeLibrary.limboPosition754(out, 0.5, 64.0, 0.5, 0f, 0f, 1);
            int kick = NativeLibrary.limboKickReconnect754(out);
            lastRc = kick;
            if (ka <= 0 || jg <= 0 || pos <= 0 || kick <= 0) {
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
        return "limbo: hook=" + hookCalls + " kernel=" + kernelCalls
                + " refused=" + refused + " rc=" + lastRc + " disabled=" + disabled;
    }
}
