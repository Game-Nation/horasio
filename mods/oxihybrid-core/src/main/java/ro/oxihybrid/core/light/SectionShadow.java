package ro.oxihybrid.core.light;

import ro.oxihybrid.core.NativeLibrary;

import java.lang.reflect.Field;

/**
 * Faza 2b-alfa a cablarii lumina -> kernel: UMBRA pe date REALE.
 *
 * <p>Cand poarta save vede un {@code Chunk} viu, umbrim sectiunile lui:
 * extragem prin reflexie vectorii REALI de lumina (NibbleArray -> byte[])
 * si ii dam kernelului {@code light_pool} sa-i prelucreze pe o copie.
 * Vanilla nu primeste inapoi nimic -- kernelul e spectator, nu decident,
 * pana la masuratori si paritate pe fluxul real. Ce dovedeste: lantul
 * JNI mananca date de Minecraft vii, nu doar vectori de banc.
 *
 * <p>De ce e SRG-PROOF: reflexia nu cauta NICIODATA dupa nume (numele de
 * campuri sunt field_1234 pe runtime), ci dupa TIP -- Chunk -> ChunkSection[],
 * ChunkSection -> NibbleArray, NibbleArray -> byte[]. Tipurile nu sunt
 * renumite niciodata, deci lucraza identic pe Mohist/Forge, cu sau fara
 * mapping-uri. Clasele se rezolva dupa numele oficial (clasele nu sunt SRG
 * in 1.16.5 Forge).
 *
 * <p>Fail-closed ca restul familiei: orice gresit intoarce implicit, e
 * numarat si nu arunca nimic in tick; umbra e limitata la primele
 * {@value #CAP} chunkuri salvate ca sa nu coste CPU pe servere reale.
 * Opaque-ul e zero-sintetic in aceasta faza (niveluri reale, fara
 * blocanţi) -- onest declarat in contor, nu ascuns.
 */
public final class SectionShadow {
    private SectionShadow() {
    }

    /** cate chunkuri salvate umbraim maximum (esantion, nu tot fluxul). */
    public static final int CAP = 12;

    private static volatile boolean resolved;
    private static volatile boolean resolveFailed;
    private static Field chunkSectionsField;
    private static volatile long chunksSeen;
    private static volatile long sectionsFound;
    private static volatile long nibblesReal;
    private static volatile long shadowNanos;
    private static volatile long kernelCalls;
    private static volatile long kernelRefused;
    private static volatile long paletteSections;
    private static volatile long paletteEntriesRead;
    private static volatile int paletteBitsMaxSeen;
    private static volatile long heightMapsRead;
    private static volatile long heightValuesRead;
    // BATCH: terenul dovedit al arenei (loop87: 1 sectiune/runda = 0.22x;
    // churn real = 2.80x). Sav-urile vi vin in batch: colectam sectiunile
    // reale si le dam arena o singura data per pas de sav.
    private static final java.util.ArrayDeque<byte[]> BATCH = new java.util.ArrayDeque<>();
    private static final int BATCH_LIMIT = 512;
    // pragul real de rulare: un sav-tipic aduna ~64 de sectiuni; la prag
    // umbra RULEAZA batch-ul singur (pe threadul de sav), asa cum o va face
    // si promotia. Tunabil pentru experimente fara rebuild.
    private static final int BATCH_THRESHOLD =
            Integer.getInteger("oxi.shadow.batchThreshold", 64);
    private static volatile long batchesRun;
    private static volatile long batchSections;
    private static volatile long batchNanos;
    private static volatile long fails;

