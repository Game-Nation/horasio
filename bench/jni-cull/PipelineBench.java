import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Random;

import static java.lang.foreign.ValueLayout.*;

// Full tick pipeline, arms INTERLEAVED in one JVM to cut run-to-run drift.
// Producer = cheap field snapshot (copy from a heap "entity field" array into fresh arrays), same in all arms.
// java: Java loop on heap arrays. rust-copy: copy into native + one FFI call + read result back.
public final class PipelineBench {
    public static void main(String[] args) throws Throwable {
        int n = Integer.parseInt(args.length > 0 ? args[0] : "100000");
        int reps = Integer.parseInt(args.length > 1 ? args[1] : "25");
        String lib = args.length > 2 ? args[2] : "rust/target/release/libcull_rs.so";
        Random r = new Random(3);
        double[] fd = new double[n], fs = new double[n], fc = new double[n], table = new double[4096];
        int[] fi = new int[n];
        for (int i = 0; i < n; i++) { fd[i] = r.nextDouble() * 64; fs[i] = r.nextDouble() * 0.2; fc[i] = r.nextDouble() * 2 - 1; fi[i] = r.nextInt(); }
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

        long sink = 0;
        for (int w = 0; w < 5; w++) {
            snapshot(fd, fs, fc, fi, d, s, c, idx); sink += javaTick(d, s, c, idx, table, hout, n);
            snapshot(fd, fs, fc, fi, d, s, c, idx); sink += rustTick(h, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n);
        }
        double[] tj = new double[reps], tr = new double[reps];
        long kj = 0, kr = 0;
        for (int k = 0; k < reps; k++) {
            long t0 = System.nanoTime(); snapshot(fd, fs, fc, fi, d, s, c, idx); kj = javaTick(d, s, c, idx, table, hout, n); tj[k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); snapshot(fd, fs, fc, fi, d, s, c, idx); kr = rustTick(h, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n); tr[k] = (System.nanoTime() - t0) / (double) n;
        }
        Arrays.sort(tj); Arrays.sort(tr);
        System.out.printf("PIPELINE n=%d reps=%d java-tick median %.3f ns/entity; rust-copy-tick median %.3f ns/entity; sums %d %d equal=%b; sink %d%n",
                n, reps, tj[reps / 2], tr[reps / 2], kj, kr, kj == kr, sink);
    }

    public static void snapshot(double[] fd, double[] fs, double[] fc, int[] fi, double[] d, double[] s, double[] c, int[] idx) {
        System.arraycopy(fd, 0, d, 0, fd.length);
        System.arraycopy(fs, 0, s, 0, fs.length);
        System.arraycopy(fc, 0, c, 0, fc.length);
        System.arraycopy(fi, 0, idx, 0, fi.length);
    }

    public static long javaTick(double[] d, double[] s, double[] c, int[] idx, double[] table, byte[] out, int n) {
        long k = 0;
        for (int i = 0; i < n; i++) {
            double x = d[i] * table[idx[i] & 4095];
            byte v;
            if (x > 32 && s[i] < 0.08) v = (byte) (c[i] < 0.2 ? 1 : 2);
            else if (x < -32) v = 3;
            else v = 0;
            out[i] = v; k += v;
        }
        return k;
    }

    static long rustTick(MethodHandle h, double[] d, double[] s, double[] c, int[] idx, double[] table,
                         MemorySegment nd, MemorySegment ns, MemorySegment nc, MemorySegment ni, MemorySegment nt, MemorySegment no, int n) throws Throwable {
        MemorySegment.copy(d, 0, nd, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(s, 0, ns, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(c, 0, nc, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(idx, 0, ni, JAVA_INT, 0, n);
        h.invokeExact(nd, ns, nc, ni, nt, no, (long) n, 32.0, 0.08, 0.2);
        long k = 0;
        for (int i = 0; i < n; i++) k += no.get(JAVA_BYTE, i);
        return k;
    }
}
