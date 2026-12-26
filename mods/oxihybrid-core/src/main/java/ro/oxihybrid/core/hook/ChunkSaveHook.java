package ro.oxihybrid.core.hook;

/**
 * Faza 1 a cablarii ASM pentru calea de salvare a chunkurilor (Loop76) —
 * perechea poartei {@code OxiAgent.SaveGate}.
 *
 * <p>{@code ChunkSerializer.write(ServerWorld, Chunk)} e locul unde fiecare
 * chunk e desfacut în NBT la salvare — cu lumină, blocuri și entități pe
 * secțiuni. Faza 1 doar măsoară (durată + număr de salvări); vanilla scrie
 * tot. Faza 2 mută desfacerea secțiunilor pe arena nativă prin
 * {@link SectionArenaHook} (operatiile 0-8 deja verificate la boot),
 * adică heap-ul dispare din calea de save exact cum a promis planul
 * ForgeRust SectionArena.
 *
 * <p>Fail-closed ca restul familiei: metodele nu aruncă nimic și nu schimbă
 * fluxul — o poartă care nu s-a aplicat lasă clasa vanilla exact.
 */
public final class ChunkSaveHook {
    private ChunkSaveHook() {
    }

    private static volatile long saveStart;
    private static volatile long saveHits;
    private static volatile long saveNanos;

    /** Poartă la HEAD-ul {@code ChunkSerializer.write}. */
    public static void onWrite(Object world, Object chunk) {
        saveStart = System.nanoTime();
        if (chunk != null) {
            // Faza 2b-alfa: umbra pe date REALE (tipuri, nu nume => SRG-proof).
            // Nu arunca nimic; vanilla scrie chunkul indiferent de umbra.
            ro.oxihybrid.core.light.SectionShadow.shadowChunk(chunk);
        }
    }

    /** Poartă la fiecare ARETURN din {@code ChunkSerializer.write}. */
    public static void onWriteReturn() {
        long start = saveStart;
        if (start > 0) {
            saveNanos += System.nanoTime() - start;
            saveHits++;
            saveStart = 0;
        }
    }

    public static long saveHits() {
        return saveHits;
    }

    public static long saveNanos() {
        return saveNanos;
    }
}
