package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Multiversion handshake router call-site (kernel {@code multiversion}).
 *
 * <p>FAZA 1 = receipts-only. Fail-open. Kill switch: {@code OXIHYBRID_DECIDE=0}.
 */
public final class MultiversionHook {

    public static final int POLICY = 1;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    public static volatile long hookCalls;
    public static volatile long kernelCalls;
    public static volatile long refused;
    public static volatile int lastRc;

    private MultiversionHook() {
    }

    public static void atTick() {
        if (disabled || !NativeLibrary.isLoaded()) {
            return;
        }
        try {
            hookCalls++;
            int a = NativeLibrary.mvMapProtocol(754);
            int b = NativeLibrary.mvMapProtocol(578);
            byte[] body = {(byte) 0xF2, 0x05};
            int c = NativeLibrary.mvReadProtocol(body);
            lastRc = c;
            if (a < 0 || b < 0 || c < 0) {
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
        return "multiversion: hook=" + hookCalls + " kernel=" + kernelCalls
                + " refused=" + refused + " rc=" + lastRc + " disabled=" + disabled;
    }
}
