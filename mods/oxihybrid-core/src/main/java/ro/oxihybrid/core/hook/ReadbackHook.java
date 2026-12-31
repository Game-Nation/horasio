package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Java call-sites for the six kernels that came back in rs-211 and got their
 * JNI surface in rs-215 ({@code redstone}, {@code light_full}, {@code gc_free},
 * {@code nbt_tape}, {@code multiversion}, {@code limbo}).
 *
 * <p><b>What is a real call-site here, and what is a boot check.</b>
 * <ul>
 *   <li>{@link #lightFull(byte[], byte[], int, int, int)} is called on REAL
 *       chunk light data from {@code SectionShadow.shadowChunk} (save path):
 *       the 16x16x16 section nibble is copied into a thread-local scratch and
 *       the full light engine runs on the copy. Vanilla gets nothing back.</li>
 *   <li>{@link #nbtCheck(byte[])} is the NBT tape validator callable on any raw
 *       payload; no caller on the tick yet (no raw NBT byte boundary on the
 *       1.16.5 chunk save path we already hook).</li>
 *   <li>{@link #selfTest()} runs once at boot from {@code NativeSelfTest}: it
 *       calls every one of the six kernels with fixed synthetic inputs and
 *       checks the answer against the kernel's own contract. That is the proof
 *       that the symbols bind and answer, not a claim that they are on tick.</li>
 * </ul>
 *
 * <p><b>Fail-open, always.</b> Every method catches {@code Throwable} and
 * returns a negative code (or the error line in {@link #selfTest()}); the
 * server must boot even when the native half is missing. Kill switch:
 * {@code OXIHYBRID_READBACK=0}.
 */
public final class ReadbackHook {
    private ReadbackHook() {
    }

    private static final boolean DISABLED =
            "0".equals(System.getenv("OXIHYBRID_READBACK"));

    private static final int SECTION_CELLS = 16 * 16 * 16;

    private static final ThreadLocal<byte[]> FULL = ThreadLocal.withInitial(() -> new byte[SECTION_CELLS]);
    private static final ThreadLocal<byte[]> NBT_OUT = ThreadLocal.withInitial(() -> new byte[1]);

    private static volatile long lightFullCalls;
    private static volatile long lightFullRefused;
    private static volatile long nbtCalls;
    private static volatile long nbtRefused;

    /**
     * Runs {@code light_full} on a COPY of {@code light} (dx*dy*dz cells).
     * Returns the kernel code ({@code 0} = ok) or a negative refusal.
     */
    public static int lightFull(byte[] opaque, byte[] light, int dx, int dy, int dz) {
        if (DISABLED || !NativeLibrary.isLoaded() || opaque == null || light == null) {
            return -2;
        }
        if (dx <= 0 || dy <= 0 || dz <= 0) {
            return -2;
        }
        long n = (long) dx * dy * dz;
        if (n <= 0 || n > light.length || n > opaque.length || n > SECTION_CELLS) {
            return -6;
        }
        int cells = (int) n;
        byte[] copy = FULL.get();
        System.arraycopy(light, 0, copy, 0, cells);
        try {
            int rc = NativeLibrary.lightFullPropagate(opaque, copy, dx, dy, dz);
            if (rc == 0) {
                lightFullCalls++;
            } else {
                lightFullRefused++;
            }
            return rc;
        } catch (Throwable t) {
            lightFullRefused++;
            return -3;
        }
    }

    /**
     * Validates a raw NBT payload with {@code nbt_tape}.
     * Returns {@code 1} valid, {@code 0} invalid, or negative on refusal.
     */
    public static int nbtCheck(byte[] data) {
        if (DISABLED || !NativeLibrary.isLoaded() || data == null) {
            return -2;
        }
        try {
            byte[] out = NBT_OUT.get();
            out[0] = 0;
            int rc = NativeLibrary.nbtVerify(data, out);
            if (rc == 0) {
                nbtCalls++;
                return out[0];
            }
            nbtRefused++;
            return rc;
        } catch (Throwable t) {
            nbtRefused++;
            return -3;
        }
    }

    public static long lightFullCalls() {
        return lightFullCalls;
    }

    public static long lightFullRefused() {
        return lightFullRefused;
    }

    public static long nbtCalls() {
        return nbtCalls;
    }

    public static long nbtRefused() {
        return nbtRefused;
    }

    /** Compact receipts line for the boot log. */
    public static String summary() {
        return "light_full x" + lightFullCalls + " (refuzate " + lightFullRefused
                + "), nbt_tape x" + nbtCalls + " (refuzate " + nbtRefused + ")";
    }

    /**
     * Boot check for all six read-back kernels. Never throws; a wrong answer is
     * reported with the expected and received values. Runs on fixed synthetic
     * inputs only and touches no world state.
     */
    public static String selfTest() {
        if (DISABLED) {
            return " | readback: dezactivat (OXIHYBRID_READBACK=0)";
        }
        int ok = 0;
        int total = 6;
        StringBuilder bad = new StringBuilder();
        try {
            // 1. redstone: a plot, one torch + wire + lamp, one tick, free.
            try {
                long id = NativeLibrary.redstoneNew();
                boolean pass = id > 0
                        && NativeLibrary.redstonePlace(id, 0, 0, 0, NativeLibrary.RS_KIND_TORCH, 0, 0) == 0
                        && NativeLibrary.redstonePlace(id, 1, 0, 0, NativeLibrary.RS_KIND_WIRE, 0, 0) == 0
                        && NativeLibrary.redstonePlace(id, 2, 0, 0, NativeLibrary.RS_KIND_LAMP, 0, 0) == 0
                        && NativeLibrary.redstoneTick(id) >= 0
                        && NativeLibrary.redstonePowerAt(id, 1, 0, 0) >= 0
                        && NativeLibrary.redstoneIsLit(id, 2, 0, 0) >= 0
                        && NativeLibrary.redstoneFree(id) == 0;
                if (pass) {
                    ok++;
                } else {
                    bad.append(" redstone(id=").append(id).append(")");
                }
            } catch (Throwable t) {
                bad.append(" redstone(").append(t.getClass().getSimpleName()).append(")");
            }

            // 2. light_full: 3x5x3 open box -> every cell sky-direct = 15.
            try {
                int dx = 3, dy = 5, dz = 3;
                int n = dx * dy * dz;
                byte[] opaque = new byte[n];
                byte[] light = new byte[n];
                int rc = NativeLibrary.lightFullPropagate(opaque, light, dx, dy, dz);
                boolean all15 = rc == 0;
                if (all15) {
                    for (int i = 0; i < n; i++) {
                        if (light[i] != 15) {
                            all15 = false;
                            break;
                        }
                    }
                }
                if (all15) {
                    ok++;
                } else {
                    bad.append(" light_full(rc=").append(rc).append(", first=").append(n > 0 ? light[0] : -1).append(")");
                }
            } catch (Throwable t) {
                bad.append(" light_full(").append(t.getClass().getSimpleName()).append(")");
            }

            // 3. gc_free: init 4x64, take, return, shape and used count.
            try {
                int init = NativeLibrary.gcPoolInit(4, 64);
                long h = NativeLibrary.gcPoolGet();
                int put = h > 0 ? NativeLibrary.gcPoolPut(h) : -1;
                boolean pass = (init == 0 || init == 2)
                        && h > 0
                        && put == 0
                        && NativeLibrary.gcPoolBlocks() == 4
                        && NativeLibrary.gcPoolBlockBytes() == 64
                        && NativeLibrary.gcPoolUsed() == 0;
                if (pass) {
                    ok++;
                } else {
                    bad.append(" gc_free(init=").append(init).append(", h=").append(h)
                            .append(", put=").append(put).append(")");
                }
            } catch (Throwable t) {
                bad.append(" gc_free(").append(t.getClass().getSimpleName()).append(")");
            }

            // 4. nbt_tape: valid empty root compound = {10,0,0,0}; a bad tag = 0.
            try {
                byte[] out = new byte[1];
                byte[] valid = {0x0A, 0x00, 0x00, 0x00};
                int rcValid = NativeLibrary.nbtVerify(valid, out);
                int vValid = out[0];
                byte[] invalid = {0x00, 0x00, 0x00, 0x00};
                int rcInvalid = NativeLibrary.nbtVerify(invalid, out);
                int vInvalid = out[0];
                boolean pass = rcValid == 0 && vValid == NativeLibrary.NBT_VALID
                        && rcInvalid == 0 && vInvalid == NativeLibrary.NBT_INVALID;
                if (pass) {
                    ok++;
                } else {
                    bad.append(" nbt_tape(valid=").append(vValid).append(", invalid=").append(vInvalid).append(")");
                }
            } catch (Throwable t) {
                bad.append(" nbt_tape(").append(t.getClass().getSimpleName()).append(")");
            }

            // 5. multiversion: 754 forwards (0), 578 to limbo (1), 1 kicks (-1),
            //    and a 754 handshake VarInt body reads back 754.
            try {
                byte[] body = {(byte) 0xF2, 0x05};
                boolean pass = NativeLibrary.mvMapProtocol(754) == 0
                        && NativeLibrary.mvMapProtocol(578) == 1
                        && NativeLibrary.mvMapProtocol(1) == -1
                        && NativeLibrary.mvReadProtocol(body) == 754;
                if (pass) {
                    ok++;
                } else {
                    bad.append(" multiversion(754=").append(NativeLibrary.mvMapProtocol(754))
                            .append(", 578=").append(NativeLibrary.mvMapProtocol(578))
                            .append(", read=").append(NativeLibrary.mvReadProtocol(body)).append(")");
                }
            } catch (Throwable t) {
                bad.append(" multiversion(").append(t.getClass().getSimpleName()).append(")");
            }

            // 6. limbo: the four 754 packet writers produce bytes in 512-byte out.
            try {
                byte[] out = new byte[512];
                int ka = NativeLibrary.limboKeepalive754(out, 42L);
                int jg = NativeLibrary.limboJoinGame754(out, 7);
                int pos = NativeLibrary.limboPosition754(out, 0.5, 64.0, 0.5, 0f, 0f, 1);
                int kick = NativeLibrary.limboKickReconnect754(out);
                boolean pass = ka > 0 && jg > 0 && pos > 0 && kick > 0;
                if (pass) {
                    ok++;
                } else {
                    bad.append(" limbo(ka=").append(ka).append(", jg=").append(jg)
                            .append(", pos=").append(pos).append(", kick=").append(kick).append(")");
                }
            } catch (Throwable t) {
                bad.append(" limbo(").append(t.getClass().getSimpleName()).append(")");
            }

            return " | readback " + ok + "/" + total + (bad.length() == 0 ? " toate ok" : " ESUATE:" + bad)
                    + " [" + summary() + "]";
        } catch (Throwable t) {
            return " | readback: " + t.getClass().getSimpleName()
                    + (t.getMessage() == null ? "" : ": " + t.getMessage());
        }
    }
}
