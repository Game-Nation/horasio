package ro.oxihybrid.trackerentry;

import java.lang.reflect.Field;
import java.lang.reflect.Method;
import net.minecraft.entity.Entity;
import net.minecraft.entity.player.ServerPlayerEntity;

/**
 * DRAFT, bench only. LIVE PARITY PROBE, not a batch path and not wired to any decision.
 *
 * For each (tracked entity, player) update of EntityTracker.func_219400_b it predicts the
 * inside decision from the PRE-update state (position delta, passenger range, view distance,
 * Entity.func_174827_a(viewer)) and compares it with the POST-update membership in the
 * tracked set. Mismatches are counted and logged. Reflection is used on purpose: this is a
 * correctness probe; its cost says nothing about the batch path.
 *
 * Members (1.16.5 SRG names, from bytecode runs 49939207516 and 49932305105):
 *   EntityTracker.field_219402_b  TrackedEntity   (func_219456_b() -> last position Vector3d)
 *   EntityTracker.field_219401_a  ChunkManager    (static access$400(ChunkManager) -> viewDistance)
 *   EntityTracker.func_229843_b_()  int           passenger tracking range
 */
public final class TrackerKernelState {
    private static Field fTe;
    private static Field fManager;
    private static Method mPassengerRange;
    private static Method mAccess400;
    private static Method mLastPos;
    private static Method mPlayerPos;
    private static Method mVisible;
    private static Field fPx;
    private static Field fPz;
    private static boolean initFailed;
    private static String initError = "";

    private static boolean predicted;
    private static boolean predicted2;
    public static long mismatch2;
    private static boolean skipSelf;
    private static boolean preOk;
    private static double lastLastX;
    private static double lastLastZ;
    private static double lastDx;
    private static double lastDz;
    private static int lastRange;
    private static int lastView;
    private static int lastPassenger;
    private static boolean lastSq;
    private static String lastEntityName = "";
    private static int mismatchLogged;
    private static double lastPlayerX;
    private static double lastPlayerZ;
    private static double lastEntityX;
    private static double lastEntityZ;
    private static boolean lastForced;
    private static Field fEntX;
    private static Field fEntZ;
    private static Field fForced;
    private static Field fSet;
    private static boolean predicted3;
    private static boolean wasTracked;
    public static long mismatch3;
    public static long mismatch4;
    private static Method mHolder;
    private static Method mFull;
    private static boolean predicted4;
    private static boolean fullNow;
    private static int dist4;

    public static long pairs;
    public static long agree;
    public static long mismatch;
    public static long selfSkips;
    public static long probeErr;
    private static int detailsLogged;

    private TrackerKernelState() {}

    /** Chebyshev distance between the player's chunk and the entity's cached chunk (field_70164_aj / field_70176_ah). */
    private static int chunkDist(double px, double pz, double ecx, double ecz) {
        int cx = (int) Math.floor(px) >> 4;
        int cz = (int) Math.floor(pz) >> 4;
        return Math.max(Math.abs((int) ecx - cx), Math.abs((int) ecz - cz));
    }

    private static void writeError(String line) {
        try {
            java.nio.file.Files.write(java.nio.file.Paths.get("/tmp/tkprobe_error.txt"),
                (line + "\n").getBytes());
        } catch (Throwable ignored) {
            // readout only
        }
    }

    private static void writeMismatch(String line) {
        try {
            java.nio.file.Files.write(java.nio.file.Paths.get("/tmp/tkprobe_mismatch.txt"),
                (line + "\n").getBytes(), java.nio.file.StandardOpenOption.CREATE,
                java.nio.file.StandardOpenOption.APPEND);
        } catch (Throwable ignored) {
            // readout only
        }
    }

    /** Live readout: the workflow cats this file while the server is still running. */
    public static void writeFile() {
        try {
            java.nio.file.Files.write(java.nio.file.Paths.get("/tmp/tkprobe.txt"), (
                "pairs=" + pairs + " agree=" + agree + " mismatch=" + mismatch + " mismatch_v2=" + mismatch2 + " mismatch_v3=" + mismatch3 + " mismatch_v4=" + mismatch4
                + " self=" + selfSkips + " probe_err=" + probeErr + "\n").getBytes());
        } catch (Throwable ignored) {
            // readout only
        }
    }

