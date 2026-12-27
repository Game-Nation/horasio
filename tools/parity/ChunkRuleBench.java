import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.List;

/** Same-function microbenchmark for the chunk rule (Java side). Synthetic cases only. */
public final class ChunkRuleBench {
    static double hd(String s) { return Double.longBitsToDouble(Long.parseUnsignedLong(s, 16)); }

    static long run(double[][] d, int[] vd, boolean[] sp) {
        long s = 0;
        for (int i = 0; i < d.length; i++) {
            double range = ChunkRuleOracle.effectiveRange(d[i][2], vd[i]);
            boolean in = ChunkRuleOracle.inside(d[i][0], d[i][1], range, sp[i]);
            int dist = ChunkRuleOracle.chunkDistance(
                    ChunkRuleOracle.blockToChunk(d[i][3]), ChunkRuleOracle.blockToChunk(d[i][4]),
                    ChunkRuleOracle.blockToChunk(d[i][5]), ChunkRuleOracle.blockToChunk(d[i][6]));
            s = s * 31 + (in ? 1 : 0);
            s = s * 31 + Double.doubleToRawLongBits(range);
            s = s * 31 + dist;
        }
        return s;
    }

    public static void main(String[] a) throws Exception {
        List<String> lines = Files.readAllLines(Paths.get(a[0]));
        int n = lines.size();
        double[][] d = new double[n][7];
        int[] vd = new int[n];
        boolean[] sp = new boolean[n];
        for (int i = 0; i < n; i++) {
            String[] t = lines.get(i).trim().split(" ");
            d[i][0] = hd(t[0]); d[i][1] = hd(t[1]); d[i][2] = hd(t[2]);
            vd[i] = Integer.parseInt(t[3]); sp[i] = t[4].equals("1");
            d[i][3] = hd(t[5]); d[i][4] = hd(t[6]); d[i][5] = hd(t[7]); d[i][6] = hd(t[8]);
        }
        long sink = 0;
        for (int w = 0; w < 40; w++) sink += run(d, vd, sp);
        long best = Long.MAX_VALUE, checksum = 0;
        for (int r = 0; r < 30; r++) {
            long t0 = System.nanoTime();
            checksum = run(d, vd, sp);
            long t1 = System.nanoTime();
            best = Math.min(best, t1 - t0);
            sink += checksum;
        }
        System.out.println("JAVA_NS_PER_CASE " + String.format("%.2f", best / (double) n)
                + " CHECKSUM " + checksum + " SINK " + sink);
    }
}
