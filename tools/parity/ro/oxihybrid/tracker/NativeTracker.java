package ro.oxihybrid.tracker;

/** JNI binding for native/kernels/tracker_delta. See jni.rs for the layout. */
public final class NativeTracker {
    private NativeTracker() {}

    /** Returns the delta count (>= 0) or a negative code meaning "use Java". */
    public static native int step(double[] players, double[] entities, double radius2,
                                  long[] state, int[] out);
}
