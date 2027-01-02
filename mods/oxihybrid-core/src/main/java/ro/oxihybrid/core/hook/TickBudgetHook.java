package ro.oxihybrid.core.hook;

/**
 * rs-259 — FAZA 1 tick_budget: masuratoarea reala la poarta de tick
 * dovedita (GcPoolTickMixin -> ServerChunkProvider.tick).
 *
 * <p>Ce face: cronometreaza DURATA reala a fiecarui tick de server si
 * tine contorul verdictelor fata de bugetul de 50 ms (20 TPS). Acesta e
 * FAZA 1 (masuratoare): kernelul `tick_budget` (port Lithium LCG pentru
 * pozitiile de random-tick, JNI existent) isi va lua call-site-ul real
 * pe fluxul de random-tick DUPA cens-ul de boot (numele SRG reale ale
 * metodei getPosRandom — aceeasi disciplina ca la sweep, unde am platit
 * de 2 ori pentru nume inventate). Masuratoarea de aici e cerinta
 * prealabila: arata cat buget chiar are tick-ul real.
 *
 * <p>Fail-open, zero alocari, contoare volatile. Pur Java: receipt
 * testabil fara Minecraft si fara natives.
 */
public final class TickBudgetHook {
    private TickBudgetHook() {
    }

    /** bugetul de referinta per tick, ms (20 TPS). */
    public static final long BUDGET_MS = 50;

    private static volatile long ticksSeen;
    private static volatile long nanosTotal;
    private static volatile long nanosMax;
    private static volatile long overBudget;
    private static volatile long startedNanos;

    /** Poarta la HEAD-ul tick-ului de server (fail-open). */
    public static void onTickStart() {
        startedNanos = System.nanoTime();
    }

    /** Poarta la RETURN-ul tick-ului (durata reala + verdict buget). */
    public static void onTickEnd() {
        long start = startedNanos;
        if (start <= 0) {
            return;
        }
        startedNanos = 0;
        long dur = System.nanoTime() - start;
        ticksSeen++;
        nanosTotal += dur;
        if (dur > nanosMax) {
            nanosMax = dur;
        }
        if (dur > BUDGET_MS * 1_000_000L) {
            overBudget++;
        }
    }

    /** Receipt-ul FAZA 1 tick_budget, in stilul casei. Pur Java. */
    public static String receipt() {
        long avg = (ticksSeen > 0) ? (nanosTotal / ticksSeen) : 0;
        return "tick_budget_faza1: masuratoare la poarta de tick dovedita"
                + " | buget " + BUDGET_MS + " ms (20 TPS)"
                + " | tickuri " + ticksSeen + " | medie " + avg + " ns"
                + " | max " + nanosMax + " ns | peste buget " + overBudget
                + " | call-site full (random-tick LCG) = la cens boot, ca la sweep";
    }
}
