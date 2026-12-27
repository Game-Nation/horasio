import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Random;

import static java.lang.foreign.ValueLayout.*;

// Heavier kernel: indexed table lookup + branches. Same four arms as Bench.java.
public final class HeavyBench {
    static final double MAXD = 32.0, SPD = 0.08, COS = 0.2;

    public static void main(String[] args) throws Throwable {
        int n = Integer.parseInt(args.length > 0 ? args[0] : "100000");
        int reps = Integer.parseInt(args.length > 1 ? args[1] : "15");
        String lib = args.length > 2 ? args[2] : "rust/target/release/libcull_rs.so";

        Random r = new Random(7);
        double[] d = new double[n], s = new double[n], c = new double[n], table = new double[4096];
        int[] idx = new int[n];
        for (int i = 0; i < n; i++) { d[i] = r.nextDouble() * 64; s[i] = r.nextDouble() * 0.2; c[i] = r.nextDouble() * 2 - 1; idx[i] = r.nextInt(); }
        for (int i = 0; i < 4096; i++) table[i] = r.nextDouble() * 2 - 1;

        Arena arena = Arena.ofConfined();
        MemorySegment nd = arena.allocate((long) n * 8, 8), ns = arena.allocate((long) n * 8, 8), nc = arena.allocate((long) n * 8, 8);
        MemorySegment ni = arena.allocate((long) n * 4, 4), nt = arena.allocate(4096L * 8, 8), no = arena.allocate(n, 8);
        MemorySegment.copy(d, 0, nd, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(s, 0, ns, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(c, 0, nc, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(idx, 0, ni, JAVA_INT, 0, n);
        MemorySegment.copy(table, 0, nt, JAVA_DOUBLE, 0, 4096);

        Linker linker = Linker.nativeLinker();
        SymbolLookup sl = SymbolLookup.libraryLookup(Path.of(lib), arena);
        MethodHandle heavy = linker.downcallHandle(sl.find("cull_heavy").orElseThrow(),
                FunctionDescriptor.ofVoid(ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE));

        byte[] heapOut = new byte[n];
        long sink = 0;
        for (int w = 0; w < 5; w++) {
            sink += javaHeap(d, s, c, idx, table, heapOut);
            sink += javaNative(nd, ns, nc, ni, nt, no, n);
            sink += rustNative(heavy, nd, ns, nc, ni, nt, no, n);
            sink += rustCopy(heavy, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n);
        }
        double[][] times = new double[4][reps];
        long[] checks = new long[4];
        String[] names = {"java-heap", "java-native", "rust-native", "rust-copy"};
        for (int k = 0; k < reps; k++) {
            long t0 = System.nanoTime(); checks[0] = javaHeap(d, s, c, idx, table, heapOut); times[0][k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); checks[1] = javaNative(nd, ns, nc, ni, nt, no, n); times[1][k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); checks[2] = rustNative(heavy, nd, ns, nc, ni, nt, no, n); times[2][k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); checks[3] = rustCopy(heavy, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n); times[3][k] = (System.nanoTime() - t0) / (double) n;
        }
        System.out.println("HEAVY n=" + n + " reps=" + reps + " (ns per entity, median)");
        for (int a = 0; a < 4; a++) {
            double[] t = times[a].clone(); Arrays.sort(t);
            System.out.printf("%-12s median %.3f ns/entity  checksum %d%n", names[a], t[reps / 2], checks[a]);
        }
        System.out.println("sink " + sink);
    }

    static long javaHeap(double[] d, double[] s, double[] c, int[] idx, double[] table, byte[] out) {
        long k = 0; int n = d.length;
        for (int i = 0; i < n; i++) {
            double x = d[i] * table[idx[i] & 4095];
            byte v;
            if (x > MAXD && s[i] < SPD) v = (byte) (c[i] < COS ? 1 : 2);
            else if (x < -MAXD) v = 3;
            else v = 0;
            out[i] = v; k += v;
        }
        return k;
    }

    static long javaNative(MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment idx, MemorySegment table, MemorySegment out, int n) {
        long k = 0;
        for (int i = 0; i < n; i++) {
            double x = d.getAtIndex(JAVA_DOUBLE, i) * table.getAtIndex(JAVA_DOUBLE, idx.getAtIndex(JAVA_INT, i) & 4095);
            byte v;
            if (x > MAXD && s.getAtIndex(JAVA_DOUBLE, i) < SPD) v = (byte) (c.getAtIndex(JAVA_DOUBLE, i) < COS ? 1 : 2);
            else if (x < -MAXD) v = 3;
            else v = 0;
            out.set(JAVA_BYTE, i, v); k += v;
        }
        return k;
    }

    static long rustNative(MethodHandle h, MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment idx, MemorySegment table, MemorySegment out, int n) throws Throwable {
        h.invokeExact(d, s, c, idx, table, out, (long) n, MAXD, SPD, COS);
        return sumBytes(out, n);
    }

    static long rustCopy(MethodHandle h, double[] d, double[] s, double[] c, int[] idx, double[] table, MemorySegment nd, MemorySegment ns, MemorySegment nc, MemorySegment ni, MemorySegment nt, MemorySegment out, int n) throws Throwable {
        MemorySegment.copy(d, 0, nd, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(s, 0, ns, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(c, 0, nc, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(idx, 0, ni, JAVA_INT, 0, n);
        MemorySegment.copy(table, 0, nt, JAVA_DOUBLE, 0, 4096);
        h.invokeExact(nd, ns, nc, ni, nt, out, (long) n, MAXD, SPD, COS);
        return sumBytes(out, n);
    }

    static long sumBytes(MemorySegment out, int n) {
        long k = 0;
        for (int i = 0; i < n; i++) k += out.get(JAVA_BYTE, i);
        return k;
    }
}
