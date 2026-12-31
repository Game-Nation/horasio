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
            // rs-244: feed the kernel the protocol a REAL client announced
            // (captured by HandshakeHook on the handshake path). Until the
            // first handshake lands, the synthetic pair keeps the receipts
            // alive -- the same 754/578 this hook has always exercised.
            int real = ro.oxihybrid.core.hook.HandshakeHook.lastProtocol();
            int a = NativeLibrary.mvMapProtocol(real > 0 ? real : 754);
            int b = real > 0 ? NativeLibrary.mvMapProtocol(754) : NativeLibrary.mvMapProtocol(578);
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
