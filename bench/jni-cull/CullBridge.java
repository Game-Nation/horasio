import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;

import static java.lang.foreign.ValueLayout.*;

// Hook-shaped API a mixin would call: one batch call per tick over native buffers.
// If the Rust library is missing or fails to load, it falls back to the Java loop (same result).
public final class CullBridge {
    private final MethodHandle heavy;   // null when falling back
    private final Arena arena = Arena.ofAuto();
    private final int cap;
    private final MemorySegment d, s, c, idx, table, out;

    public CullBridge(String libPath, int capacity) {
        this.cap = capacity;
        this.d = arena.allocate((long) cap * 8, 8);
        this.s = arena.allocate((long) cap * 8, 8);
        this.c = arena.allocate((long) cap * 8, 8);
        this.idx = arena.allocate((long) cap * 4, 4);
        this.table = arena.allocate(4096L * 8, 8);
        this.out = arena.allocate(cap, 8);
        MethodHandle h = null;
        try {
            if (libPath != null && Files.exists(Path.of(libPath))) {
                SymbolLookup sl = SymbolLookup.libraryLookup(Path.of(libPath), arena);
                h = Linker.nativeLinker().downcallHandle(sl.find("cull_heavy").orElseThrow(),
                        FunctionDescriptor.ofVoid(ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE));
            }
        } catch (Throwable t) { h = null; }
        this.heavy = h;
    }

    public boolean usesNative() { return heavy != null; }

    // Fills out[0..n) with the same codes as HeavyBench.javaHeap. Returns the sum of codes.
    public long cull(double[] dj, double[] sj, double[] cj, int[] idxj, double[] tablej, double maxD, double spd, double cosT, int n) throws Throwable {
        MemorySegment.copy(dj, 0, d, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(sj, 0, s, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(cj, 0, c, JAVA_DOUBLE, 0, n);
        MemorySegment.copy(idxj, 0, idx, JAVA_INT, 0, n);
        MemorySegment.copy(tablej, 0, table, JAVA_DOUBLE, 0, 4096);
        long k = 0;
        if (heavy != null) {
            heavy.invokeExact(d, s, c, idx, table, out, (long) n, maxD, spd, cosT);
            for (int i = 0; i < n; i++) k += out.get(JAVA_BYTE, i);
        } else {
            for (int i = 0; i < n; i++) {
                double x = dj[i] * tablej[idxj[i] & 4095];
                int v;
                if (x > maxD && sj[i] < spd) v = cj[i] < cosT ? 1 : 2;
                else if (x < -maxD) v = 3;
                else v = 0;
                out.set(JAVA_BYTE, i, (byte) v); k += v;
            }
        }
        return k;
    }
}
