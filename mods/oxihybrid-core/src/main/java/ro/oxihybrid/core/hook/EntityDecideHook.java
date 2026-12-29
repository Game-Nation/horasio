package ro.oxihybrid.core.hook;

/**
 * The decision hook for the AI/physics kernels (#26/#28) — the PLAIN class
 * pattern proven by {@code EntityBoxHook}: no Minecraft on the classpath, so
 * everything subtle (when to call the kernel, what to do when it declines)
 * is compiled, tested and inspected. The mixins stay four lines.
 *
 * <p><b>What it decides.</b> Pufferfish-era ideas, industry-proven: a resting
 * entity skips physics integration this tick; a far mob runs its AI every
 * 4th tick. Vanilla behavior for near/urgent entities is untouched.
 *
 * <p><b>Fail open, always.</b> Every method returns "run the original" in
 * every situation that is not a clean, verified answer — including any
 * Throwable, a missing native library, or a negative kernel code. One hook
 * that misbehaves disables itself permanently instead of tick-looping errors.
 *
 * <p><b>Kill switch.</b> {@code OXIHYBRID_DECIDE=0} disables both decisions
 * for the whole process (A/B runs set this).
 */
public final class EntityDecideHook {

    private EntityDecideHook() { }

    /** Kernel verdicts, mirroring the Rust constants. */
    public static final int PH_O_SLEEP = 2;
    public static final int AI_SKIP = 0;

    /** Physics flags, mirroring PH_* in NativeLibrary. */
    public static final int PH_ON_GROUND = 1;
    public static final int PH_VELOCITY_0 = 2;
    public static final int PH_HURT = 4;
    public static final int PH_IN_FLUID = 8;
    public static final int PH_RIDDEN = 16;
    public static final int PH_FAR = 32;

    /** AI flags, mirroring F_* in NativeLibrary. */
    public static final int F_GOAL = 1;
    public static final int F_HURT = 2;
    public static final int F_WATER = 4;
    public static final int F_ATTACK = 8;

    /** Squared distance at which a mob counts as FAR (48 blocks). */
    public static final int FAR_DIST2 = 2304;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));
    private static volatile boolean logged = false;

    private static void logOnce(final String message) {
        if (!logged) {
            logged = true;
            System.out.println("[OxiHybrid] EntityDecideHook: " + message);
        }
    }

    /**
     * Physics decision: true = skip travel this tick (kernel said SLEEP).
     * {@code far} means the nearest player is at least FAR_DIST2 away.
     */
    public static boolean physicsSkip(final int flags, final long tick) {
        if (disabled || flags == 0) {
            return false;
        }
        try {
            final byte[] flagsIn = { (byte) flags };
            final int[] asleepFor = { 0 };
            final byte[] out = { 0 };
            final int rc = ro.oxihybrid.core.NativeLibrary.physicsDecideAll(
                    flagsIn, asleepFor, tick, out, 1);
            if (rc != 0) {
                return false; // negative code = integrate this tick (vanilla)
            }
            return (out[0] & PH_O_SLEEP) != 0;
        } catch (final Throwable t) {
            disabled = true;
            logOnce("physics kernel unavailable — fail-open to vanilla: "
                    + t.getClass().getSimpleName());
            return false;
        }
    }

    /**
     * AI decision: true = skip serverAiStep this tick (kernel said skip).
     * {@code dist2} is the squared distance to the nearest player; the
     * kernel staggers far mobs to one AI pass in four.
     */
    public static boolean aiSkip(final int flags, final int dist2, final long tick) {
        if (disabled || flags == 0) {
            return false;
        }
        try {
            final int[] dist = { dist2 };
            final byte[] flagsIn = { (byte) flags };
            final int[] ids = { 0 };
            final byte[] out = { 0 };
            final int rc = ro.oxihybrid.core.NativeLibrary.aiDecideAll(
                    dist, flagsIn, ids, tick, out, 1);
            if (rc != 0) {
                return false;
            }
            return out[0] == AI_SKIP;
        } catch (final Throwable t) {
            disabled = true;
            logOnce("ai kernel unavailable — fail-open to vanilla: "
                    + t.getClass().getSimpleName());
            return false;
        }
    }

    /** Read by the receipts: whether decisions are active at all. */
    public static boolean active() {
        return !disabled;
    }
}
