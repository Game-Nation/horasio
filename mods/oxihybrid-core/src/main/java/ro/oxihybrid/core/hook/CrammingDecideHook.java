package ro.oxihybrid.core.hook;

/**
 * Cramming call-site (kernel #31): the batch decision for mob pushes.
 *
 * FAZA 1 = plumbing: the hook calls the kernel with a synthetic one-entity
 * batch and counts receipts — zero gameplay change by construction (the
 * answer is discarded and vanilla pushes). The SRG call-site
 * {@code func_85033_bc} (LivingEntity.pushEntities) was confirmed by the
 * official join in srg-research (server.txt 41285beda x joined.tsrg,
 * descriptor-matched). FAZA 2 (after receipts) fills the boxes/positions
 * from the real pushable set, one batched call per tick, and applies the
 * deltas on top of {@code out}.
 *
 * The kernel consult is throttled to every 64th call: pushEntities runs once
 * per living entity per tick, and a JNI crossing per entity would tax the
 * 2-core box for a receipt that a sampled consult proves just as well.
 *
 * Pure: no net.minecraft imports. Fail-open: the first Throwable disables
 * the call-site for the rest of the session, vanilla continues untouched.
 * Kill switch: OXIHYBRID_DECIDE=0 (same switch as physics/AI/hopper).
 */
public final class CrammingDecideHook {

    /** FAZA policy: 1 = pass-through (vanilla every tick, kernel consulted). */
    public static final int POLICY = 1;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    /** Receipts: how many push ticks reached the hook. */
    public static volatile long hookCalls;
    /** Receipts: how many of those got a kernel answer (throttled 1/64). */
    public static volatile long kernelCalls;
    /** Last kernel return (negative = refusal), for the boot report. */
    public static volatile int lastRc;
    /** Receipts (FAZA 2): real passengers crossed to the kernel. */
    public static volatile long passengersSeen;

    // Vanilla shape (ledger, func_85033_bc): passengers = this.func_184196_z()
    // (List<Entity>); each one's AABB from func_186664_w / position from
    // func_195046_g. Resolved lazily, fail-open: any miss = vanilla path.
    private static java.lang.reflect.Method mGetPassengers;
    private static java.lang.reflect.Method mGetBoundingBox;
    private static java.lang.reflect.Method mGetPosX;
    private static java.lang.reflect.Method mGetPosZ;
    private static boolean resolved;

    /** FAZA 2 = real batch, still pass-through (vanilla does the push). */
    public static final int POLICY_FAZA2 = 2;

    private CrammingDecideHook() {
    }

    private static synchronized void resolve() {
        if (resolved) {
            return;
        }
        resolved = true;
        try {
            Class<?> ec = Class.forName("net.minecraft.entity.Entity");
            mGetPassengers = ec.getMethod("func_184196_z");
            mGetBoundingBox = ec.getMethod("func_186664_w");
            mGetPosX = ec.getMethod("func_226277_ct_");
            mGetPosZ = ec.getMethod("func_226281_cx_");
        } catch (Throwable t) {
            mGetPassengers = null;
        }
    }

    /**
     * One push tick. FAZA 1 always returns false after the kernel consult:
     * vanilla pushes, the kernel only answers into a scratch buffer.
     */
    public static boolean pushSkip(final Object self, final long tick) {
        if (disabled || self == null) {
            return false;
        }
        try {
            hookCalls++;
            if ((hookCalls & 63) != 1) {
                return false;
            }
            resolve();
            if (mGetPassengers == null) {
                return false;
            }
            // FAZA 2 (rs-206): the REAL passenger lot crosses once, the push
            // itself stays vanilla (verdict = receipts only). Self box first.
            final java.util.List<?> passengers = (java.util.List<?>) mGetPassengers.invoke(self);
            if (passengers == null || passengers.size() < 2) {
                kernelCalls++;
                return false;
            }
            final int n = passengers.size() + 1;
            final double[] boxes = new double[6 * n];
            final double[] px = new double[n];
            final double[] pz = new double[n];
            java.lang.reflect.Method mb = mGetBoundingBox;
            java.lang.reflect.Method mx = mGetPosX;
            java.lang.reflect.Method mz = mGetPosZ;
            for (int i = 0; i < passengers.size(); i++) {
                final Object p = passengers.get(i);
                final Object bb = mb.invoke(p);
                // AABB: minX,minY,minZ,maxY.. — the kernel reads [0],[3],[4],[5]
                java.lang.reflect.Field fx = null;
                double minX = 0, minY = 0, minZ = 0, maxX = 0, maxY = 0, maxZ = 0;
                // reflection on the AABB's public fields (ledger: AABB has
                // minX/minY/minZ/maxX/maxY/maxZ public finals in 1.16.5 MCP)
                fx = bb.getClass().getField("minX");
                minX = fx.getDouble(bb);
                minY = bb.getClass().getField("minY").getDouble(bb);
                minZ = bb.getClass().getField("minZ").getDouble(bb);
                maxX = bb.getClass().getField("maxX").getDouble(bb);
                maxY = bb.getClass().getField("maxY").getDouble(bb);
                maxZ = bb.getClass().getField("maxZ").getDouble(bb);
                boxes[6 * i] = minX;
                boxes[6 * i + 1] = minY;
                boxes[6 * i + 2] = minZ;
                boxes[6 * i + 3] = maxX;
                boxes[6 * i + 4] = maxY;
                boxes[6 * i + 5] = maxZ;
                px[i] = ((Number) mx.invoke(p)).doubleValue();
                pz[i] = ((Number) mz.invoke(p)).doubleValue();
                passengersSeen++;
            }
            final Object selfBb = mb.invoke(self);
            boxes[6 * (n - 1)] = selfBb.getClass().getField("minX").getDouble(selfBb);
            boxes[6 * (n - 1) + 1] = selfBb.getClass().getField("minY").getDouble(selfBb);
            boxes[6 * (n - 1) + 2] = selfBb.getClass().getField("minZ").getDouble(selfBb);
            boxes[6 * (n - 1) + 3] = selfBb.getClass().getField("maxX").getDouble(selfBb);
            boxes[6 * (n - 1) + 4] = selfBb.getClass().getField("maxY").getDouble(selfBb);
            boxes[6 * (n - 1) + 5] = selfBb.getClass().getField("maxZ").getDouble(selfBb);
            px[n - 1] = ((Number) mx.invoke(self)).doubleValue();
            pz[n - 1] = ((Number) mz.invoke(self)).doubleValue();
            final double[] out = new double[3 * n];
            final int rc = ro.oxihybrid.core.NativeLibrary.crammingTick(boxes, px, pz, out, n);
            lastRc = rc;
            if (rc < 0) {
                disabled = true;
                return false;
            }
            kernelCalls++;
            // FAZA 3 writes the deltas; FAZA 2 stays pass-through.
            return false;
        } catch (final Throwable t) {
            disabled = true;
            return false;
        }
    }
}
