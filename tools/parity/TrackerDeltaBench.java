import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Random;
import ro.oxihybrid.tracker.NativeTracker;

/**
 * Java vs Rust, same process, same data, same ticks.
 *
 * The Java side is the cost model of the current server: for every entity and
 * every player, a boxed HashSet probe and a possible add or remove. It is also
 * the parity oracle, because it is the behaviour the server already has.
 * Rust must return the same deltas in the same order on every tick.
 *
 * Output lines (grep-able):
 *   PARITY ticks=N pairs=P deltas=D mismatches=M
 *   TIMING java_ns_per_tick=... rust_ns_per_tick=... ratio_java_over_rust=...
 *   VERDICT ...
 *
 * A timing number is about this one function. It is not a server result.
 */
public final class TrackerDeltaBench {

    static final int PLAYERS = 100;
    static final int ENTITIES = 400;
    static final double RADIUS = 48.0;
    static final double RADIUS2 = RADIUS * RADIUS;
    static final int TICKS = 600;
    static final int BLOCK = 25;
    static final int ROUNDS = 6;

    public static void main(String[] args) {
        String lib = System.getProperty("oxi.lib");
        if (lib == null) {
            System.out.println("VERDICT INVALID: -Doxi.lib not set");
            System.exit(2);
        }
        System.load(lib);

        Random rnd = new Random(20261204L);
        double[] players = new double[2 * PLAYERS];
        double[] entities = new double[2 * ENTITIES];
        for (int i = 0; i < players.length; i++) players[i] = rnd.nextDouble() * 256.0 - 128.0;
        for (int i = 0; i < entities.length; i++) entities[i] = rnd.nextDouble() * 256.0 - 128.0;

        // Parity pass.
        int words = (PLAYERS + 63) / 64;
        long[] state = new long[ENTITIES * words];
        int[] out = new int[2 * ENTITIES * PLAYERS];
        List<HashSet<Integer>> javaSets = newSets();
        long mismatches = 0, deltas = 0;
        double sink0;
        Random walk = new Random(77L);
        for (int t = 0; t < TICKS; t++) {
            moveAll(players, walk);
            List<long[]> java = javaStep(players, entities, javaSets);
            int n = NativeTracker.step(players, entities, RADIUS2, state, out);
            if (n < 0) { System.out.println("VERDICT INVALID: native code " + n); System.exit(3); }
            if (n != java.size()) { mismatches++; }
            else {
                for (int k = 0; k < n; k++) {
                    long e = out[2 * k];
                    long pl = out[2 * k + 1] >> 1;
                    long tr = out[2 * k + 1] & 1;
                    long[] j = java.get(k);
                    if (j[0] != e || j[1] != pl || j[2] != tr) { mismatches++; break; }
                }
            }
            deltas += n;
        }
        System.out.println("PARITY ticks=" + TICKS + " pairs=" + (PLAYERS * ENTITIES)
                + " deltas=" + deltas + " mismatches=" + mismatches);

        // JIT warm-up for every variant, untimed. Without this the first timed
        // variant pays compilation and the ratio depends on run order.
        {
            List<HashSet<Integer>> w1 = newSets(), w2 = newSets();
            long[] wstate = new long[ENTITIES * words];
            Random wr = new Random(5L);
            double wsink = 0;
            for (int r = 0; r < 40; r++) {
                moveAll(players, wr); wsink += javaStepCount(players, entities, w1);
                moveAll(players, wr); wsink += javaStep(players, entities, w2).size();
                moveAll(players, wr); wsink += NativeTracker.step(players, entities, RADIUS2, wstate, out);
            }
            sink0 = wsink;
        }
        // Timing pass, alternating blocks so drift affects both.
        long javaNs = 0, rustNs = 0, javaTicks = 0, rustTicks = 0;
        long[] state2 = new long[ENTITIES * words];
        List<HashSet<Integer>> sets2 = newSets();
        Random walk2 = new Random(99L);
        double sink = 0;
        for (int r = 0; r < ROUNDS; r++) {
            long s = System.nanoTime();
            for (int t = 0; t < BLOCK; t++) { moveAll(players, walk2); sink += javaStepCount(players, entities, sets2); }
            javaNs += System.nanoTime() - s; javaTicks += BLOCK;
            s = System.nanoTime();
            for (int t = 0; t < BLOCK; t++) { moveAll(players, walk2); sink += NativeTracker.step(players, entities, RADIUS2, state2, out); }
            rustNs += System.nanoTime() - s; rustTicks += BLOCK;
        }
        double jNs = (double) javaNs / javaTicks, rNs = (double) rustNs / rustTicks;
        System.out.printf("TIMING java_noalloc_ns_per_tick=%.0f rust_ns_per_tick=%.0f ratio_java_over_rust=%.3f (sink=%.0f)%n",
                jNs, rNs, jNs / rNs, sink);
        // Second Java control: the list-building variant the parity pass used.
        long listNs = 0; long listTicks = 0;
        List<HashSet<Integer>> sets3 = newSets();
        Random walk3 = new Random(123L);
        for (int r = 0; r < ROUNDS; r++) {
            long s = System.nanoTime();
            for (int t = 0; t < BLOCK; t++) { moveAll(players, walk3); sink += javaStep(players, entities, sets3).size(); }
            listNs += System.nanoTime() - s; listTicks += BLOCK;
        }
        System.out.printf("TIMING java_list_ns_per_tick=%.0f ratio_java_list_over_rust=%.3f%n",
                (double) listNs / listTicks, ((double) listNs / listTicks) / rNs);
        String verdict = mismatches == 0 ? "PARITY OK" : "PARITY FAILED";
        System.out.println("VERDICT " + verdict + "; speed is a same-function microbenchmark, not a server result");
        System.exit(mismatches == 0 ? 0 : 4);
    }

