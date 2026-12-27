package ro.oxihybrid.bench;

import java.io.BufferedWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.nio.file.StandardOpenOption;

/** Single tick-thread producer and one writer. No I/O on the tick thread. */
public final class TickRecorder {
    private static final int SIZE = 1 << 16;
    private static final long[] TIMES = new long[SIZE], DURATIONS = new long[SIZE];
    private static volatile long written, consumed, dropped;
    private static boolean stopped;
    private static long start;
    private static final long EPOCH_MS = System.currentTimeMillis(), BASE_NS = System.nanoTime();
    private static BufferedWriter output;
    private TickRecorder() {}
    public static void init(String path) {
        try {
            output = Files.newBufferedWriter(Paths.get(path), StandardCharsets.UTF_8,
                    StandardOpenOption.CREATE, StandardOpenOption.TRUNCATE_EXISTING, StandardOpenOption.WRITE);
            output.write("start_epoch_ms,duration_ns\n");
        } catch (Exception e) { throw new IllegalStateException("tick recorder cannot open output", e); }
        Thread writer = new Thread(() -> {
            while (true) {
                try { Thread.sleep(1000); synchronized (TickRecorder.class) { if (stopped) return; flush(); } }
                catch (InterruptedException e) { return; }
                catch (Exception e) { System.err.println("TICK_AGENT writer failed: " + e); return; }
            }
        }, "benchmark-tick-writer");
        writer.setDaemon(true);
        writer.start();
        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
            try { closeOutput(); }
            catch (Exception e) { System.err.println("TICK_AGENT shutdown failed: " + e); }
        }));
    }
    public static void start() { start = System.nanoTime(); }
    public static void end() {
        long end = System.nanoTime(), n = written;
        if (n - consumed >= SIZE) { dropped++; return; }
        int slot = (int)(n & (SIZE - 1));
        TIMES[slot] = EPOCH_MS + (start - BASE_NS) / 1_000_000L;
        DURATIONS[slot] = end - start;
        written = n + 1;
    }
    private static synchronized void closeOutput() throws Exception {
        stopped = true;
        flush();
        output.close();
        System.out.println("TICK_AGENT closed samples=" + consumed + " dropped=" + dropped);
        NetworkRecorder.report();
    }
    private static synchronized void flush() throws Exception {
        long end = written, pos = consumed;
        while (pos < end) {
            int slot = (int)(pos & (SIZE - 1));
            output.write(Long.toString(TIMES[slot])); output.write(',');
            output.write(Long.toString(DURATIONS[slot])); output.newLine();
            pos++;
        }
        output.flush();
        consumed = pos;
        if (dropped != 0) System.err.println("TICK_AGENT DROPPED=" + dropped);
    }
}
