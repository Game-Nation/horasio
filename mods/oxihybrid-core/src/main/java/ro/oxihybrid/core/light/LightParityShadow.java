package ro.oxihybrid.core.light;

import ro.oxihybrid.core.NativeLibrary;

import java.lang.reflect.Field;

/**
 * rs-255 — FAZA 2 beta a cablarii lumina: integrity-shadow pe fluxul REAL.
 *
 * <p>La fiecare sav (cap strict), pentru sectiunile reale extrase prin
 * reflexie dupa TIP (SRG-proof, ca {@link SectionShadow}), luam TOATE
 * nibble-urile de lumina (block + sky), le despachetam si le dam kernelului
 * #23 ({@code light_full}) cu opacitate SOLID-BOX (15 peste tot). In aceasta
 * configuratie propagarea trebuie sa fie un NOP pe loc: un camp asezat de
 * vanilla nu are voie sa se miste cand niciun photon nu poate trece. Deci
 * verificarea hard este: <b>kernelul pastreaza campul byte-identic</b>.
 * Orice diferenta = mismatch contorizat (nu corectat — spectator).
 *
 * <p>De ce e pasul mecanic final inainte de paritate: doveste pe date reale
 * ca lantul JNI mananca campurile reale si le intoarce intacte. Pasul
 * urmator (rs-256) hraneste opacitatea REALA (tabela block-state -> opacity
 * rezolvata in runtime real, nu in sandbox); apoi fereastra de paritate
 * (rs-257) deblocheaza flip-ul la decident, exact ca FAZA 2 tracker
 * (fereastra + buget + flag, default OFF, fail-open).
 *
 * <p>Nimic nu se intoarce in world. Toate greselile sunt numarate, nu
 * aruncate. Fiecare sav proceseaza maximum {@value #SECTIONS_PER_CHUNK}
 * sectiuni cu nibble-uri reale, iar global maximum {@value #CAP} chunkuri.
 */
public final class LightParityShadow {
    private LightParityShadow() {
    }

    /** cate chunkuri salvate verificam maximum (esantion, nu tot fluxul). */
    public static final int CAP = 8;

    /** cate sectiuni cu nibble-uri reale verificam maximum per chunk. */
    public static final int SECTIONS_PER_CHUNK = 4;

    /** Stingem discutia "pornit/oprit": parsat o singura data. */
    private static final boolean ENABLED =
            Boolean.parseBoolean(System.getProperty("oxi.light.parity", "true"));

    private static volatile boolean resolved;
    private static volatile boolean resolveFailed;
    private static Field chunkSectionsField;

    private static volatile long chunksSeen;
    private static volatile long sectionsSeen;
    private static volatile long nibblesChecked;
    private static volatile long bytesCompared;
    private static volatile long bytesMatched;
    private static volatile long mismatches;
    private static volatile long kernelRefused;
    private static volatile long fails;
    private static volatile long nanos;

    /** Cutia solida: 15 peste tot = propagarea trebuie sa fie NOP pe loc. */
    private static final byte[] SOLID = new byte[4096];

    static {
        java.util.Arrays.fill(SOLID, (byte) 15);
    }

    /** Numara si imbraca orice eroare: umbra nu poate rupe un sav. */
    static void noteFail(Throwable t) {
        fails++;
    }

    private static boolean resolve() {
        if (resolved) {
            return chunkSectionsField != null;
        }
        if (resolveFailed) {
            return false;
        }
        try {
            Class<?> chunk = Class.forName("net.minecraft.world.chunk.Chunk");
            Class<?> section = Class.forName("net.minecraft.world.chunk.ChunkSection");
            Field found = null;
            for (Field f : chunk.getDeclaredFields()) {
                if (f.getType().isArray() && f.getType().getComponentType() == section) {
                    f.setAccessible(true);
                    found = f;
                    break;
                }
            }
            chunkSectionsField = found;
            resolved = true;
            return found != null;
        } catch (Throwable t) {
            resolveFailed = true;
            noteFail(t);
            return false;
        }
    }

    private static Object[] sectionsOf(Object chunk) throws IllegalAccessException {
        Object v = chunkSectionsField.get(chunk);
        return (v instanceof Object[]) ? (Object[]) v : null;
    }

