import java.util.Random;
import ro.oxihybrid.tracker.NativeTracker;

/**
 * Batched chunk-rule step: Java no-alloc reference vs Rust (JNI), same process,
 * same ticks, same data. The Java arm is a bitset control with the same state
 * layout as the Rust kernel, so it is the strongest Java baseline; the server's
 * real HashSet path is slower and is NOT measured here.
 *
 * Output (grep-able): PARITY ..., TIMING ..., VERDICT ... Synthetic only.
 */
public final class ChunkDeltaBench {
    static final int PLAYERS = 100, ENTITIES = 400, TICKS = 600, VIEW = 6, ROUNDS = 6;

    /** Same contract as chunkStep: returns delta count, out = [entity, player*2+tracked]... */
    static int javaChunkStep(double[] players, double[] ents, double[] pass, int[] ok,
                             int vd, long[] state, int[] out) {
        int np = players.length / 2, ne = ents.length / 2;
        int words = (np + 63) >>> 6;
        double vdRange = (vd - 1) * 16.0;
        int n = 0;
        for (int e = 0; e < ne; e++) {
            double ex = ents[2 * e], ez = ents[2 * e + 1];
            double range = Math.min(pass[e], vdRange);
            boolean entOk = ok[e] != 0;
            int rowBase = e * words;
            for (int p = 0; p < np; p++) {
                double dx = players[2 * p] - ex, dz = players[2 * p + 1] - ez;
                boolean inside = entOk && Math.abs(dx) <= range && Math.abs(dz) <= range;
                int w = rowBase + (p >>> 6);
                long bit = 1L << (p & 63);
                boolean was = (state[w] & bit) != 0;
                if (inside != was) {
                    if (inside) state[w] |= bit; else state[w] &= ~bit;
                    out[2 * n] = e;
                    out[2 * n + 1] = p * 2 + (inside ? 1 : 0);
                    n++;
                }
            }
        }
        return n;
    }

    /** Server-like cost model: one HashSet of tracked player ids per entity, boxed probes. Same deltas/order. */
    static int javaHashStep(double[] players, double[] ents, double[] pass, int[] ok, int vd,
                            java.util.HashSet<Integer>[] sets, int[] out) {
        int np = players.length / 2, ne = ents.length / 2;
        double vdRange = (vd - 1) * 16.0;
        int n = 0;
        for (int e = 0; e < ne; e++) {
            double ex = ents[2 * e], ez = ents[2 * e + 1];
            double range = Math.min(pass[e], vdRange);
            boolean entOk = ok[e] != 0;
            java.util.HashSet<Integer> set = sets[e];
            for (int p = 0; p < np; p++) {
                double dx = players[2 * p] - ex, dz = players[2 * p + 1] - ez;
                boolean inside = entOk && Math.abs(dx) <= range && Math.abs(dz) <= range;
                boolean was = set.contains(p);
                if (inside != was) {
                    if (inside) set.add(p); else set.remove(p);
                    out[2 * n] = e;
                    out[2 * n + 1] = p * 2 + (inside ? 1 : 0);
                    n++;
                }
            }
        }
        return n;
    }

    public static void main(String[] args) {
        String lib = System.getProperty("oxi.lib");
        if (lib == null) { System.out.println("VERDICT INVALID: -Doxi.lib not set"); System.exit(2); }
        System.load(lib);
        Random rnd = new Random(20261204L);
        double[] players = new double[2 * PLAYERS];
        double[] ents = new double[2 * ENTITIES];
        double[] pass = new double[ENTITIES];
        int[] ok = new int[ENTITIES];
        for (int i = 0; i < PLAYERS * 2; i++) players[i] = rnd.nextDouble() * 800 - 400;
        for (int e = 0; e < ENTITIES; e++) {
            ents[2 * e] = rnd.nextDouble() * 800 - 400;
            ents[2 * e + 1] = rnd.nextDouble() * 800 - 400;
            pass[e] = new double[]{64, 128, 256, 512}[rnd.nextInt(4)];
            ok[e] = rnd.nextInt(10) == 0 ? 0 : 1;
        }
        int words = (PLAYERS + 63) >>> 6;
        long[] jState = new long[ENTITIES * words];
        long[] rState = new long[ENTITIES * words];
        int[] jOut = new int[2 * ENTITIES * PLAYERS];
        int[] rOut = new int[2 * ENTITIES * PLAYERS];
        int[] hOut = new int[2 * ENTITIES * PLAYERS];
        @SuppressWarnings("unchecked")
        java.util.HashSet<Integer>[] hSets = new java.util.HashSet[ENTITIES];
        for (int e = 0; e < ENTITIES; e++) hSets[e] = new java.util.HashSet<>();
        long bestH = Long.MAX_VALUE, hashMismatch = 0;
        long mismatches = 0, deltas = 0;
        long bestJ = Long.MAX_VALUE, bestR = Long.MAX_VALUE;
        long sink = 0;
        for (int tick = 0; tick < TICKS + 2 * ROUNDS; tick++) {
            for (int p = 0; p < PLAYERS; p++) {
                players[2 * p] += rnd.nextDouble() * 6 - 3;
                players[2 * p + 1] += rnd.nextDouble() * 6 - 3;
            }
            long th0 = System.nanoTime();
            int nh = javaHashStep(players, ents, pass, ok, VIEW, hSets, hOut);
            long th1 = System.nanoTime();
            long t0 = System.nanoTime();
            int nj = javaChunkStep(players, ents, pass, ok, VIEW, jState, jOut);
            long t1 = System.nanoTime();
            int nr = NativeTracker.chunkStep(players, ents, pass, ok, VIEW, rState, rOut);
            long t2 = System.nanoTime();
            if (nh != nj) hashMismatch++;
            for (int k = 0; k < Math.min(nh, nj); k++) {
                if (hOut[2 * k] != jOut[2 * k] || hOut[2 * k + 1] != jOut[2 * k + 1]) hashMismatch++;
            }
            if (nr < 0) { System.out.println("VERDICT INVALID: rust rc " + nr); System.exit(3); }
            if (nj != nr) mismatches++;
            for (int k = 0; k < Math.min(nj, nr); k++) {
                if (jOut[2 * k] != rOut[2 * k] || jOut[2 * k + 1] != rOut[2 * k + 1]) mismatches++;
            }
            deltas += nj;
            sink += nj + nr;
            if (tick >= 2 * ROUNDS) {
                bestJ = Math.min(bestJ, t1 - t0);
                bestR = Math.min(bestR, t2 - t1);
                bestH = Math.min(bestH, th1 - th0);
            }
        }
        System.out.println("PARITY ticks=" + TICKS + " pairs=" + (long) PLAYERS * ENTITIES
                + " deltas=" + deltas + " mismatches=" + mismatches);
        System.out.println("HASHSET hash_mismatches=" + hashMismatch + " java_hashset_ns_per_tick=" + bestH
                + " ratio_hashset_over_rust=" + String.format("%.3f", bestH / (double) bestR));
        System.out.println("TIMING java_ns_per_tick=" + bestJ + " rust_jni_ns_per_tick=" + bestR
                + " ratio_java_over_rust=" + String.format("%.3f", bestJ / (double) bestR) + " sink=" + sink);
        System.out.println(mismatches == 0
                ? "VERDICT PARITY OK; synthetic microbenchmark, not a server result"
                : "VERDICT PARITY FAIL");
    }
}
