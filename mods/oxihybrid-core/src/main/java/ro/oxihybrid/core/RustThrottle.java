package ro.oxihybrid.core;

/**
 * Termometrul portilor: Rust doar unde Java chiar pierde.
 *
 * <p><b>De ce exista fisierul asta (masurat, nu ghicit).</b> Lineup-ul nostru,
 * 30 de jucatori, 4 repetari, aceeasi masina, stock vs rust
 * ({@code bench/lineup/2026-12-07/raw.csv}, bootstrap pe cele 4 repetari):
 *
 * <pre>
 *   forge-plain   8,29 -> 5,89 ms/tick   -28,9 %   CI -4,58..-0,59   CASTIG REAL
 *   oxihybrid     3,49 -> 4,13 ms/tick   +18,5 %   CI +0,05..+1,14   PIERDERE REALA
 *   arclight     3,52 -> 4,02 ms/tick    +14,3 %   CI -0,78..+1,84   zgomot
 * </pre>
 *
 * <p>Aceleasi nuclee, cu 100 de boti, au taiat jumatate din timpul de tick
 * (0,929 vs 1,874 ms, run 50489938059). Deci costul traversarii JNI este fix
 * per apel, iar castigul creste odata cu sarcina: un server de 30 de jucatori
 * plateste drumul si nu primeste nimic, unul de 100 primeste un castig real.
 * Clasa asta e comutatorul dintre cele doua stari, ca regula „Rust doar unde e
 * lent" sa fie o regula de runtime, nu un slogan.
 *
 * <p><b>Punctul de echilibru, spus onest.</b> Undeva intre 30 si 100 de
 * jucatori. Aleg 60 implicit: e mijlocul, e o constanta pe care o poate misca
 * un config, si fiecare numara de mai jos e o ghicita despre UNDE e linia,
 * niciodata despre DACA exista linia. Cele doua semnale sunt gratuite de citit:
 * hook-ul de tracker stie deja cati jucatori i s-au dat in mana, iar hook-ul de
 * compresie numara deja pachete.
 *
 * <p><b>Contractul, acelasi ca la orice poarta de aici.</b> Fara alocare pe
 * calea fierbinte, fara lock, fara fir, si nicio exceptie nu poate scapa; un
 * raspuns gresit plateste un pachet prin JDK, nu un octet gresit. campurile
 * sunt {@code volatile}, ca o schimbare sa fie vazuta fara bariera de memorie
 * scrisa de mine.
 *
 * <p><b>Manete (proprietați de sistem, citite o data la init).</b>
 * <ul>
 *   <li>{@code -Doxi.rust=on} forteaza toate portile deschise; orice alta
 *       valoare (sau lipsa ei) lasa modul {@code auto}. {@code on} e comutatorul
 *       de A/B: acelasi jar, masurat amandoua felurile.</li>
 *   <li>{@code -Doxi.rust.min.players=60}</li>
 *   <li>{@code -Doxi.rust.min.pps=4000} -- pachete pe secunda prin calea de
 *       compresie; un server aglomerat e aglomerat si cu putini jucatori.</li>
 * </ul>
 */
public final class RustThrottle {

    private RustThrottle() {
    }

    private static final boolean FORCE = readForce();
    private static final int MIN_PLAYERS = readInt("oxi.rust.min.players", 60);
    private static final long MIN_PPS = readLong("oxi.rust.min.pps", 4000L);

    /** Scris de hook-ul de tracker, o data pe trecerea de tracker; citit pe fiecare poarta. */
    private static volatile int players;

    /** Pachete numarate de cand s-a deschis fereastra, si ceasul ferestrei. */
    private static volatile long packets;
    private static volatile long windowStart = System.nanoTime();
    private static volatile long pps;

    private static volatile boolean lastWorth = false;
    private static volatile long lastSpeak;

    /** Intrebarea pe care o pune fiecare poarta. Nu arunca, nu blocheaza. */
    public static boolean worth() {
        if (FORCE) {
            lastWorth = true;
            return true;
        }
        if (players >= MIN_PLAYERS) {
            return say(true);
        }
        sampleWindow();
        if (pps >= MIN_PPS) {
            return say(true);
        }
        return say(false);
    }

    /** Alimentat de hook-ul de tracker, care are deja lista de jucatori in mana. */
    public static void notePlayers(int n) {
        if (n != players) {
            players = n;
        }
    }

    /** Alimentat de hook-ul de compresie, o data per pachet vazut. */
    public static void notePacket() {
        packets++;
    }

    /** Un rand in log, cel mult o data pe minut, si doar la schimbare. */
    private static boolean say(boolean now) {
        if (now != lastWorth) {
            long t = System.nanoTime();
            if (t - lastSpeak > 60000000000L) {
                lastSpeak = t;
                lastWorth = now;
                System.out.println("OxiAgent: RustThrottle "
                        + (now ? "DESCHIS -- Rust preia calea fierbinte"
                               : "INCHIS -- Java face singura, Rust nu plateste drumul")
                        + " (jucatori=" + players + " min=" + MIN_PLAYERS
                        + ", pps=" + pps + " min=" + MIN_PPS + ")");
            }
        }
        return lastWorth;
    }

    /** Recalculeaza pachete/secundă cand a trecut o secunda. Fara fir separat. */
    private static void sampleWindow() {
        long now = System.nanoTime();
        long start = windowStart;
        long span = now - start;
        if (span < 1000000000L) {
            return;
        }
        long counted = packets;
        packets = 0L;
        windowStart = now;
        pps = counted * 1000000000L / (span > 0L ? span : 1L);
    }

    /** O fotografie pentru orice raport sau linie de stats; alocă, deci NU pe calea fierbinte. */
    public static String status() {
        sampleWindow();
        return "RustThrottle mode=" + (FORCE ? "on(fortat)" : "auto")
                + " worth=" + lastWorth + " players=" + players
                + " minPlayers=" + MIN_PLAYERS + " pps=" + pps + " minPps=" + MIN_PPS;
    }

    private static boolean readForce() {
        try {
            String v = System.getProperty("oxi.rust");
            return v != null && v.trim().equalsIgnoreCase("on");
        } catch (Throwable t) {
            return false;
        }
    }

    private static int readInt(String key, int dflt) {
        try {
            String v = System.getProperty(key);
            if (v == null) {
                return dflt;
            }
            int n = Integer.parseInt(v.trim());
            return n < 0 ? dflt : n;
        } catch (Throwable t) {
            return dflt;
        }
    }

    private static long readLong(String key, long dflt) {
        try {
            String v = System.getProperty(key);
            if (v == null) {
                return dflt;
            }
            long n = Long.parseLong(v.trim());
            return n < 0L ? dflt : n;
        } catch (Throwable t) {
            return dflt;
        }
    }
}
