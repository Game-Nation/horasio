package ro.oxihybrid.core.light;

/**
 * Faza 1 a cablarii ASM pentru lumina (Loop76) — perechea poartei
 * {@code OxiAgent.LightGate}.
 *
 * <p>Injecția e doar măsurătoare: vanilla răspunde de lumină până la capăt,
 * hook-ul cronometrează cât din tick mănâncă real motorul de lumină
 * (slot motor = {@code LightEngine.tick}, slot fatadă =
 * {@code LevelLightEngine.tick} — punctul prin care trece toată lumina
 * la fiecare tick). Fără alocare: toate contoarele sunt long-uri statice,
 * nanotimpul e o operație JDK. Faza 2 (loop-ul următor) înlocuiește
 * propagarea pe secțiune cu kernelul nativ {@code light_pool} prin
 * {@link ro.oxihybrid.light.LightSpread#trySpread(byte[], byte[])}.
 *
 * <p>Contoarele sunt volatile: le scrie threadul de lumină și le citește
 * self-testul din alt thread — poate vedea o valoare ușor veche, niciodată
 * una mințită.
 */
public final class LightPoolHook {
    private LightPoolHook() {
    }

    private static volatile long engineStart;
    private static volatile long engineHits;
    private static volatile long engineNanos;
    private static volatile long facadeStart;
    private static volatile long facadeHits;
    private static volatile long facadeNanos;

    /** Poartă la HEAD-ul {@code LightEngine.tick}. */
    public static void onEngineTick(Object engine) {
        engineStart = System.nanoTime();
    }

    /** Poartă la fiecare RETURN din {@code LightEngine.tick}. */
    public static void onEngineReturn() {
        long start = engineStart;
        if (start > 0) {
            engineNanos += System.nanoTime() - start;
            engineHits++;
            engineStart = 0;
        }
    }

    /** Poartă la HEAD-ul {@code LevelLightEngine.tick}. */
    public static void onFacadeTick(Object facade) {
        facadeStart = System.nanoTime();
    }

    /** Poartă la fiecare RETURN din {@code LevelLightEngine.tick}. */
    public static void onFacadeReturn() {
        long start = facadeStart;
        if (start > 0) {
            facadeNanos += System.nanoTime() - start;
            facadeHits++;
            facadeStart = 0;
        }
    }

    public static long engineHits() {
        return engineHits;
    }

    public static long engineNanos() {
        return engineNanos;
    }

    public static long facadeHits() {
        return facadeHits;
    }

    public static long facadeNanos() {
        return facadeNanos;
    }
}
