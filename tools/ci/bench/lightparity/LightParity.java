// Synthetic block-light propagation, bucketed BFS by level. Same generator, same
// algorithm and same checksum as native/light-bench/src/main.rs.
// Measures the algorithm only. It is NOT vanilla parity.
public class LightParity {
    static final int DX = 16, DY = 16, DZ = 64, N = DX * DY * DZ;
    static final long ITERS = 200;

    static long s;

    static long next() {
        s = s * 6364136223846793005L + 1442695040888963407L;
        return s >>> 33;
    }

    static int[] nb = new int[6];

    static int neighbours(int idx) {
        int x = idx % DX, y = (idx / DX) % DY, z = idx / (DX * DY);
        int k = 0;
        if (x > 0) nb[k++] = idx - 1;
        if (x + 1 < DX) nb[k++] = idx + 1;
        if (y > 0) nb[k++] = idx - DX;
        if (y + 1 < DY) nb[k++] = idx + DX;
        if (z > 0) nb[k++] = idx - DX * DY;
        if (z + 1 < DZ) nb[k++] = idx + DX * DY;
        return k;
    }

    static final class IntList {
        int[] a = new int[1024];
        int n = 0;

        void push(int v) {
            if (n == a.length) a = java.util.Arrays.copyOf(a, n * 2);
            a[n++] = v;
        }
    }

    public static void main(String[] args) {
        long checksum = 0, lit = 0;
        long t0 = System.nanoTime();
        for (long it = 0; it < ITERS; it++) {
            s = it + 1;
            byte[] opaque = new byte[N], emit = new byte[N];
            for (int i = 0; i < N; i++) {
                long r = next();
                long r2 = next();
                opaque[i] = (byte) (r % 100 < 30 ? 1 : 0);
                if (opaque[i] == 0 && r2 % 100 < 2) emit[i] = (byte) (r2 % 16);
            }
            byte[] light = emit.clone();
            IntList[] buckets = new IntList[16];
            for (int l = 0; l < 16; l++) buckets[l] = new IntList();
            for (int i = 0; i < N; i++) if (light[i] > 0) buckets[light[i]].push(i);
            for (int l = 15; l >= 1; l--) {
                IntList b = buckets[l];
                while (b.n > 0) {
                    int idx = b.a[--b.n];
                    if (light[idx] != l) continue;
                    int k = neighbours(idx);
                    for (int j = 0; j < k; j++) {
                        int n = nb[j];
                        if (opaque[n] == 1) continue;
                        byte nl = (byte) (l - 1);
                        if (nl > light[n]) {
                            light[n] = nl;
                            buckets[nl].push(n);
                        }
                    }
                }
            }
            for (int i = 0; i < N; i++) {
                int v = light[i];
                checksum += (long) i * 31L + v;
                if (v > 0) lit++;
            }
        }
        double ms = (System.nanoTime() - t0) / 1e6;
        System.out.printf("lang=java iters=%d cells=%d checksum=%d lit=%d ms=%.3f%n", ITERS, N, checksum, lit, ms);
    }
}
