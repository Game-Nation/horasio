package bench.oxiprobe;

import java.util.concurrent.atomic.AtomicLong;

/**
 * Measurement only. Counts calls to the vanilla block/sky light node update
 * (func_215480_b) and the time spent inside them. Never changes the result.
 * Prints one line every 100000 calls and once more when asked, prefixed
 * LIGHTPROBE so the CI step can read it from the server log.
 *
 * <p>Timing adds two System.nanoTime calls per node update, so the numbers
 * are an upper bound on the cost of the call itself.
 */
public final class LightCallProbe {

    static final AtomicLong CALLS = new AtomicLong();
    static final AtomicLong NANOS = new AtomicLong();
    static final ThreadLocal<long[]> START = ThreadLocal.withInitial(() -> new long[1]);

    static {
        Runtime.getRuntime().addShutdownHook(new Thread(() -> report("shutdown")));
    }

    private LightCallProbe() {
    }

    public static void enter() {
        START.get()[0] = System.nanoTime();
    }

    public static void exit() {
        long dt = System.nanoTime() - START.get()[0];
        NANOS.addAndGet(dt);
        long c = CALLS.incrementAndGet();
        if (c % 20000L == 0L) {
            report("periodic");
        }
    }

    public static void report(String why) {
        long c = CALLS.get();
        long n = NANOS.get();
        System.out.println("LIGHTPROBE " + why + " calls=" + c + " total_ms=" + (n / 1_000_000L)
                + " ns_per_call=" + (c == 0 ? 0 : n / c));
    }
}
