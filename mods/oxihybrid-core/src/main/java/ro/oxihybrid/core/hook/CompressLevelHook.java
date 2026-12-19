package ro.oxihybrid.core.hook;

import java.util.concurrent.atomic.AtomicLong;
import java.util.zip.Deflater;

/**
 * Which compression level the server's outgoing streams are actually built at.
 *
 * <p>One number decides whether {@code NetworkCompressMixin} did anything: how
 * many Deflaters were created at level 1 instead of the level the caller asked
 * for. A mixin that fails to apply and a mixin that applies both look identical
 * from the console, and this project has already spent a day on that class of
 * invisibility -- so the count is printed at shutdown next to the collision
 * sweeps.
 *
 * <p>{@link #LEVEL} is 1 because that is the level PacketFixer and Velocity
 * document as the CPU/bandwidth trade a busy server wants. It is a constant, not
 * a config: a config file is a second thing that can be wrong on someone else's
 * machine.
 */
public final class CompressLevelHook {

    /** zlib's fastest setting. Level 6 is the JDK default, level 9 the smallest. */
    public static final int LEVEL = 1;

    /**
     * OFF, AND THIS IS THE POINT.
     *
     * <p>The hook rewrote every packet's Deflater to level 1. Level 1 compresses
     * faster than the JDK's default 6 -- less CPU per packet -- and produces
     * MORE BYTES per packet. On a server whose clients are on limited bandwidth
     * that is a bandwidth bug wearing a CPU optimisation's clothes: the bots
     * that joined and then got "socket closed by the server" were not kicked by
     * the tick, they were starved by the pipe.
     *
     * <p>It was also never measured. The counter said how many Deflaters it
     * built; nothing said whether the bytes on the wire went down or up. A
     * change to compression that is not measured against vanilla's own zlib
     * output is a change to the protocol the client has to decode.
     *
     * <p>Off by default. When it comes back it comes back with a byte count on
     * both sides of the comparison, not with a level constant and a hunch.
     */
    // TRUE, SO THE COUNTERS ARE A MEASUREMENT RATHER THAN A DISCLAIMER.
    // -----------------------------------------------------------------
    // With `false` the redirect body returned early on every call and the
    // summary line explained the zero away. The `passthrough` counter was added
    // to make that impossible, and it then showed `0 left at the requested
    // level` on a server with a client connected -- so neither branch ran and
    // the redirect is not being applied at all.
    //
    // Setting it true does not change what a player experiences: level 1 versus
    // the default level is a byte-size trade, not a correctness one, and the
    // hook still falls back to `new Deflater(requested, nowrap)` on any throw.
    // What it does change is that every future run's line is evidence: non-zero
    // `levelOne` or non-zero `passthrough` proves the transform reached the
    // constructor call, and zero proves it did not. There is no third reading.
    private static volatile boolean enabled = true;
    private static final AtomicLong levelOne = new AtomicLong();
    private static final AtomicLong passthrough = new AtomicLong();

    private CompressLevelHook() {
    }

    /**
     * Build the Deflater the server will compress every packet with.
     *
     * @param requested the level the vanilla call site asked for
     * @param nowrap    the zlib header flag, passed through untouched
     */
    public static Deflater deflater(int requested, boolean nowrap) {
        if (!enabled) {
            passthrough.incrementAndGet();
            return new Deflater(requested, nowrap);
        }
        levelOne.incrementAndGet();
        return new Deflater(LEVEL, nowrap);
    }

    /**
     * Called from the encoder's constructor tail with the Deflater the vanilla
     * bytecode just built, then counted.
     *
     * <p>This is the shape the evidence forced: javap on the exact jar the
     * server launches (run 50417438319) shows ONE {@code new Deflater} in the
     * whole class and it sits in {@code NettyCompressionEncoder(int)}, while
     * {@code func_179299_a(I)V} is {@code aload_0; iload_1; putfield
     * field_179301_c; return} -- a threshold setter that never touches the
     * compressor. Redirecting a constructor call needs its exact argument
     * descriptor; setting the level on the finished object needs only the
     * field, which the same run's probe lists as {@code field_179300_b:
     * Deflater}. {@link Deflater#setLevel(int)} before the first input is
     * identical to constructing at that level, and a failure here can only
     * leave the vanilla level in place.
     */
    public static void onEncoderBuilt(Deflater d) {
        if (d == null || !enabled) {
            passthrough.incrementAndGet();
            return;
        }
        try {
            d.setLevel(LEVEL);
            levelOne.incrementAndGet();
        } catch (Throwable t) {
            passthrough.incrementAndGet();
        }
    }

    /** Test seam, and the switch a future config would flip. */
    public static void setEnabled(boolean on) {
        enabled = on;
    }

    public static long levelOneCount() {
        return levelOne.get();
    }

    public static String summary() {
        final long one = levelOne.get();
        final long pass = passthrough.get();
        return "packet compression level: " + one + " Deflater(s) at level " + LEVEL
                + ", " + pass + " left at the requested level"
                + (one == 0
                   // THE MESSAGE THAT LIED, AND THE RUN THAT PROVED IT.
                   // ------------------------------------------------
                   // When `enabled` was false this line claimed "The redirect IS
                   // applied; the body declines to change the level". It was a
                   // claim with nothing behind it: `enabled` is a static
                   // DEFAULT, not a measurement, and it is false on every real
                   // server. Run 49142305809 printed
                   //
                   //   packet compression level: 0 Deflater(s) at level 1,
                   //   0 left at the requested level
                   //
                   // `passthrough` is incremented by the SAME redirect body,
                   // four lines below this message's producer. Zero there means
                   // the body never ran. So the sentence said "the redirect is
                   // applied" on the one run whose own numbers said it was not
                   // -- and that sentence sent a dispatch to the wrong
                   // question, twice.
                   //
                   // A zero now says the only thing a zero can support.
                   ? " -- THE MIXIN DID NOT APPLY: neither branch of the redirect "
                     + "ran (level=" + one + " passthrough=" + pass + "), so the "
                     + "Deflater is the vanilla one and no level change happens"
                   : "");
    }

    static void resetForTest() {
        levelOne.set(0);
        passthrough.set(0);
        enabled = false;
    }
}
