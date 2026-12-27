import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Random;

import static java.lang.foreign.ValueLayout.*;

// Compute-dense kernel, 32 dependent sqrt steps per entity. Java arrays vs Rust resident native (FFI once per call).
// Timer covers the kernel only; data staged outside the timer. C2 (-XX:-TieredCompilation) recommended.
public final class ComputeBench {
    static long javaKernel(double[] d, double[] s, double[] c, byte[] out, int n, double maxV) {
        long k = 0;
        for (int i = 0; i < n; i++) {
            double sc = s[i] * c[i];
            double x = d[i];
            double di = d[i] * 0.01;
            for (int j = 0; j < 32; j++) x = Math.sqrt(x * x + sc + 1.0) * 0.5 + di;
            byte v = (byte) (x > maxV ? 1 : 0);
            out[i] = v; k += v;
        }
        return k;
    }

    public static void main(String[] args) throws Throwable {
        int n = Integer.parseInt(args.length > 0 ? args[0] : "100000");
        int reps = Integer.parseInt(args.length > 1 ? args[1] : "25");
        String lib = args.length > 2 ? args[2] : "rust/target/release/libcull_rs.so";
        String mode = args.length > 3 ? args[3] : "java";
        int warm = args.length > 4 ? Integer.parseInt(args[4]) : 5;
        Random r = new Random(5);
        double[] d = new double[n], s = new double[n], c = new double[n];
        for (int i = 0; i < n; i++) { d[i] = r.nextDouble() * 4; s[i] = r.nextDouble(); c[i] = r.nextDouble() * 2 - 1; }
        byte[] hout = new byte[n];
        Arena arena = Arena.ofConfined();
        MemorySegment nd = arena.allocate((long) n * 8, 8), ns = arena.allocate((long) n * 8, 8), nc = arena.allocate((long) n * 8, 8), no = arena.allocate(n, 8);
        MemorySegment.copy(d, 0, nd, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(s, 0, ns, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(c, 0, nc, JAVA_DOUBLE, 0, n);
        MethodHandle h = Linker.nativeLinker().downcallHandle(
                SymbolLookup.libraryLookup(Path.of(lib), arena).find("cull_math").orElseThrow(),
                FunctionDescriptor.ofVoid(ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_DOUBLE));
        long sink = 0;
        for (int w = 0; w < warm; w++) {
            sink += mode.equals("java") ? javaKernel(d, s, c, hout, n, 1.0) : rustKernel(h, nd, ns, nc, no, n, 1.0);
        }
        double[] t = new double[reps];
        long k = 0;
        for (int q = 0; q < reps; q++) {
            long t0 = System.nanoTime();
            k = mode.equals("java") ? javaKernel(d, s, c, hout, n, 1.0) : rustKernel(h, nd, ns, nc, no, n, 1.0);
            t[q] = (System.nanoTime() - t0) / (double) n;
        }
        java.util.Arrays.sort(t);
        System.out.printf("COMPUTE mode=%s n=%d reps=%d median %.3f ns/entity; sum %d; sink %d%n", mode, n, reps, t[reps / 2], k, sink);
    }

    static long rustKernel(MethodHandle h, MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment out, int n, double maxV) throws Throwable {
        h.invokeExact(d, s, c, out, (long) n, maxV);
        long k = 0;
        for (int i = 0; i < n; i++) k += out.get(JAVA_BYTE, i);
        return k;
    }
}
