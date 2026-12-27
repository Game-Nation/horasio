import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Random;

import static java.lang.foreign.ValueLayout.*;

// Compute-dense kernel, 32 dependent sqrt steps per entity. Java arrays vs Rust resident native (FFI once per call).
// Timer covers the kernel only; data staged outside the timer. C2 (-XX:-TieredCompilation) recommended.
public final class ComputeBench {
    static long javaKernel(double[] d, double[] s, double[] c, byte[] out, int n, double maxV) {
        return javaRange(d, s, c, out, 0, n, maxV);
    }

    static long javaRange(double[] d, double[] s, double[] c, byte[] out, int from, int to, double maxV) {
        long k = 0;
        for (int i = from; i < to; i++) {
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
        if (args.length > 5) CHUNK = Integer.parseInt(args[5]);
        if (args.length > 6) PAD = Integer.parseInt(args[6]);
        if (args.length > 7) ALIGN = Long.parseLong(args[7]);
        Random r = new Random(5);
        double[] d = new double[n], s = new double[n], c = new double[n];
        for (int i = 0; i < n; i++) { d[i] = r.nextDouble() * 4; s[i] = r.nextDouble(); c[i] = r.nextDouble() * 2 - 1; }
        byte[] hout = new byte[n];
        Arena arena = Arena.ofConfined();
        MemorySegment nd = arena.allocate((long) n * 8, 8), ns = arena.allocate((long) n * 8, 8), nc = arena.allocate((long) n * 8, 8), no = arena.allocate(n, 8);
        MemorySegment.copy(d, 0, nd, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(s, 0, ns, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(c, 0, nc, JAVA_DOUBLE, 0, n);
        if (mode.equals("rustchunkalloc") || mode.equals("ffionly") || mode.equals("rustkns")) {
            int chunks = (n + CHUNK - 1) / CHUNK;
            ad = new MemorySegment[chunks]; asx = new MemorySegment[chunks]; ac = new MemorySegment[chunks]; ao = new MemorySegment[chunks];
            for (int k = 0; k < chunks; k++) {
                int from = k * CHUNK, len = Math.min(CHUNK, n - from);
                ad[k] = arena.allocate((long) len * 8, ALIGN); asx[k] = arena.allocate((long) len * 8, ALIGN);
                ac[k] = arena.allocate((long) len * 8, ALIGN); ao[k] = arena.allocate(len, ALIGN);
                MemorySegment.copy(d, from, ad[k], JAVA_DOUBLE, 0, len);
                MemorySegment.copy(s, from, asx[k], JAVA_DOUBLE, 0, len);
                MemorySegment.copy(c, from, ac[k], JAVA_DOUBLE, 0, len);
            }
        }
        if (mode.equals("rustchunkpad")) {
            int chunks = (n + CHUNK - 1) / CHUNK;
            long stride = CHUNK + PAD;
            pd = arena.allocate(chunks * stride * 8, 64); ps = arena.allocate(chunks * stride * 8, 64);
            pc = arena.allocate(chunks * stride * 8, 64); po = arena.allocate(chunks * stride, 64);
            for (int k = 0; k < chunks; k++) {
                int from = k * CHUNK, len = Math.min(CHUNK, n - from);
                long off = k * stride;
                MemorySegment.copy(d, from, pd, JAVA_DOUBLE, off * 8, len);
                MemorySegment.copy(s, from, ps, JAVA_DOUBLE, off * 8, len);
                MemorySegment.copy(c, from, pc, JAVA_DOUBLE, off * 8, len);
            }
        }
        HT = Linker.nativeLinker().downcallHandle(
                SymbolLookup.libraryLookup(Path.of(lib), arena).find("cull_math_timed").orElseThrow(),
                FunctionDescriptor.of(JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_DOUBLE));
        MethodHandle h = Linker.nativeLinker().downcallHandle(
                SymbolLookup.libraryLookup(Path.of(lib), arena).find("cull_math").orElseThrow(),
                FunctionDescriptor.ofVoid(ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_DOUBLE));
        long sink = 0;
        for (int w = 0; w < warm; w++) {
            sink += run(mode, d, s, c, hout, h, nd, ns, nc, no, n, 0.6);
        }
        double[] t = new double[reps];
        long k = 0;
        for (int q = 0; q < reps; q++) {
            long t0 = System.nanoTime();
            k = run(mode, d, s, c, hout, h, nd, ns, nc, no, n, 0.6);
            t[q] = (System.nanoTime() - t0) / (double) n;
            if (mode.equals("rustkns")) t[q] = KNS / (double) n;
        }
        if (mode.equals("ffionly")) {
            k = 0;
            for (int q = 0; q < ao.length; q++) {
                int len = Math.min(CHUNK, n - q * CHUNK);
                for (int i = 0; i < len; i++) k += ao[q].get(JAVA_BYTE, i);
            }
        }
        java.util.Arrays.sort(t);
        System.out.printf("COMPUTE mode=%s chunk=%d pad=%d align=%d n=%d reps=%d median %.3f ns/entity; sum %d; sink %d%n", mode, CHUNK, PAD, ALIGN, n, reps, t[reps / 2], k, sink);
    }

    static int CHUNK = 16384;
    static int PAD = 0;
    static long ALIGN = 64;
    static MethodHandle HT;
    static long KNS;
    static MemorySegment pd, ps, pc, po;
    static MemorySegment[] ad, asx, ac, ao;

    // "java"/"rust": one call over all n. "javachunk"/"rustchunk": same work split into 16k blocks (cache test).
    static long run(String mode, double[] d, double[] s, double[] c, byte[] hout, MethodHandle h,
                    MemorySegment nd, MemorySegment ns, MemorySegment nc, MemorySegment no, int n, double maxV) throws Throwable {
        switch (mode) {
            case "java": return javaKernel(d, s, c, hout, n, maxV);
            case "rust": return rustKernel(h, nd, ns, nc, no, n, maxV);
            case "javachunk": {
                long k = 0;
                for (int from = 0; from < n; from += CHUNK) k += javaRange(d, s, c, hout, from, Math.min(n, from + CHUNK), maxV);
                return k;
            }
            case "rustchunk": {
                long k = 0;
                for (int from = 0; from < n; from += CHUNK) {
                    int len = Math.min(CHUNK, n - from);
                    h.invokeExact(nd.asSlice((long) from * 8, (long) len * 8), ns.asSlice((long) from * 8, (long) len * 8),
                                  nc.asSlice((long) from * 8, (long) len * 8), no.asSlice(from, len), (long) len, maxV);
                }
                for (int i = 0; i < n; i++) k += no.get(JAVA_BYTE, i);
                return k;
            }
            case "rustchunkpad": {
                long k = 0;
                long stride = CHUNK + PAD;
                int chunks = (n + CHUNK - 1) / CHUNK;
                for (int q = 0; q < chunks; q++) {
                    int len = Math.min(CHUNK, n - q * CHUNK);
                    long off = q * stride;
                    h.invokeExact(pd.asSlice(off * 8, (long) len * 8), ps.asSlice(off * 8, (long) len * 8),
                                  pc.asSlice(off * 8, (long) len * 8), po.asSlice(off, len), (long) len, maxV);
                }
                for (int q = 0; q < chunks; q++) {
                    int len = Math.min(CHUNK, n - q * CHUNK);
                    long off = q * stride;
                    for (int i = 0; i < len; i++) k += po.get(JAVA_BYTE, off + i);
                }
                return k;
            }
            case "rustchunkalloc": {
                long k = 0;
                for (int q = 0; q < ad.length; q++) {
                    int len = Math.min(CHUNK, n - q * CHUNK);
                    h.invokeExact(ad[q], asx[q], ac[q], ao[q], (long) len, maxV);
                }
                for (int q = 0; q < ao.length; q++) {
                    int len = Math.min(CHUNK, n - q * CHUNK);
                    for (int i = 0; i < len; i++) k += ao[q].get(JAVA_BYTE, i);
                }
                return k;
            }
            case "rustkns": {
                // Kernel-only nanoseconds reported by Rust (Instant inside the native call). Sum over chunks.
                long tot = 0;
                for (int q = 0; q < ad.length; q++) {
                    int len = Math.min(CHUNK, n - q * CHUNK);
                    tot += (long) HT.invokeExact(ad[q], asx[q], ac[q], ao[q], (long) len, maxV);
                }
                KNS = tot;
                long k = 0;
                for (int q = 0; q < ao.length; q++) {
                    int len = Math.min(CHUNK, n - q * CHUNK);
                    for (int i = 0; i < len; i++) k += ao[q].get(JAVA_BYTE, i);
                }
                return k;
            }
            case "ffionly": {
                // FFI calls only inside the timer; the checksum sum is computed outside the timer by the caller.
                for (int q = 0; q < ad.length; q++) {
                    int len = Math.min(CHUNK, n - q * CHUNK);
                    h.invokeExact(ad[q], asx[q], ac[q], ao[q], (long) len, maxV);
                }
                return 0;
            }
            default: throw new IllegalArgumentException(mode);
        }
    }

    static long rustKernel(MethodHandle h, MemorySegment d, MemorySegment s, MemorySegment c, MemorySegment out, int n, double maxV) throws Throwable {
        h.invokeExact(d, s, c, out, (long) n, maxV);
        long k = 0;
        for (int i = 0; i < n; i++) k += out.get(JAVA_BYTE, i);
        return k;
    }
}
