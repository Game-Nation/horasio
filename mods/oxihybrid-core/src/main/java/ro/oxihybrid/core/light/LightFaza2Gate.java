package ro.oxihybrid.core.light;

/**
 * rs-257 — FAZA 2 LUMINA: poarta de flip la decident (ca la tracker).
 *
 * <p>Logica PURĂ: fereastra de dovezi + flag, IDENTICA ca formă cu FAZA 2
 * tracker (rs-252): minim 100.000 comparări (nibble-uri de lumină + intrări
 * de paletă + înălțimi), buget 1 mismatch/10.000, flag
 * {@code OXI_LIGHT_FAZA2} default OFF, fail-open. Flip-ul REAL se face la
 * boot-ul serverului, DUPĂ fereastra curată — niciodată din CI, niciodată
 * din micie.
 */
public final class LightFaza2Gate {
    private LightFaza2Gate() {
    }

    /** minim de comparări înainte de orice decizie. */
    public static final long MIN_EVIDENCE = 100_000L;

    /** buget: 1 mismatch la 10.000 comparări. */
    public static final long MISMATCH_DENOM = 10_000L;

    /** Stingem discutia "pornit/oprit": parsat o singura data. */
    private static final boolean FLAG =
            Boolean.parseBoolean(System.getProperty("oxi.light.faza2", "false"));

    /** fereastra e curata? PUR: comparari >= minim si bugetul de mismatch. */
    public static boolean windowClean(long compared, long mismatches) {
        if (compared < MIN_EVIDENCE) {
            return false;
        }
        return mismatches * MISMATCH_DENOM <= compared;
    }

    /** flip-ul permis? flag PORNIT + fereastra curata. PUR. */
    public static boolean canFlip(long compared, long mismatches) {
        return FLAG && windowClean(compared, mismatches);
    }

    /** comparările totale din ambele umbre (lumină + heightmap). PUR citire. */
    public static long totalCompared() {
        return LightParityShadow.bytesCompared()
                + LightParityShadow.paletteCompared()
                + HeightMapParityShadow.entriesCompared();
    }

    /** mismatch-urile totale din ambele umbre. PUR citire. */
    public static long totalMismatches() {
        return LightParityShadow.mismatches()
                + LightParityShadow.paletteMismatches()
                + HeightMapParityShadow.entriesMismatched();
    }

    /** Receipt-ul FAZA 2 lumina, in stilul casei (o linie, limitele + starea). */
    public static String receipt() {
        long c = totalCompared();
        long m = totalMismatches();
        return "light_faza2_gate: " + (FLAG ? "FLAG=1" : "OFF (default, flag OXI_LIGHT_FAZA2=1)")
                + " | flip doar la boot dupa fereastra curata"
                + " | minim " + MIN_EVIDENCE + " comparari"
                + " | buget 1 mismatch/" + MISMATCH_DENOM
                + " | acum comparari " + c + " | mismatch " + m
                + " | fereastra " + (windowClean(c, m) ? "CURATA" : "in colectare");
    }
}
