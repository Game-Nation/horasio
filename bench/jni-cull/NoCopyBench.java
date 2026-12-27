import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Random;

import static java.lang.foreign.ValueLayout.*;

// No bulk copy: the Rust arm writes each field straight into a native chunk buffer
// (per-element setAtIndex), then one FFI call per 16k chunk. The Java arm does arraycopy snapshot + loop.
public final class NoCopyBench {
    static final int CH = 16384;

    public static void main(String[] args) throws Throwable {
        int n = Integer.parseInt(args.length > 0 ? args[0] : "1000000");
        int reps = Integer.parseInt(args.length > 1 ? args[1] : "25");
        String lib = args.length > 2 ? args[2] : "rust/target/release/libcull_rs.so";
        int warm = args.length > 4 ? Integer.parseInt(args[4]) : 5;
        String mode = args.length > 3 ? args[3] : "both"; // "both" | "rust" | "java": one arm per JVM removes cross-arm JIT effects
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

        // resident: full-size native buffers, staged ONCE outside the timer
        MemorySegment rd = arena.allocate((long) n * 8, 8), rs = arena.allocate((long) n * 8, 8), rc = arena.allocate((long) n * 8, 8);
        MemorySegment ri = arena.allocate((long) n * 4, 4), ro = arena.allocate(n, 8);
        MemorySegment.copy(fd, 0, rd, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(fs, 0, rs, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(fc, 0, rc, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(fi, 0, ri, JAVA_INT, 0, n);
        long sink = 0;
        for (int w = 0; w < warm; w++) {
            if (mode.equals("java") || mode.equals("javak")) { PipelineBench.snapshot(fd, fs, fc, fi, d, s, c, idx); sink += PipelineBench.javaTick(d, s, c, idx, table, hout, n); }
            if (mode.equals("rustk")) { PipelineBench.snapshot(fd, fs, fc, fi, d, s, c, idx); sink += ChunkBench.chunked(h, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n); }
            if (mode.equals("rustbulk")) { PipelineBench.snapshot(fd, fs, fc, fi, d, s, c, idx); sink += ChunkBench.chunked(h, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n); }
            else if (!mode.equals("java") && !mode.equals("javak") && !mode.equals("rustk")) { sink += nocopy(h, fd, fs, fc, fi, table, nd, ns, nc, ni, nt, no, n); }
        }
        double[] tj = new double[reps], tr = new double[reps];
        long kj = 0, kr = 0;
        for (int k = 0; k < reps; k++) {
            long t0 = System.nanoTime();
            if (mode.equals("javak")) { kj = PipelineBench.javaTick(d, s, c, idx, table, hout, n); }
            else if (mode.equals("java")) { PipelineBench.snapshot(fd, fs, fc, fi, d, s, c, idx); kj = PipelineBench.javaTick(d, s, c, idx, table, hout, n); }
            tj[k] = (System.nanoTime() - t0) / (double) n;
            t0 = System.nanoTime();
            if (mode.equals("rustres")) { kr = resident(h, rd, rs, rc, ri, table, nt, ro, n); }
            else if (mode.equals("rustk")) { kr = ChunkBench.chunked(h, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n); }
            else if (mode.equals("rustbulk")) { PipelineBench.snapshot(fd, fs, fc, fi, d, s, c, idx); kr = ChunkBench.chunked(h, d, s, c, idx, table, nd, ns, nc, ni, nt, no, n); }
            else if (!mode.equals("java") && !mode.equals("javak") && !mode.equals("rustk") && !mode.equals("rustres")) { kr = nocopy(h, fd, fs, fc, fi, table, nd, ns, nc, ni, nt, no, n); }
            tr[k] = (System.nanoTime() - t0) / (double) n;
        }
        Arrays.sort(tj); Arrays.sort(tr);
        System.out.printf("NOCOPY-ISO mode=%s n=%d chunk=%d reps=%d java-tick median %.3f ns/entity; rust-nocopy-tick median %.3f ns/entity; sums %d %d; sink %d%n",
                mode, n, CH, reps, tj[reps / 2], tr[reps / 2], kj, kr, sink);
    }

    // resident: native inputs already filled; per chunk only the FFI call + sum (no copies inside the timer)
    static long resident(MethodHandle h, MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment idx, double[] table,
                         MemorySegment nt, MemorySegment out, int n) throws Throwable {
        long k = 0;
        for (int off = 0; off < n; off += CH) {
            int m = Math.min(CH, n - off);
            h.invokeExact(d.asSlice((long) off * 8), s.asSlice((long) off * 8), c.asSlice((long) off * 8), idx.asSlice((long) off * 4), nt, out.asSlice(off), (long) m, 32.0, 0.08, 0.2);
            for (int i = 0; i < m; i++) k += out.get(JAVA_BYTE, off + i);
        }
        return k;
    }

    static long nocopy(MethodHandle h, double[] fd, double[] fs, double[] fc, int[] fi, double[] table,
                       MemorySegment nd, MemorySegment ns, MemorySegment nc, MemorySegment ni, MemorySegment nt, MemorySegment no, int n) throws Throwable {
        long k = 0;
        for (int off = 0; off < n; off += CH) {
            int m = Math.min(CH, n - off);
            for (int i = 0; i < m; i++) {
                nd.setAtIndex(JAVA_DOUBLE, i, fd[off + i]);
                ns.setAtIndex(JAVA_DOUBLE, i, fs[off + i]);
                nc.setAtIndex(JAVA_DOUBLE, i, fc[off + i]);
                ni.setAtIndex(JAVA_INT, i, fi[off + i]);
            }
            h.invokeExact(nd, ns, nc, ni, nt, no, (long) m, 32.0, 0.08, 0.2);
            for (int i = 0; i < m; i++) k += no.get(JAVA_BYTE, i);
        }
        return k;
    }
}