    private static void init(Object tracker, Entity entity, ServerPlayerEntity player) throws Exception {
        if (fTe != null || initFailed) {
            return;
        }
        Class<?> et = tracker.getClass();
        fTe = et.getDeclaredField("field_219402_b");
        fTe.setAccessible(true);
        fManager = et.getDeclaredField("field_219401_a");
        fManager.setAccessible(true);
        mPassengerRange = et.getDeclaredMethod("func_229843_b_");
        mPassengerRange.setAccessible(true);
        Class<?> cm = fManager.getType();
        mAccess400 = cm.getDeclaredMethod("access$400", cm);
        mAccess400.setAccessible(true);
        Class<?> te = fTe.getType();
        mLastPos = te.getDeclaredMethod("func_219456_b");
        mLastPos.setAccessible(true);
        mPlayerPos = ServerPlayerEntity.class.getMethod("func_213303_ch");
        mVisible = Entity.class.getMethod("func_174827_a", ServerPlayerEntity.class);
        Class<?> v = mPlayerPos.getReturnType();
        fPx = v.getField("field_72450_a");
        fPz = v.getField("field_72449_c");
        fEntX = Entity.class.getDeclaredField("field_70164_aj");
        fEntX.setAccessible(true);
        fEntZ = Entity.class.getDeclaredField("field_70176_ah");
        fEntZ.setAccessible(true);
        fForced = Entity.class.getDeclaredField("field_98038_p");
        fForced.setAccessible(true);
        fSet = et.getDeclaredField("field_219406_f");
        fSet.setAccessible(true);
        mHolder = cm.getDeclaredMethod("func_219219_b", long.class);
        mHolder.setAccessible(true);
        Class<?> ch = Class.forName("net.minecraft.world.server.ChunkHolder");
        mFull = ch.getMethod("func_219298_c");
        mFull.setAccessible(true);
    }

    /** Called at HEAD of func_219400_b. */
    public static void pre(Object tracker, Entity entity, ServerPlayerEntity player) {
        preOk = false;
        skipSelf = false;
        try {
            if (player == entity) {
                skipSelf = true;
                return;
            }
            init(tracker, entity, player);
            Object te = fTe.get(tracker);
            Object last = mLastPos.invoke(te);
            Object now = mPlayerPos.invoke(player);
            double dx = fPx.getDouble(now) - fPx.getDouble(last);
            double dz = fPz.getDouble(now) - fPz.getDouble(last);
            lastLastX = fPx.getDouble(last);
            lastLastZ = fPz.getDouble(last);
            Object manager = fManager.get(tracker);
            int view = (Integer) mAccess400.invoke(null, manager);
            int passenger = (Integer) mPassengerRange.invoke(tracker);
            int range = Math.min(passenger, (view - 1) * 16);
            boolean sq = Math.abs(dx) <= range && Math.abs(dz) <= range;
            lastDx = dx;
            lastDz = dz;
            lastRange = range;
            lastView = view;
            lastPassenger = passenger;
            lastSq = sq;
            lastPlayerX = fPx.getDouble(now);
            lastPlayerZ = fPz.getDouble(now);
            lastEntityX = fEntX.getInt(entity);
            lastEntityZ = fEntZ.getInt(entity);
            lastForced = fForced.getBoolean(entity);
            lastEntityName = entity.getClass().getSimpleName();
            predicted = sq && (Boolean) mVisible.invoke(entity, player);
            // V2 adds the chunk gate seen in the 49976958277 mismatches: forced or chunk distance <= view.
            predicted2 = predicted && (lastForced || chunkDist(lastPlayerX, lastPlayerZ, lastEntityX, lastEntityZ) <= view);
            // V3: vanilla transition. In range and already tracked: stays tracked. In range and untracked: added only through the chunk gate.
            // Out of range: removed. Chunk gate failure with no prior membership: stays untracked.
            java.util.Set<?> set = (java.util.Set<?>) fSet.get(tracker);
            wasTracked = set.contains(player);
            predicted3 = predicted && (wasTracked || lastForced || chunkDist(lastPlayerX, lastPlayerZ, lastEntityX, lastEntityZ) <= view);
            // V4: vanilla add gate (func_219400_b): forced || (holder != null && holder.func_219298_c() != null && chebyshev <= view).
            // Chunk X is field_70176_ah and chunk Z is field_70164_aj (ChunkPos(entity.field_70176_ah, entity.field_70164_aj)).
            int ecX = fEntZ.getInt(entity);
            int ecZ = fEntX.getInt(entity);
            int pcx = (int) Math.floor(lastPlayerX / 16.0);
            int pcz = (int) Math.floor(lastPlayerZ / 16.0);
            dist4 = Math.max(Math.abs(ecX - pcx), Math.abs(ecZ - pcz));
            long key = (ecX & 0xFFFFFFFFL) | ((ecZ & 0xFFFFFFFFL) << 32);
            Object holder = mHolder.invoke(manager, key);
            fullNow = holder != null && mFull.invoke(holder) != null;
            predicted4 = predicted && (lastForced || (fullNow && dist4 <= view));
            preOk = true;
        } catch (Throwable t) {
            probeErr++;
            if (probeErr == 1) {
                System.out.println("TRACKERKERNEL-PARITY probe error " + t);
                StackTraceElement[] st = t.getStackTrace();
                writeError("probe error " + t + (st.length > 0 ? " at " + st[0] : ""));
            }
        }
    }

