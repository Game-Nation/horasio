import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Random;

import static java.lang.foreign.ValueLayout.*;

// Same input, same JVM, three arms. Java 22 FFM (final, no preview flags).
// Arms: java-heap (double[] loop), java-native (loop over native segment),
// rust-native (one FFI call per batch, data already native), rust-copy (copy heap arrays into native, then one FFI call).
public final class Bench {
    static final double MAXD = 32.0, SPD = 0.08, COS = 0.2;

    public static void main(String[] args) throws Throwable {
        int n = Integer.parseInt(args.length > 0 ? args[0] : "100000");
        int reps = Integer.parseInt(args.length > 1 ? args[1] : "7");
        String lib = args.length > 2 ? args[2] : "bench/jni-cull/rust/target/release/libcull_rs.so";

        Random r = new Random(42);
        double[] d = new double[n], s = new double[n], c = new double[n];
        for (int i = 0; i < n; i++) {
            d[i] = r.nextDouble() * 64; s[i] = r.nextDouble() * 0.2; c[i] = r.nextDouble() * 2 - 1;
        }

        Arena arena = Arena.ofConfined();
        MemorySegment nd = arena.allocateArray(JAVA_DOUBLE, n);
        MemorySegment ns = arena.allocateArray(JAVA_DOUBLE, n);
        MemorySegment nc = arena.allocateArray(JAVA_DOUBLE, n);
        MemorySegment no = arena.allocateArray(JAVA_BYTE, n);
        MemorySegment.copy(d, 0, nd, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(s, 0, ns, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(c, 0, nc, JAVA_DOUBLE, 0, n);

        Linker linker = Linker.nativeLinker();
        SymbolLookup sl = SymbolLookup.libraryLookup(Path.of(lib), arena);
        MethodHandle cull = linker.downcallHandle(sl.find("cull_batch").orElseThrow(),
                FunctionDescriptor.ofVoid(ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE));

        boolean[] heapOut = new boolean[n];
        long sink = 0;
        // Warm up each arm.
        for (int w = 0; w < 3; w++) { sink += javaHeap(d, s, c, heapOut); sink += javaNative(nd, ns, nc, no, n); sink += rustNative(cull, nd, ns, nc, no, n); sink += rustCopy(cull, d, s, c, nd, ns, nc, no, n); }

        double[][] times = new double[4][reps];
        long[] checks = new long[4];
        String[] names = {"java-heap", "java-native", "rust-native", "rust-copy"};
        for (int k = 0; k < reps; k++) {
            long t0 = System.nanoTime(); checks[0] = javaHeap(d, s, c, heapOut); times[0][k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); checks[1] = javaNative(nd, ns, nc, no, n); times[1][k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); checks[2] = rustNative(cull, nd, ns, nc, no, n); times[2][k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); checks[3] = rustCopy(cull, d, s, c, nd, ns, nc, no, n); times[3][k] = (System.nanoTime() - t0) / (double) n;
        }
        System.out.println("n=" + n + " reps=" + reps + " (ns per entity, median)");
        for (int a = 0; a < 4; a++) {
            double[] t = times[a].clone(); Arrays.sort(t);
            System.out.printf("%-12s median %.3f ns/entity  checksum %d%n", names[a], t[reps / 2], checks[a]);
        }
        System.out.println("sink " + sink);
    }

    static long javaHeap(double[] d, double[] s, double[] c, boolean[] out) {
        long k = 0; int n = d.length;
        for (int i = 0; i < n; i++) { boolean v = d[i] > MAXD && s[i] < SPD && c[i] < COS; out[i] = v; if (v) k++; }
        return k;
    }

    static long javaNative(MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment out, int n) {
        long k = 0;
        for (int i = 0; i < n; i++) {
            boolean v = d.getAtIndex(JAVA_DOUBLE, i) > MAXD && s.getAtIndex(JAVA_DOUBLE, i) < SPD && c.getAtIndex(JAVA_DOUBLE, i) < COS;
            out.set(JAVA_BYTE, i, (byte) (v ? 1 : 0)); if (v) k++;
        }
        return k;
    }

    static long rustNative(MethodHandle cull, MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment out, int n) throws Throwable {
        cull.invokeExact(d, s, c, out, (long) n, MAXD, SPD, COS);
        return countBytes(out, n);
    }

    static long rustCopy(MethodHandle cull, double[] d, double[] s, double[] c, MemorySegment nd, MemorySegment ns, MemorySegment nc, MemorySegment out, int n) throws Throwable {
        MemorySegment.copy(d, 0, nd, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(s, 0, ns, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(c, 0, nc, JAVA_DOUBLE, 0, n);
        cull.invokeExact(nd, ns, nc, out, (long) n, MAXD, SPD, COS);
        return countBytes(out, n);
    }

    static long countBytes(MemorySegment out, int n) {
        long k = 0;
        for (int i = 0; i < n; i++) k += out.get(JAVA_BYTE, i);
        return k;
    }
}
