package ro.oxihybrid.tracker;

/**
 * JNI declarations for the tracker-delta kernel (native/kernels/tracker_delta).
 *
 * <p><b>What the kernel does.</b> Every tick vanilla asks, for every tracked
 * entity and every player, whether that player still sees the entity, and then
 * probes a hash set for each pair. Most pairs do not change between ticks. The
 * kernel keeps the tracked state as one bit per (entity, player) pair and
 * returns only the pairs whose bit flipped -- unchanged pairs cost one compare
 * in Rust instead of a range computation plus a set probe in Java.
 *
 * <p><b>Contract</b> (mirrored from the kernel docs, the Java side must not
 * assume more than this):
 *
 * <ul>
 *   <li>{@code players} and {@code entities} are flat {@code [x, z, x, z, ...]}
 *       arrays of horizontal coordinates.</li>
 *   <li>{@code state} is owned by the caller and persists across ticks; it
 *       holds {@code entities * ceil(players / 64)} words. Zero means "nobody
 *       tracked yet".</li>
 *   <li>{@code out} receives two ints per delta:
 *       {@code out[2k] = entity index}, {@code out[2k + 1] = player * 2 +
 *       (tracked ? 1 : 0)}.</li>
 *   <li>A negative return is an error code: the caller falls back to the Java
 *       path for that tick. Nothing here throws.</li>
 * </ul>
 *
 * <p>Whether vanilla's range rule equals the kernel's radius test is a
 * separate question the wiring must answer with measurements before it skips
 * any vanilla work -- see docs/AGENT-MEMORY.md (func_219400_b analysis).
 */
public final class NativeTracker {

    private NativeTracker() {
    }

    /**
     * Radius rule: pair is inside when {@code dx*dx + dz*dz <= radius2}.
     *
     * @return number of deltas written to {@code out}, or a negative code
     */
    public static native int step(double[] players, double[] entities, double radius2,
                                  long[] state, int[] out);

    /**
     * FAZA 1.b wiring data (rs-205): chunk coords (V4 axes: ah=X, aj=Z) and
     * passenger ranges cross alongside the V1 step receipt. The chunk-rule
     * verdict itself stays Java-side against the vanilla set (holder FULL
     * read from Java); the kernel's {@link #chunkStep} becomes the hot path
     * in FAZA 2 once the Java verdict shows zero mismatch on this wiring.
     */

    /**
     * Vanilla chunk-rule batch: {@code range = min(passengerRanges[e],
     * (viewDistance - 1) * 16)} and the entity-side spectator term
     * ({@code entityOk[e] != 0}). The viewer-spectator term is not handled
     * here; the Java side must keep vanilla's path for spectators.
     *
     * @return number of deltas written to {@code out}, or a negative code
     */
    public static native int chunkStep(double[] players, double[] entities,
                                       double[] passengerRanges, int[] entityOk,
                                       int viewDistance, long[] state, int[] out);
}
