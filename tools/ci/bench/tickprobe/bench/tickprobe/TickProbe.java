package bench.tickprobe;

import java.io.FileWriter;
import java.io.IOException;
import java.io.PrintWriter;
import java.util.Arrays;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.event.TickEvent;
import net.minecraftforge.eventbus.api.SubscribeEvent;
import net.minecraftforge.fml.common.Mod;

/**
 * Bench-only tick timer. Measurement tool, not gameplay, not part of the owner set,
 * built in CI from the installed Forge libraries and never committed as a jar.
 * Every 600 server ticks (30 s at 20 TPS) it appends one line to tickprobe.csv:
 *   window_ticks=600 p50_ms=.. p99_ms=.. max_ms=..
 * Duration is START to END of TickEvent.ServerTickEvent on the server side.
 */
@Mod("tickprobe")
public class TickProbe {
    private static final int WINDOW = 600;
    private final long[] win = new long[WINDOW];
    private int wn;
    private long t0;

    public TickProbe() {
        MinecraftForge.EVENT_BUS.register(this);
    }

    @SubscribeEvent
    public void onTick(TickEvent.ServerTickEvent e) {
        if (e.phase == TickEvent.Phase.START) {
            t0 = System.nanoTime();
        } else if (e.phase == TickEvent.Phase.END && t0 != 0L) {
            win[wn++] = System.nanoTime() - t0;
            t0 = 0L;
            if (wn == WINDOW) {
                flush();
                wn = 0;
            }
        }
    }

    private void flush() {
        long[] s = Arrays.copyOf(win, WINDOW);
        Arrays.sort(s);
        try (PrintWriter pw = new PrintWriter(new FileWriter("tickprobe.csv", true))) {
            pw.printf("window_ticks=%d p50_ms=%.3f p99_ms=%.3f max_ms=%.3f%n",
                    WINDOW, s[WINDOW / 2] / 1e6, s[(int) (WINDOW * 0.99)] / 1e6, s[WINDOW - 1] / 1e6);
        } catch (IOException ex) {
            // measurement only: a failed write must not change the server's behaviour
        }
    }
}
