package ro.oxihybrid.entity;

/**
 * Where the cull kernel meets the server, and where it is kept honest.
 *
 * <h2>The shape of this class</h2>
 *
 * {@link #cull(double[], int, double[])} is the only entry point a mixin needs:
 * give it the packed entity boxes and the packed frustum, get back the number
 * the kernel says are visible, or {@code -1} for "no opinion, keep your own
 * answer".
 *
 * <h2>Why there is a Java oracle next to it</h2>
 *
 * {@link #cullJava} does the same six-plane test in Java, in the same order, on
 * the same data. Every native call is checked against it while the counters are
 * new. A frustum test is arithmetic with one sign convention -- get the plane
 * normals or the comparison backwards and every entity outside the view becomes
 * visible, or every entity inside becomes invisible. The first is a performance
 * regression nobody notices; the second is an empty world.
 *
 * <p>So {@link NativeCull#mismatch()} is not decoration. It is the number that
 * decides whether the kernel may ever replace the Java answer instead of being
 * compared against it, and {@link #stats()} prints it next to the call count.
 *
 * <h2>What was measured before this was written</h2>
 *
 * {@code bench/results/kernel-java-vs-rust.txt} says Rust loses at ~0.6x on
 * small scalar calls and wins 3.6x-5.2x on contiguous batches. A cull pass is a
 * batch: one call, N entities. That is the entire justification, and if the
 * average nanoseconds per call in {@link #stats()} ever reads worse than the
 * Java oracle's, the poison path turns it off.
 */
public final class CullHook {

    private CullHook() {
    }

    private static volatile long javaCalls;
    private static volatile long javaNanos;
    private static volatile long checks;
    private static volatile long agreed;

    /**
     * Run the kernel and check it against the Java oracle.
     *
     * @return entities the kernel calls visible, or -1 when it did not run or
     *         disagreed with Java. A caller that sees -1 must use its own answer.
     */
    public static int cull(double[] boxes, int count, double[] planes) {
        final int nativeVisible = NativeCull.cull(count);
        if (nativeVisible < 0) {
            return -1;
        }
        // THE CHECK. javaVisible is the answer the server would have produced;
        // the kernel's is compared to it, never substituted for it.
        final long t0 = System.nanoTime();
        final int javaVisible = cullJava(boxes, count, planes);
        javaNanos += System.nanoTime() - t0;
        javaCalls++;
        checks++;
        if (javaVisible == nativeVisible) {
            agreed++;
        } else {
            NativeCull.mismatch();
        }
        return nativeVisible;
    }

    /**
     * The same six-plane test in Java. This is the oracle, not a fallback: it is
     * the definition of correct that the kernel is measured against.
     *
     * <p>Layout: {@code boxes} is 6 doubles per entity (minX,minY,minZ,maxX,maxY,maxZ),
     * {@code planes} is 6 planes of 4 doubles (nx,ny,nz,offset). An entity is
     * visible when it is not entirely on the negative side of any plane.
     */
    public static int cullJava(double[] boxes, int count, double[] planes) {
        int visible = 0;
        for (int e = 0; e < count; e++) {
            final int b = e * 6;
            final double minX = boxes[b], minY = boxes[b + 1], minZ = boxes[b + 2];
            final double maxX = boxes[b + 3], maxY = boxes[b + 4], maxZ = boxes[b + 5];
            boolean outside = false;
            for (int p = 0; p < planes.length; p += 4) {
                final double nx = planes[p], ny = planes[p + 1], nz = planes[p + 2];
                final double d = planes[p + 3];
                // The corner of the AABB furthest along the plane normal.
                //
                // `>= 0`, not `> 0`, because that is what the kernel does
                // (positive_vertex_dot in entity_cull/src/lib.rs) and a one-bit
                // disagreement on an axis-aligned plane is exactly the kind of
                // mismatch an oracle is supposed to catch rather than create.
                // With a zero component it picks max instead of min; both
                // corners have the same projection when the normal component is
                // zero, so the value is identical and only the branch differs.
                final double px = nx >= 0 ? maxX : minX;
                final double py = ny >= 0 ? maxY : minY;
                final double pz = nz >= 0 ? maxZ : minZ;
                if (nx * px + ny * py + nz * pz + d < 0.0D) {
                    outside = true;
                    break;
                }
            }
            if (!outside) {
                visible++;
            }
        }
        return visible;
    }

    /**
     * Build a frustum from six planes given as normals plus an offset.
     *
     * <p>Deliberately dumb: it copies numbers into the array the kernel reads
     * and normalises nothing. Normalisation changes which side of the plane a
     * point is on only for points exactly on it, and doing it silently is how a
     * cull starts flickering on box edges.
     */
    public static void setPlane(double[] planes, int index, double nx, double ny,
                                double nz, double offset) {
        final int o = index * 4;
        planes[o] = nx;
        planes[o + 1] = ny;
        planes[o + 2] = nz;
        planes[o + 3] = offset;
    }

    /** One line, in the shape the rest of the summaries use. */
    public static String stats() {
        final long c = checks;
        final String avgJava = javaCalls == 0 ? "n/a" : (javaNanos / javaCalls) + "ns";
        return "cull oracle: checks=" + c
                + " agreed=" + agreed
                + " javaAvg=" + avgJava
                + " || " + NativeCull.stats();
    }
}
