import java.io.PrintWriter;
import java.util.Random;

/**
 * Java reference for the vanilla 1.16.5 EntityTracker chunk rule, transcribed
 * from server bytecode (EntityTracker.func_219400_b, func_229843_b_,
 * func_241091_a_, ChunkManager.access$400, func_219232_a). Used as the oracle
 * for native/kernels/tracker_delta chunk_rule. Synthetic inputs only.
 *
 * Usage: java ChunkRuleOracle <cases.txt> <expected.txt>
 * Case line (9 fields, doubles as raw hex bits): dx dz passRange viewDistance spectatorOk ex ez vx vz
 * Expected line: inside(0|1) rangeBits(hex) chunkDistance
 */
public final class ChunkRuleOracle {
    static double effectiveRange(double passengerRange, int viewDistance) {
        return Math.min(passengerRange, (double) ((viewDistance - 1) * 16));
    }

    static boolean inside(double dx, double dz, double range, boolean spectatorOk) {
        return spectatorOk && Math.abs(dx) <= range && Math.abs(dz) <= range;
    }

    static int blockToChunk(double b) {
        return (int) Math.floor(b / 16.0);
    }

    static int chunkDistance(int cx, int cz, int vx, int vz) {
        return Math.max(Math.abs(cx - vx), Math.abs(cz - vz));
    }

    static String hex(double d) {
        return String.format("%016x", Double.doubleToRawLongBits(d));
    }

    static double pick(Random r, double eff) {
        switch (r.nextInt(6)) {
            case 0: return eff;
            case 1: return -eff;
            case 2: return Math.nextUp(eff);
            case 3: return -Math.nextUp(eff);
            case 4: return Math.nextDown(eff);
            default: return (r.nextDouble() * 2 - 1) * (eff + 40.0);
        }
    }

    public static void main(String[] args) throws Exception {
        int n = 200000;
        Random r = new Random(20261204L);
        double[] passChoices = {0, 16, 32, 48, 64, 80, 96, 128, 192, 256, 512};
        try (PrintWriter cases = new PrintWriter(args[0], "UTF-8");
             PrintWriter expected = new PrintWriter(args[1], "UTF-8")) {
            for (int i = 0; i < n; i++) {
                int vd = 1 + r.nextInt(32);
                double pass = r.nextBoolean() ? passChoices[r.nextInt(passChoices.length)] : r.nextDouble() * 600.0;
                double eff = effectiveRange(pass, vd);
                double dx = pick(r, eff);
                double dz = r.nextInt(4) == 0 ? pick(r, eff) : (r.nextDouble() * 2 - 1) * (eff + 40.0);
                boolean spec = r.nextInt(10) != 0;
                double ex = r.nextDouble() * 2000 - 1000;
                double ez = r.nextDouble() * 2000 - 1000;
                double vx = r.nextInt(3) == 0 ? ex : r.nextDouble() * 2000 - 1000;
                double vz = r.nextInt(3) == 0 ? ez : r.nextDouble() * 2000 - 1000;
                cases.println(hex(dx) + " " + hex(dz) + " " + hex(pass) + " " + vd + " " + (spec ? 1 : 0)
                        + " " + hex(ex) + " " + hex(ez) + " " + hex(vx) + " " + hex(vz));
                int dist = chunkDistance(blockToChunk(ex), blockToChunk(ez), blockToChunk(vx), blockToChunk(vz));
                expected.println((inside(dx, dz, eff, spec) ? 1 : 0) + " " + hex(eff) + " " + dist);
            }
        }
        System.out.println("ORACLE cases " + n);
    }
}