    /** Called at RETURN of func_219400_b, with the post-update membership. */
    public static void post(Object tracker, ServerPlayerEntity player, boolean tracked) {
        if (skipSelf) {
            selfSkips++;
            return;
        }
        if (!preOk) {
            return;
        }
        pairs++;
        if (predicted2 != tracked) {
            mismatch2++;
        }
        if (predicted3 != tracked) {
            mismatch3++;
        }
        if (predicted4 != tracked) {
            mismatch4++;
        }
        if (predicted == tracked) {
            agree++;
        } else {
            mismatch++;
            if (mismatchLogged < 20) {
                mismatchLogged++;
                String postLast = "?";
                String teId = "?";
                try {
                    Object te2 = fTe.get(tracker);
                    Object lp2 = mLastPos.invoke(te2);
                    postLast = fPx.getDouble(lp2) + "," + fPz.getDouble(lp2);
                    teId = Integer.toHexString(System.identityHashCode(te2));
                } catch (Throwable ignored) {
                    // readout only
                }
                writeMismatch("predicted=" + predicted + " tracked=" + tracked + " sq=" + lastSq
                    + " lastPre=(" + lastLastX + "," + lastLastZ + ") lastPost=(" + postLast + ") te=" + teId
                    + " dx=" + lastDx + " dz=" + lastDz + " range=" + lastRange + " view=" + lastView
                    + " passenger=" + lastPassenger + " entity=" + lastEntityName
                    + " player=(" + lastPlayerX + "," + lastPlayerZ + ")"
                    + " ent=(" + lastEntityX + "," + lastEntityZ + ")"
                    + " forced=" + lastForced
                    + " chunkDist=" + chunkDist(lastPlayerX, lastPlayerZ, lastEntityX, lastEntityZ));
            }
            if (detailsLogged < 5) {
                detailsLogged++;
                System.out.println("TRACKERKERNEL-PARITY mismatch predicted=" + predicted + " tracked=" + tracked);
            }
        }
        if (pairs % 50 == 0) {
            writeFile();
        }
        if (pairs % 500 == 0) {
            System.out.println("TRACKERKERNEL-PARITY pairs=" + pairs + " agree=" + agree
                + " mismatch=" + mismatch + " mismatch_v2=" + mismatch2 + " mismatch_v3=" + mismatch3 + " mismatch_v4=" + mismatch4 + " self=" + selfSkips + " probe_err=" + probeErr);
        }
    }
}
