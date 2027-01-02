package ro.oxihybrid.core.light;

import ro.oxihybrid.core.NativeLibrary;
import ro.oxihybrid.palette.BitsOracle;

import java.lang.reflect.Field;

/**
 * rs-258 — FAZA 2 heightmap: paritatea kernel-vs-oracol pe date REALE.
 *
 * <p>La sav (cap strict), pentru fiecare hartă de înălțimi reală găsită prin
 * reflexie după TIP (long[37], SRG-proof ca restul familiei): kernelul #21
 * ({@code unpackMap}) desface toate 256 înăltimile ÎNTR-UN apel JNI, oracolul
 * pur ({@link BitsOracle#readHeightEntry}) le desface independent, și
 * comparăm bit-exact. Orice diferență = mismatch contorizat (spectator).
 *
 * <p>Nimic nu se întoarce în world. Fail-open. Cap: 8 chunkuri × 2 hărți.
 */
public final class HeightMapParityShadow {
    private HeightMapParityShadow() {
    }

    /** cate chunkuri salvate verificam maximum. */
    public static final int CAP = 8;

    /** cate harti verificam maximum per chunk. */
    public static final int MAPS_PER_CHUNK = 2;

    private static volatile long chunksSeen;
    private static volatile long mapsSeen;
    private static volatile long entriesCompared;
    private static volatile long entriesMatched;
    private static volatile long entriesMismatched;
    private static volatile long kernelRefused;
    private static volatile long fails;
    private static volatile long nanos;

    /** Numara si imbraca orice eroare: umbra nu poate rupe un sav. */
    static void noteFail(Throwable t) {
        fails++;
    }

    /** contoare pentru poarta FAZA 2 (PUR citire). */
    public static long entriesCompared() {
        return entriesCompared;
    }

    public static long entriesMismatched() {
        return entriesMismatched;
    }

    /** Poarta chemata din {@code ChunkSaveHook.onWrite} (fail-open). */
    public static void onChunkSave(Object chunk) {
        if (chunk == null) {
            return;
        }
        long t0 = System.nanoTime();
        try {
            if (chunksSeen >= CAP || !NativeLibrary.isLoaded()) {
                return;
            }
            chunksSeen++;
            int maps = 0;
            for (Field f1 : chunk.getClass().getDeclaredFields()) {
                if (maps >= MAPS_PER_CHUNK) {
                    break;
                }
                Object l1;
                try {
                    f1.setAccessible(true);
                    l1 = f1.get(chunk);
                } catch (Throwable t) {
                    continue;
                }
                if (l1 == null) {
                    continue;
                }
                for (Field f2 : l1.getClass().getDeclaredFields()) {
                    if (maps >= MAPS_PER_CHUNK) {
                        break;
                    }
                    Object l2;
                    try {
                        f2.setAccessible(true);
                        l2 = f2.get(l1);
                    } catch (Throwable t) {
                        continue;
                    }
                    if (l2 == null) {
                        continue;
                    }
                    for (Field f3 : l2.getClass().getDeclaredFields()) {
                        if (f3.getType() != long[].class) {
                            continue;
                        }
                        f3.setAccessible(true);
                        Object v = f3.get(l2);
                        if (!(v instanceof long[])) {
                            continue;
                        }
                        long[] storage = (long[]) v;
                        if (storage.length != 37) {
                            continue;
                        }
                        mapsSeen++;
                        if (compareMap(storage)) {
                            maps++;
                        }
                        if (maps >= MAPS_PER_CHUNK) {
                            break;
                        }
                    }
                }
            }
        } catch (Throwable t) {
            noteFail(t);
        } finally {
            nanos += System.nanoTime() - t0;
        }
    }

    /**
     * Compara o harta reala: kernel unpackMap vs oracol pur, 256 intrari.
     * intoarce true daca harta a fost comparata (kernelul a raspuns).
     */
    static boolean compareMap(long[] storage) {
        long[] kernel = new long[256];
        int r = ro.oxihybrid.palette.HeightMapCodec.unpackMap(
                storage, storage.length, kernel, kernel.length);
        if (r < 0) {
            kernelRefused++;
            return false;
        }
        int same = 0;
        for (int i = 0; i < 256; i++) {
            int k = (int) kernel[i];
            int o = BitsOracle.readHeightEntry(storage, i);
            if (k == o) {
                same++;
            }
        }
        entriesCompared += 256;
        entriesMatched += same;
        entriesMismatched += 256 - same;
        return true;
    }

    /** Receipt-ul FAZA 2 heightmap, in stilul casei. Pur Java. */
    public static String receipt() {
        return "heightmap_faza2: spectator | cap " + CAP + " chunkuri x " + MAPS_PER_CHUNK
                + " harti | kernel unpackMap vs oracol pur BitsOracle, bit-exact"
                + " | harti " + mapsSeen + " | intrari " + entriesCompared
                + " | match " + entriesMatched + " | mismatch " + entriesMismatched
                + " | refuzuri " + kernelRefused + " | erori " + fails;
    }
}
