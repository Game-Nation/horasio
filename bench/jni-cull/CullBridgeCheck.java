import java.util.Random;

// Equality + timing of the hook-shaped API against the plain Java loop, same input.
public final class CullBridgeCheck {
    public static void main(String[] args) throws Throwable {
        int n = Integer.parseInt(args.length > 0 ? args[0] : "100000");
        int reps = Integer.parseInt(args.length > 1 ? args[1] : "15");
        String lib = args.length > 2 ? args[2] : "rust/target/release/libcull_rs.so";
        Random r = new Random(7);
        double[] d = new double[n], s = new double[n], c = new double[n], table = new double[4096];
        int[] idx = new int[n];
        for (int i = 0; i < n; i++) { d[i] = r.nextDouble() * 64; s[i] = r.nextDouble() * 0.2; c[i] = r.nextDouble() * 2 - 1; idx[i] = r.nextInt(); }
        for (int i = 0; i < 4096; i++) table[i] = r.nextDouble() * 2 - 1;
        CullBridge bridge = new CullBridge(lib, n);
        System.out.println("BRIDGE n=" + n + " native=" + bridge.usesNative());
        long[] tb = new long[reps], tj = new long[reps];
        long ks = 0, kn = 0;
        for (int w = 0; w < 5; w++) { bridge.cull(d, s, c, idx, table, 32, 0.08, 0.2, n); javaLoop(d, s, c, idx, table, n); }
        for (int k = 0; k < reps; k++) {
            long t0 = System.nanoTime(); kn = bridge.cull(d, s, c, idx, table, 32, 0.08, 0.2, n); tb[k] = System.nanoTime() - t0;
            t0 = System.nanoTime(); ks = javaLoop(d, s, c, idx, table, n); tj[k] = System.nanoTime() - t0;
        }
        java.util.Arrays.sort(tb); java.util.Arrays.sort(tj);
        System.out.printf("bridge median %.3f ns/entity  java-loop median %.3f ns/entity  sums %d %d equal=%b%n",
                tb[reps / 2] / (double) n, tj[reps / 2] / (double) n, kn, ks, kn == ks);
    }

    static long javaLoop(double[] d, double[] s, double[] c, int[] idx, double[] table, int n) {
        long k = 0;
        for (int i = 0; i < n; i++) {
            double x = d[i] * table[idx[i] & 4095];
            int v;
            if (x > 32 && s[i] < 0.08) v = c[i] < 0.2 ? 1 : 2;
            else if (x < -32) v = 3;
            else v = 0;
            k += v;
        }
        return k;
    }
}
