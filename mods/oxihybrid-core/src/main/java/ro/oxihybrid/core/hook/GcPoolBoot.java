package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Arms the production gc_free pool once, at boot, before anything else can
 * initialize it with a toy size.
 *
 * <p><b>Why a production size matters.</b> The pool is a fixed set of
 * off-heap blocks: {@code init(blocks, blockBytes)} allocates them eagerly
 * and refuses any later re-init (rc {@code 2}). A toy pool armed first would
 * own the name for the whole run. So the FIRST init on the JVM must be the
 * real one: 256 blocks x 32 KiB = 8 MiB off-heap, allocated at premain, off
 * the steady-state heap. The per-save synthetic init that used to run in the
 * save gate moved to {@link BootExercisers} and now returns code 2 against
 * this pool -- exercised, not re-sized.
 *
 * <p><b>Honest scope.</b> This is the pool ARMED, not a consumer wired: the
 * off-heap consumers that make it earn its memory arrive with the FAZA 2
 * tracker (chunk-holder staging, contract V4). Until then the memory is
 * reserved and the counters are printed at boot, so the next step starts
 * from "armed and counted", never from "was it even initialized?".
 *
 * <p>Fail-open: any failure leaves the pool unarmed and returns a note that
 * says exactly that.
 */
public final class GcPoolBoot {
    private GcPoolBoot() {
    }

    /** 256 blocks x 32768 bytes = 8 MiB, off-heap, once. */
    static final long BLOCKS = 256;
    static final int BLOCK_BYTES = 32 * 1024;

    private static volatile boolean armed;
    private static volatile String armNote = "nearmat";

    /**
     * Arms the production pool exactly once; later calls return the receipt
     * without re-initializing. Never throws.
     */
    public static synchronized String arm() {
        if (armed) {
            return receipt();
        }
        try {
            if (!NativeLibrary.isLoaded()) {
                armNote = "refuzat (nativul nu e incarcat)";
                return receipt();
            }
            int rc = NativeLibrary.gcPoolInit(BLOCKS, BLOCK_BYTES);
            if (rc == 0) {
                armed = true;
                long used = NativeLibrary.gcPoolUsed();
                long blocks = NativeLibrary.gcPoolBlocks();
                int blockBytes = NativeLibrary.gcPoolBlockBytes();
                armNote = "ARMAT " + blocks + "x" + blockBytes + " ("
                        + (blocks * blockBytes / (1024 * 1024)) + " MiB off-heap), used=" + used;
            } else if (rc == 2) {
                // Someone initialized before us. Report what actually owns it.
                armed = true;
                armNote = "deja initializat de altcineva: blocks="
                        + NativeLibrary.gcPoolBlocks() + ", blockBytes="
                        + NativeLibrary.gcPoolBlockBytes();
            } else {
                armNote = "refuzat de kernel (rc " + rc + ")";
            }
        } catch (Throwable t) {
            armNote = "aruncat " + t.getClass().getSimpleName();
        }
        return receipt();
    }

    /** One line for the boot receipt; never throws. */
    public static String receipt() {
        return "gc_pool: " + armNote;
    }

    public static boolean isArmed() {
        return armed;
    }
}