    private static final ThreadLocal<byte[]> LEVEL = ThreadLocal.withInitial(() -> new byte[4096]);
    private static final ThreadLocal<byte[]> OPAQUE = ThreadLocal.withInitial(() -> new byte[4096]);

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
            Class<?> nibble = Class.forName("net.minecraft.world.chunk.NibbleArray");
            for (Field f : chunk.getDeclaredFields()) {
                if (f.getType() == Class.forName("[Lnet.minecraft.world.chunk.ChunkSection;")) {
                    f.setAccessible(true);
                    chunkSectionsField = f;
                }
            }
            if (chunkSectionsField == null) {
                // fallback: primul camp de tip vector cu tipul de baza ChunkSection
                for (Field f : chunk.getDeclaredFields()) {
                    if (f.getType().isArray() && f.getType().getComponentType() == section) {
                        f.setAccessible(true);
                        chunkSectionsField = f;
                        break;
                    }
                }
            }
            if (chunkSectionsField == null) {
                resolveFailed = true;
                return false;
            }
            resolved = true;
            return true;
        } catch (Throwable t) {
            resolveFailed = true;
            return false;
        }
    }

    private static Object[] sectionsOf(Object chunk) throws IllegalAccessException {
        Object v = chunkSectionsField.get(chunk);
        if (v instanceof Object[]) {
            return (Object[]) v;
        }
        return null;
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
            fails++;
        }
        return null;
    }

    /** Despacheteaza un nibble 4-bit (2048 B) in 4096 de niveluri 0..15. */
    private static void unpack(byte[] nib, byte[] out) {
        for (int i = 0; i < 4096; i++) {
            int b = nib[i >> 1] & 0xFF;
            out[i] = (byte) ((i & 1) == 0 ? (b & 0xF) : ((b >> 4) & 0xF));
        }
    }

    /**
     * Umbra un chunk salvat: sectiuni reale -> niveluri reale -> kernel.
     * intoarce numarul de sectiuni prelucrate de kernel (>=0) sau negativ.
     */
    public static int shadowChunk(Object chunk) {
        long t0 = System.nanoTime();
        try {
            if (chunksSeen >= CAP || !NativeLibrary.isLoaded() || !resolve()) {
                return -1;
            }
            chunksSeen++;
            Object[] sections = sectionsOf(chunk);
            if (sections == null) {
                return -2;
            }
            int done = 0;
            byte[] opaque = OPAQUE.get();
            for (Object s : sections) {
                if (s == null) {
                    continue;
                }
                sectionsFound++;
                enqueueSection(s);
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
                    nibblesReal++;
                    sectionReal = true;
                    byte[] level = LEVEL.get();
                    unpack(data, level);
                    int r = ro.oxihybrid.light.LightSpread.trySpread(level, opaque);
                    if (r >= 0) {
                        kernelCalls++;
                        done++;
                    } else {
                        kernelRefused++;
                    }
                    // rs-218: light_full pe o COPIE a aceluiasi nibble real
                    // (sky + block, 16x16x16). Nimic nu se intoarce in world.
                    ro.oxihybrid.core.hook.ReadbackHook.lightFull(opaque, level, 16, 16, 16);
                }
                if (sectionReal) {
                    // primul nibble real al sectiunii e destul pentru faza-alfa
                    break;
                }
            }
            // si PALETA de BLOCURI a primei sectiuni: gasim recursiv un obiect
            // care tine un long[] (BitArray/Palette de 1.16.5) si citim 8
            // intrari reale prin kernelul #20 (PaletteCodec.getEntry) --
            // dovedeste ca kernelul mananca LongArray REAL de blocuri, nu
            // banc. SRG-proof: cautare dupa TIP (long[]), nu dupa nume.
            for (Object s2 : sections) {
                if (s2 == null) {
                    continue;
                }
                if (shadowPalette(s2)) {
                    paletteSections++;
                }
                break;
            }
            // si HEIGHTMAP-urile chunkului (kernel #21): Chunk tine hartile in
            // structuri cu long[] intern (adancime 2 la nivel de chunk); citim
            // 8 inaltimi reale prin HeightMapCodec.tryGetHeight — acelasi
            // drum SRG-proof dupa TIP. Primul map gasit e destul pentru faza.
            if (shadowHeightMaps(chunk)) {
                heightMapsRead++;
            }
            return done;
        } catch (Throwable t) {
            fails++;
            return -3;
        } finally {
            shadowNanos += System.nanoTime() - t0;
        }
    }

    /**
     * Cauta recursiv (adancime 1) un long[] intr-un obiect al sectiunii si
     * citeste pana la 8 intrari reale prin kernelul #20. intoarce true daca
     * a citit cel putin o intrare. Toate greselile sunt numarate, nu aruncate.
     */
    private static boolean shadowPalette(Object section) {
        try {
            for (Field f1 : section.getClass().getDeclaredFields()) {
                f1.setAccessible(true);
                Object holder = f1.get(section);
                if (holder == null) {
                    continue;
                }
                for (Field f2 : holder.getClass().getDeclaredFields()) {
                    if (f2.getType() != long[].class) {
                        continue;
                    }
                    f2.setAccessible(true);
                    Object v = f2.get(holder);
                    if (!(v instanceof long[])) {
                        continue;
                    }
                    long[] storage = (long[]) v;
                    if (storage.length == 0) {
                        continue;
                    }
                    // estimeaza bitwidth-ul 1.16.5 din lungime: 4096 intrari
                    // impachetate in `storage.length` longi => epl = 4096/len
                    int epl = Math.max(1, 4096 / storage.length);
                    int bits = Math.max(4, 64 / epl);
                    if (bits > 13) {
                        bits = 13;
                    }
                    if (bits > paletteBitsMaxSeen) {
                        paletteBitsMaxSeen = bits;
                    }
                    int read = 0;
                    for (int idx = 0; idx < 8; idx++) {
                        int val = ro.oxihybrid.palette.PaletteCodec.tryGetEntry(storage, bits, idx);
                        if (val >= 0) {
                            paletteEntriesRead++;
                            read++;
                        } else {
                            kernelRefused++;
                        }
                    }
                    return read > 0;
                }
            }
        } catch (Throwable t) {
            fails++;
        }
        return false;
    }

    public static long chunksSeen() {
        return chunksSeen;
    }

    public static long paletteSections() {
        return paletteSections;
    }

    public static long paletteEntriesRead() {
        return paletteEntriesRead;
    }

    public static int paletteBitsMaxSeen() {
        return paletteBitsMaxSeen;
    }

    public static long sectionsFound() {
        return sectionsFound;
    }

    public static long nibblesReal() {
        return nibblesReal;
    }

    public static long shadowNanos() {
        return shadowNanos;
    }

    public static long kernelCalls() {
        return kernelCalls;
    }

    public static long kernelRefused() {
        return kernelRefused;
    }

    public static long heightMapsRead() {
        return heightMapsRead;
    }

    public static long heightValuesRead() {
        return heightValuesRead;
    }

    public static long batchesRun() {
        return batchesRun;
    }

    public static long batchSections() {
        return batchSections;
    }

    public static long batchNanos() {
        return batchNanos;
    }

    public static int batchQueueSize() {
        synchronized (BATCH) {
            return BATCH.size();
        }
    }

    /**
     * Pune o sectiune reala (serializata simplu, primii bytes ai ei) in
     * coada de batch, fara sa blocheze niciodata sav-ul. Coada e limitata:
     * la depasire se pierde cea mai veche (esantion, nu arhiva).
     */
    private static void enqueueSection(Object section) {
        try {
            // seciunea viua nu-i un byte[]; extragem primul long[] gasit
            // (stocarea paletei) ca proxy de dimensiune + continut real
            byte[] probe = firstLongsAsBytes(section);
            if (probe == null || probe.length == 0) {
                return;
            }
            boolean runNow = false;
            synchronized (BATCH) {
                if (BATCH.size() >= BATCH_LIMIT) {
                    BATCH.poll();
                }
                BATCH.add(probe);
                runNow = BATCH.size() >= BATCH_THRESHOLD;
            }
            if (runNow) {
                // rulam pe threadul de sav, dar OUTSIDE lock-ul cozii
                runBatch();
            }
        } catch (Throwable t) {
            fails++;
        }
    }

    private static byte[] firstLongsAsBytes(Object section) {
        try {
            for (Field f1 : section.getClass().getDeclaredFields()) {
                f1.setAccessible(true);
                Object l1 = f1.get(section);
                if (l1 == null) {
                    continue;
                }
                for (Field f2 : l1.getClass().getDeclaredFields()) {
                    if (f2.getType() != long[].class) {
                        continue;
                    }
                    f2.setAccessible(true);
                    Object v = f2.get(l1);
                    if (v instanceof long[] && ((long[]) v).length > 0) {
                        long[] storage = (long[]) v;
                        byte[] out = new byte[storage.length * 8];
                        for (int i = 0; i < storage.length; i++) {
                            long x = storage[i];
                            out[i * 8] = (byte) x;
                            out[i * 8 + 1] = (byte) (x >> 8);
                            out[i * 8 + 2] = (byte) (x >> 16);
                            out[i * 8 + 3] = (byte) (x >> 24);
                            out[i * 8 + 4] = (byte) (x >> 32);
                            out[i * 8 + 5] = (byte) (x >> 40);
                            out[i * 8 + 6] = (byte) (x >> 48);
                            out[i * 8 + 7] = (byte) (x >> 56);
                        }
                        return out;
                    }
                }
            }
        } catch (Throwable t) {
            fails++;
        }
        return null;
    }

    /**
     * RULEAZA batch-ul acum: dam arena intreaga coada (put/release per batch,
     * compact la 10 runde) si intoarcem numarul de sectiuni procesate.
     * Chemat de self-test la boot si de oricine vrea sa vada churn-ul real.
     */
    public static int runBatch() {
        long t0 = System.nanoTime();
        int done = 0;
        try {
            long id = ro.oxihybrid.core.hook.SectionArenaHook.create(4 * 1024 * 1024);
            if (id <= 0) {
                return -1;
            }
            byte[] buf = new byte[4096];
            java.util.ArrayList<Long> handles = new java.util.ArrayList<>(BATCH_LIMIT);
            int round = 0;
            while (true) {
                byte[] sec;
                synchronized (BATCH) {
                    sec = BATCH.poll();
                }
                if (sec == null) {
                    break;
                }
                long h = ro.oxihybrid.core.hook.SectionArenaHook.put(id, sec);
                if (h > 0) {
                    handles.add(h);
                } else {
                    fails++;
                }
                done++;
                round++;
                if (round % 10 == 0) {
                    ro.oxihybrid.core.hook.SectionArenaHook.maybeCompact(id);
                }
                for (Long hh : handles) {
                    ro.oxihybrid.core.hook.SectionArenaHook.release(id, hh);
                }
                handles.clear();
            }
            ro.oxihybrid.core.hook.SectionArenaHook.destroy(id);
            batchesRun++;
            batchSections += done;
            batchNanos += System.nanoTime() - t0;
            return done;
        } catch (Throwable t) {
            fails++;
            return -2;
        }
    }

    /**
     * Cauta recursiv (adancime 2) long[]-urile de heightmap in structurile
     * chunkului si citeste 8 inaltimi reale prin kernelul #21 (formatul
     * 1.16.5 = 256 inaltimi la 9 biti = 37 longi, cautare dupa TIP =>
     * SRG-proof). true = a citit cel putin o valoare. Fail-closed ca
     * restul familiei: orice eroare e numarata, nu aruncata.
     */
    private static boolean shadowHeightMaps(Object chunk) {
        try {
            for (Field f1 : chunk.getClass().getDeclaredFields()) {
                f1.setAccessible(true);
                Object l1 = f1.get(chunk);
                if (l1 == null) {
                    continue;
                }
                for (Field f2 : l1.getClass().getDeclaredFields()) {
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
                        int read = 0;
                        for (int idx = 0; idx < 8; idx++) {
                            int val = ro.oxihybrid.palette.HeightMapCodec.tryGetHeight(storage, idx);
                            if (val >= 0) {
                                heightValuesRead++;
                                read++;
                            }
                        }
                        if (read > 0) {
                            return true;
                        }
                    }
                }
            }
        } catch (Throwable t) {
            fails++;
        }
        return false;
    }

    public static long fails() {
        return fails;
    }
}
