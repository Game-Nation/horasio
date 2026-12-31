package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

/**
 * NBT tape validator call-site (kernel {@code nbt_tape}).
 *
 * <p>FAZA 1 = receipts-only. Fail-open. Kill switch: {@code OXIHYBRID_DECIDE=0}.
 */
public final class NbtTapeHook {

    public static final int POLICY = 1;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    public static volatile long hookCalls;
    public static volatile long kernelCalls;
    public static volatile long refused;
    public static volatile int lastRc;

    private NbtTapeHook() {
    }

    public static void atTick() {
        if (disabled || !NativeLibrary.isLoaded()) {
            return;
        }
        try {
            hookCalls++;
            byte[] valid = new byte[]{(byte) 0x05, (byte) 0x0A, (byte) 0x0D, (byte) 0xFF};
            byte[] invalid = new byte[]{(byte) 0x00, (byte) 0x00, (byte) 0x00, (byte) 0x00};
            byte[] out = new byte[1];

            int rcValid = NativeLibrary.nbtVerify(valid, out);
            int vValid = out[0];

            int rcInvalid = NativeLibrary.nbtVerify(invalid, out);
            int vInvalid = out[0];

            lastRc = rcValid;
            if (rcValid != 0 || vValid != 1 || rcInvalid != 0 || vInvalid != 0) {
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
        return "nbt_tape: hook=" + hookCalls + " kernel=" + kernelCalls
                + " refused=" + refused + " rc=" + lastRc + " disabled=" + disabled;
    }
}
