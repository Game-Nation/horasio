import java.lang.foreign.*;
import java.util.Arrays;

import static java.lang.foreign.ValueLayout.*;

// Producer cost alone (no kernel). Same LCG values in all arms.
// heap: write double[]/int[]. native-set: setAtIndex into native segments. native-bulk: fill heap temp, MemorySegment.copy.
public final class ProducerBench {
    public static void main(String[] args) {
        int n = Integer.parseInt(args.length > 0 ? args[0] : "100000");
        int reps = Integer.parseInt(args.length > 1 ? args[1] : "25");
        double[] d = new double[n], s = new double[n], c = new double[n];
        int[] idx = new int[n];
        Arena arena = Arena.ofConfined();
        MemorySegment nd = arena.allocate((long) n * 8, 8), ns = arena.allocate((long) n * 8, 8), nc = arena.allocate((long) n * 8, 8), ni = arena.allocate((long) n * 4, 4);
        long sink = 0;
        for (int w = 0; w < 5; w++) { sink += heap(7, d, s, c, idx); sink += nset(7, nd, ns, nc, ni, n); sink += nbulk(7, d, s, c, idx, nd, ns, nc, ni, n); }
        double[][] t = new double[3][reps];
        for (int k = 0; k < reps; k++) {
            long seed = 100 + k;
            long t0 = System.nanoTime(); sink += heap(seed, d, s, c, idx); t[0][k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); sink += nset(seed, nd, ns, nc, ni, n); t[1][k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); sink += nbulk(seed, d, s, c, idx, nd, ns, nc, ni, n); t[2][k] = (System.nanoTime() - t0) / (double) n;
        }
        String[] names = {"heap", "native-set", "native-bulk"};
        StringBuilder sb = new StringBuilder("PRODUCER n=" + n + " reps=" + reps + " ");
        for (int a = 0; a < 3; a++) { double[] x = t[a].clone(); Arrays.sort(x); sb.append(names[a]).append(" ").append(String.format("%.3f", x[reps / 2])).append("; "); }
        System.out.println(sb + "sink " + (sink != 0));
    }

    static long heap(long seed, double[] d, double[] s, double[] c, int[] idx) {
        long x = seed; int n = d.length;
        for (int i = 0; i < n; i++) {
            x = x * 6364136223846793005L + 1442695040888963407L;
            d[i] = ((x >>> 11) & 0xFFFFF) / (double) 0xFFFFF * 64;
            s[i] = ((x >>> 31) & 0xFFFFF) / (double) 0xFFFFF * 0.2;
            c[i] = ((x >>> 7) & 0xFFFFF) / (double) 0xFFFFF * 2 - 1;
            idx[i] = (int) (x >>> 40);
        }
        return x;
    }

    static long nset(long seed, MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment idx, int n) {
        long x = seed;
        for (int i = 0; i < n; i++) {
            x = x * 6364136223846793005L + 1442695040888963407L;
            d.setAtIndex(JAVA_DOUBLE, i, ((x >>> 11) & 0xFFFFF) / (double) 0xFFFFF * 64);
            s.setAtIndex(JAVA_DOUBLE, i, ((x >>> 31) & 0xFFFFF) / (double) 0xFFFFF * 0.2);
            c.setAtIndex(JAVA_DOUBLE, i, ((x >>> 7) & 0xFFFFF) / (double) 0xFFFFF * 2 - 1);
            idx.setAtIndex(JAVA_INT, i, (int) (x >>> 40));
        }
        return x;
    }

    static long nbulk(long seed, double[] hd, double[] hs, double[] hc, int[] hi, MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment idx, int n) {
        long x = heap(seed, hd, hs, hc, hi);
        MemorySegment.copy(hd, 0, d, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(hs, 0, s, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(hc, 0, c, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(hi, 0, idx, JAVA_INT, 0, n);
        return x;
    }
}
