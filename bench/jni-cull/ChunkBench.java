import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Random;

import static java.lang.foreign.ValueLayout.*;

// Same pipeline as PipelineBench, but the Rust arm works in chunks of CH entities,
// so the native buffers stay small (cache-hot) and copies are per chunk.
public final class ChunkBench {
    static final int CH = 16384;

    public static void main(String[] args) throws Throwable {
        int n = Integer.parseInt(args.length > 0 ? args[0] : "1000000");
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
        MemorySegment nd = arena.allocate((long) CH * 8, 8), ns = arena.allocate((long) CH * 8, 8), nc = arena.allocate((long) CH * 8, 8);
        MemorySegment ni = arena.allocate((long) CH * 4, 4), nt = arena.allocate(4096L * 8, 8), no = arena.allocate(CH, 8);
        MemorySegment.copy(table, 0, nt, JAVA_DOUBLE, 0, 4096);
        SymbolLookup sl = SymbolLookup.libraryLookup(Path.of(lib), arena);
        MethodHandle h = Linker.nativeLinker().downcallHandle(sl.find("cull_heavy").orElseThrow(),
                FunctionDescriptor.ofVoid(ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE));

        long sink = 0;
        for (int w = 0; w < 5; w++) {
            PipelineBench.snapshot(fd, fs, fc, fi, d, s, c, idx); sink += PipelineBench.javaTick(d, s, c, idx, table, hout, n);
            PipelineBench.snapshot(fd, fs, fc, fi, d, s, c, idx); sink += chunked(h, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n);
        }
        double[] tj = new double[reps], tr = new double[reps];
        long kj = 0, kr = 0;
        for (int k = 0; k < reps; k++) {
            long t0 = System.nanoTime(); PipelineBench.snapshot(fd, fs, fc, fi, d, s, c, idx); kj = PipelineBench.javaTick(d, s, c, idx, table, hout, n); tj[k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime(); PipelineBench.snapshot(fd, fs, fc, fi, d, s, c, idx); kr = chunked(h, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n); tr[k] = (System.nanoTime() - t0) / (double) n;
        }
        Arrays.sort(tj); Arrays.sort(tr);
        System.out.printf("CHUNK n=%d chunk=%d reps=%d java-tick median %.3f ns/entity; rust-chunk-tick median %.3f ns/entity; sums %d %d equal=%b; sink %d%n",
                n, CH, reps, tj[reps / 2], tr[reps / 2], kj, kr, kj == kr, sink);
    }

    static long chunked(MethodHandle h, double[] d, double[] s, double[] c, int[] idx, double[] table,
                        MemorySegment nd, MemorySegment ns, MemorySegment nc, MemorySegment ni, MemorySegment nt, MemorySegment no, int n) throws Throwable {
        long k = 0;
        for (int off = 0; off < n; off += CH) {
            int m = Math.min(CH, n - off);
            MemorySegment.copy(d, off, nd, JAVA_DOUBLE, 0, m);
            MemorySegment.copy(s, off, ns, JAVA_DOUBLE, 0, m);
            MemorySegment.copy(c, off, nc, JAVA_DOUBLE, 0, m);
            MemorySegment.copy(idx, off, ni, JAVA_INT, 0, m);
            h.invokeExact(nd, ns, nc, ni, nt, no, (long) m, 32.0, 0.08, 0.2);
            for (int i = 0; i < m; i++) k += no.get(JAVA_BYTE, i);
        }
        return k;
    }
}
