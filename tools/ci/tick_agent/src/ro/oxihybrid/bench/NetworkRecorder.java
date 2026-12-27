package ro.oxihybrid.bench;

import java.util.concurrent.atomic.LongAdder;

/** Sample 1/64 complete encoder calls, across Netty threads. Latency is wall time. */
public final class NetworkRecorder {
    private static final int BINS = 64;
    private static final LongAdder COUNT = new LongAdder(), NS = new LongAdder();
    private static final LongAdder[] HIST = new LongAdder[BINS];
    private static final ThreadLocal<State> STATE = ThreadLocal.withInitial(State::new);
    private static final class State { long calls, start; boolean sampled; }
    static { for (int i = 0; i < BINS; i++) HIST[i] = new LongAdder(); }
    private NetworkRecorder() {}
    public static void start() {
        State s = STATE.get();
        s.sampled = (++s.calls & 63) == 0;
        if (s.sampled) s.start = System.nanoTime();
    }
    public static void end() {
        State s = STATE.get();
        if (!s.sampled) return;
        long duration = Math.max(1L, System.nanoTime() - s.start);
        s.sampled = false;
        COUNT.increment(); NS.add(duration);
        int bucket = 64 - Long.numberOfLeadingZeros(duration);
        HIST[Math.min(bucket, BINS - 1)].increment();
    }
    public static void report() {
        long count = COUNT.sum(), threshold = (count * 95 + 99) / 100, cumulative = 0;
        int bucket = 0;
        for (; bucket < BINS; bucket++) {
            cumulative += HIST[bucket].sum();
            if (cumulative >= threshold && count > 0) break;
        }
        // Power-of-two histogram: actual p95 is in [upper/2, upper] ns.
        long p95Upper = count == 0 || bucket >= 63 ? 0 : 1L << bucket;
        System.out.println("NET_AGENT sampled=" + count + " mean_ns=" + (count == 0 ? 0 : NS.sum() / count)
                + " p95_upper_ns=" + p95Upper + " sample_rate=1/64 wall_time=true");
    }
}