    static List<HashSet<Integer>> newSets() {
        List<HashSet<Integer>> l = new ArrayList<>(ENTITIES);
        for (int i = 0; i < ENTITIES; i++) l.add(new HashSet<>());
        return l;
    }

    /** Server-shaped baseline: boxed set probe per pair, same order as the kernel. */
    /** Same probes and order as javaStep, no list and no per-delta arrays. Timing control. */
    static int javaStepCount(double[] players, double[] entities, List<HashSet<Integer>> sets) {
        int n = 0;
        for (int e = 0; e < ENTITIES; e++) {
            double ex = entities[2 * e], ez = entities[2 * e + 1];
            HashSet<Integer> set = sets.get(e);
            for (int p = 0; p < PLAYERS; p++) {
                double dx = players[2 * p] - ex, dz = players[2 * p + 1] - ez;
                boolean inside = dx * dx + dz * dz <= RADIUS2;
                boolean was = set.contains(p);
                if (inside != was) {
                    if (inside) set.add(p); else set.remove(p);
                    n++;
                }
            }
        }
        return n;
    }

    static List<long[]> javaStep(double[] players, double[] entities, List<HashSet<Integer>> sets) {
        List<long[]> d = new ArrayList<>();
        for (int e = 0; e < ENTITIES; e++) {
            double ex = entities[2 * e], ez = entities[2 * e + 1];
            HashSet<Integer> set = sets.get(e);
            for (int p = 0; p < PLAYERS; p++) {
                double dx = players[2 * p] - ex, dz = players[2 * p + 1] - ez;
                boolean inside = dx * dx + dz * dz <= RADIUS2;
                boolean was = set.contains(p);
                if (inside != was) {
                    if (inside) set.add(p); else set.remove(p);
                    d.add(new long[] { e, p, inside ? 1 : 0 });
                }
            }
        }
        return d;
    }

    static void moveAll(double[] players, Random r) {
        for (int i = 0; i < players.length; i++) players[i] += r.nextDouble() * 2.0 - 1.0;
    }
}