    /** Extrage byte[]-ul dintr-un NibbleArray viu, dupa TIP (SRG-proof). */
    private static byte[] nibbleData(Object nibble) {
        if (nibble == null) {
            return null;
        }
        try {
            for (Field f : nibble.getClass().getDeclaredFields()) {
                if (f.getType() == byte[].class) {
                    f.setAccessible(true);
                    Object v = f.get(nibble);
                    return (v instanceof byte[]) ? (byte[]) v : null;
                }
            }
        } catch (Throwable t) {
            noteFail(t);
        }
        return null;
    }

    /** Despacheteaza un nibble 4-bit (2048 B) in 4096 de niveluri 0..15. */
    static void unpack(byte[] nib, byte[] out) {
        for (int i = 0; i < 4096; i++) {
            int b = nib[i >> 1] & 0xFF;
            out[i] = (byte) ((i & 1) == 0 ? (b & 0xF) : ((b >> 4) & 0xF));
        }
    }

    /** Impacheteaza inapoi 4096 niveluri in nibble 4-bit (2048 B). */
    static byte[] pack(byte[] level) {
        byte[] nib = new byte[2048];
        for (int i = 0; i < 4096; i++) {
            int v = level[i] & 0xF;
            if ((i & 1) == 0) {
                nib[i >> 1] = (byte) (v);
            } else {
                nib[i >> 1] |= (byte) (v << 4);
            }
        }
        return nib;
    }

    /**
     * Compara doua campuri 4096 si intoarce cate celule sunt egale.
     * Pur Java: testabil fara Minecraft si fara natives.
     */
    static int compareSame(byte[] a, byte[] b) {
        int same = 0;
        for (int i = 0; i < 4096; i++) {
            if (a[i] == b[i]) {
                same++;
            }
        }
        return same;
    }

    /** Poarta chemata din {@code ChunkSaveHook.onWrite} (fail-open). */
    public static void onChunkSave(Object chunk) {
        if (!ENABLED || chunk == null) {
            return;
        }
        long t0 = System.nanoTime();
        try {
            if (chunksSeen >= CAP || !NativeLibrary.isLoaded() || !resolve()) {
                return;
            }
            chunksSeen++;
            Object[] sections = sectionsOf(chunk);
            if (sections == null) {
                return;
            }
            int realSections = 0;
            byte[] level = new byte[4096];
            byte[] seed = new byte[4096];
            for (Object s : sections) {
                if (s == null || realSections >= SECTIONS_PER_CHUNK) {
                    continue;
                }
                sectionsSeen++;
                boolean sectionReal = false;
                for (Field f : s.getClass().getDeclaredFields()) {
                    if (f.getType() != Class.forName("net.minecraft.world.chunk.NibbleArray")) {
                        continue;
                    }
                    f.setAccessible(true);
                    byte[] data = nibbleData(f.get(s));
                    if (data == null || data.length < 2048) {
                        continue;
                    }
                    sectionReal = true;
                    nibblesChecked++;
                    unpack(data, level);
                    System.arraycopy(level, 0, seed, 0, 4096);
                    int r = NativeLibrary.lightFullPropagate(SOLID, seed, 16, 16, 16);
                    if (r < 0) {
                        kernelRefused++;
                        continue;
                    }
                    int same = compareSame(seed, level);
                    bytesCompared += 4096;
                    bytesMatched += same;
                    mismatches += 4096 - same;
                }
                if (sectionReal) {
                    realSections++;
                }
            }
        } catch (Throwable t) {
            noteFail(t);
        } finally {
            nanos += System.nanoTime() - t0;
        }
    }

    /**
     * Receipt-ul FAZA 2 lumina, in stilul casei (o linie, limitele + starea).
     * Pur Java: testabil fara Minecraft si fara natives.
     */
    public static String receipt() {
        return "light_faza2: " + (ENABLED ? "PORNIT" : "OPRIT (oxi.light.parity=0)")
                + " | spectator: nimic nu se intoarce in world"
                + " | cap " + CAP + " chunkuri x " + SECTIONS_PER_CHUNK + " sectiuni"
                + " | nop-solid-box: campul vanilla trebuie sa ramana byte-identic"
                + " | nibble-uri " + nibblesChecked + " | bytes " + bytesCompared
                + " | match " + bytesMatched + " | mismatch " + mismatches
                + " | refuzuri kernel " + kernelRefused + " | erori " + fails
                + " | opacitatea reala si flip-ul = rs-256/257";
    }
}
