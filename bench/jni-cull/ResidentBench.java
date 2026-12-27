import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Random;

import static java.lang.foreign.ValueLayout.*;

// Fair per-tick test: the producer writes fresh inputs every tick in BOTH arms.
// java-heap: producer writes heap arrays, then Java loop.
// rust-resident: producer writes straight into native segments (no later copy), then one FFI call.
public final class ResidentBench {
    public static void main(String[] args) throws Throwable {
        int n = Integer.parseInt(args.length > 0 ? args[0] : "100000");
        int reps = Integer.parseInt(args.length > 1 ? args[1] : "25");
        String lib = args.length > 2 ? args[2] : "rust/target/release/libcull_rs.so";
        Random r = new Random(11);
        double[] table = new double[4096];
        for (int i = 0; i < 4096; i++) table[i] = r.nextDouble() * 2 - 1;
        double[] d = new double[n], s = new double[n], c = new double[n];
        int[] idx = new int[n];
        byte[] hout = new byte[n];

        Arena arena = Arena.ofConfined();
        MemorySegment nd = arena.allocate((long) n * 8, 8), ns = arena.allocate((long) n * 8, 8), nc = arena.allocate((long) n * 8, 8);
        MemorySegment ni = arena.allocate((long) n * 4, 4), nt = arena.allocate(4096L * 8, 8), no = arena.allocate(n, 8);
        MemorySegment.copy(table, 0, nt, JAVA_DOUBLE, 0, 4096);
        SymbolLookup sl = SymbolLookup.libraryLookup(Path.of(lib), arena);
        MethodHandle h = Linker.nativeLinker().downcallHandle(sl.find("cull_heavy").orElseThrow(),
                FunctionDescriptor.ofVoid(ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE));

        long seed = 1;
        long sinkA = 0, sinkB = 0;
        for (int w = 0; w < 5; w++) { seed = tickHeap(seed, d, s, c, idx, table, hout); sinkA += seed; seed = tickNative(seed, h, nd, ns, nc, ni, nt, no, n); sinkB += seed; }
        double[] tj = new double[reps], tr = new double[reps];
        long ka = 0, kb = 0;
        for (int k = 0; k < reps; k++) {
            long t0 = System.nanoTime(); tickHeap(seed, d, s, c, idx, table, hout); ka = sumHeap(hout, n); tj[k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); tickNative(seed, h, nd, ns, nc, ni, nt, no, n); kb = sumNative(no, n); tr[k] = (System.nanoTime() - t0) / (double) n;
            seed = seed * 31 + k + 1;
        }
        Arrays.sort(tj); Arrays.sort(tr);
        System.out.printf("RESIDENT n=%d reps=%d java-heap median %.3f ns/entity; rust-resident median %.3f ns/entity; sums %d %d equal=%b%n",
                n, reps, tj[reps / 2], tr[reps / 2], ka, kb, ka == kb);
    }

    // Producer writes fresh values each tick (same arithmetic both arms, using a cheap LCG).
    static long tickHeap(long seed, double[] d, double[] s, double[] c, int[] idx, double[] table, byte[] out) {
        long x = seed; int n = d.length;
        for (int i = 0; i < n; i++) {
            x = x * 6364136223846793005L + 1442695040888963407L;
            d[i] = ((x >>> 11) & 0xFFFFF) / (double) 0xFFFFF * 64;
            s[i] = ((x >>> 31) & 0xFFFFF) / (double) 0xFFFFF * 0.2;
            c[i] = ((x >>> 7) & 0xFFFFF) / (double) 0xFFFFF * 2 - 1;
            idx[i] = (int) (x >>> 40);
        }
        for (int i = 0; i < n; i++) {
            double xx = d[i] * table[idx[i] & 4095];
            byte v;
            if (xx > 32 && s[i] < 0.08) v = (byte) (c[i] < 0.2 ? 1 : 2);
            else if (xx < -32) v = 3;
            else v = 0;
            out[i] = v;
        }
        return x;
    }

    static long tickNative(long seed, MethodHandle h, MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment idx, MemorySegment table, MemorySegment out, int n) throws Throwable {
        long x = seed;
        for (int i = 0; i < n; i++) {
            x = x * 6364136223846793005L + 1442695040888963407L;
            d.setAtIndex(JAVA_DOUBLE, i, ((x >>> 11) & 0xFFFFF) / (double) 0xFFFFF * 64);
            s.setAtIndex(JAVA_DOUBLE, i, ((x >>> 31) & 0xFFFFF) / (double) 0xFFFFF * 0.2);
            c.setAtIndex(JAVA_DOUBLE, i, ((x >>> 7) & 0xFFFFF) / (double) 0xFFFFF * 2 - 1);
            idx.setAtIndex(JAVA_INT, i, (int) (x >>> 40));
        }
        h.invokeExact(d, s, c, idx, table, out, (long) n, 32.0, 0.08, 0.2);
        return x;
    }

    static long sumHeap(byte[] out, int n) { long k = 0; for (int i = 0; i < n; i++) k += out[i]; return k; }
    static long sumNative(MemorySegment out, int n) { long k = 0; for (int i = 0; i < n; i++) k += out.get(JAVA_BYTE, i); return k; }
}
