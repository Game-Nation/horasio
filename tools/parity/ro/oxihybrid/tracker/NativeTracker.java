package ro.oxihybrid.tracker;

/** JNI binding for native/kernels/tracker_delta. See jni.rs for the layout. */
public final class NativeTracker {
    private NativeTracker() {}

    /** Batched vanilla chunk-rule step. Same out layout as step. */
    public static native int chunkStep(double[] players, double[] entities, double[] passengerRanges,
                                       int[] entityOk, int viewDistance, long[] state, int[] out);

    /** Returns the delta count (>= 0) or a negative code meaning "use Java". */
    public static native int step(double[] players, double[] entities, double radius2,
                                  long[] state, int[] out);
}
