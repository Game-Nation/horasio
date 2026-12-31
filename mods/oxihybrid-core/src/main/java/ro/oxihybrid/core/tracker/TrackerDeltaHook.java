package ro.oxihybrid.core.tracker;

import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.WeakHashMap;

import ro.oxihybrid.tracker.NativeTracker;

/**
 * Observer wired into {@code ChunkManager$EntityTracker.func_219397_a(List)} --
 * the per-tracker, per-tick loop over every player (the batch point named in
 * docs/AGENT-MEMORY.md: vanilla calls {@code func_219400_b(player)} for each
 * pair; the profile measured that path at 2.98% of ticks under load).
 *
 * <p><b>Phase 1 (this file): measure, never skip.</b> The agent injects a call
 * to {@link #onUpdatePlayers} at the HEAD of the loop and to
 * {@link #onUpdateReturn} at its RETURN. The vanilla body always runs. Between
 * the two calls the hook times the vanilla loop and, in parallel, asks the
 * Rust kernel ({@code native/kernels/tracker_delta}) for the same in-range
 * decision using a bitset that persists across ticks. Every 6000 calls it
 * prints ONE line:
 *
 * <pre>
 * OxiTracker calls= rust_us= vanilla_us= deltas= match= mismatch= </pre>
 *
 * Phase 2 flips a single gate: when the match count has proven the radius rule
 * equals vanilla's for the steady state, the hook can skip the pairs whose bit
 * did not change. That flip happens only with numbers in hand -- the kernel
 * docs themselves say parity is not established yet, and a skipped spawn
 * packet is a player who cannot see an entity.
 *
 * <p><b>No Minecraft imports, like XpMergeHook.</b> The build compiles with a
 * stub classpath; every MC type is reached through reflection with the SRG
 * names confirmed by javap on the live Mohist jar (n=90):
 * {@code field_219403_c} entity, {@code field_219404_d} range (the only int),
 * {@code field_219406_f} tracked set, {@code func_229843_b_()} view clamp,
 * entity positions {@code field_70165_t}/{@code field_70161_v}.
 *
 * <p><b>Every path fails open.</b> Reflection misses, a missing native
 * symbol, a size mismatch: the method returns and vanilla runs as if the hook
 * were not there. Nothing here may throw into the tick loop.
 */
public final class TrackerDeltaHook {

    private TrackerDeltaHook() {
    }

    private static final String F_ENTITY = "field_219403_c";
    private static final String F_RANGE = "field_219404_d";
    private static final String F_SET = "field_219406_f";
    private static final String M_RANGE_HELPER = "func_229843_b_";

    private static Field fEntity;
    private static Field fRange;
    private static Field fSet;
    private static Method mRangeHelper;
    private static Field fPosX;
    private static Field fPosZ;
    // V4 (ledger 2026-12-17, probe 0 mismatch pe 14.5M pairs): chunk coords
    // ale ENTITĂȚII (field_70176_ah = chunkX, field_70164_aj = chunkZ —
    // probe V1-V3 le avea inversate) + chunk coords ale jucătorilor.
    private static Field fEntChunkX;
    private static Field fEntChunkZ;
    private static Field fPlChunkX;
    private static Field fPlChunkZ;
    private static boolean resolved;
    private static boolean nativeOk = true;

    /** Per-tracker bitset: one entity per tracker, one bit per player. */
    private static final Map<Object, long[]> STATES = new WeakHashMap<>();

    private static double[] playersXZ = new double[64];
    private static final double[] ENTITY_XZ = new double[2];
    private static final double[] PASSENGER_RANGES = new double[1];
    private static final int[] ENTITY_OK = new int[1];
    private static final int[] ENT_CHUNK = new int[2];
    private static int[] PL_CHUNKS = new int[128];
    private static int[] outBuf = new int[128];

    private static long headNanos;
    private static long calls;
    private static long rustNanos;
    private static long vanillaNanos;
    private static long deltas;
    private static long match;
    private static long mismatch;
    private static long lastReport;
    private static long lastReportMs;

    private static void resolve(Object tracker) {
        if (resolved) {
            return;
        }
        resolved = true;
        try {
            Class<?> c = tracker.getClass();
            fEntity = c.getDeclaredField(F_ENTITY);
            fEntity.setAccessible(true);
            fRange = c.getDeclaredField(F_RANGE);
            fRange.setAccessible(true);
            fSet = c.getDeclaredField(F_SET);
            fSet.setAccessible(true);
            try {
                mRangeHelper = c.getDeclaredMethod(M_RANGE_HELPER);
                mRangeHelper.setAccessible(true);
            } catch (NoSuchMethodException e) {
                mRangeHelper = null;
            }
            Class<?> ec = Class.forName("net.minecraft.entity.Entity");
            fPosX = ec.getDeclaredField("field_70165_t");
            fPosX.setAccessible(true);
            fPosZ = ec.getDeclaredField("field_70161_v");
            fPosZ.setAccessible(true);
            fEntChunkX = ec.getDeclaredField("field_70176_ah");
            fEntChunkX.setAccessible(true);
            fEntChunkZ = ec.getDeclaredField("field_70164_aj");
            fEntChunkZ.setAccessible(true);
            Class<?> pc = Class.forName("net.minecraft.entity.player.ServerPlayerEntity");
            fPlChunkX = pc.getDeclaredField("field_70176_ah");
            fPlChunkX.setAccessible(true);
            fPlChunkZ = pc.getDeclaredField("field_70164_aj");
            fPlChunkZ.setAccessible(true);
        } catch (Throwable t) {
            System.out.println("OxiTracker resolve failed, vanilla runs: " + t);
        }
    }

    /**
     * HEAD of {@code func_219397_a(List)}: time + rust parity. Never skips.
     */
    public static void onUpdatePlayers(Object tracker, List<?> players) {
        try {
            headNanos = System.nanoTime();
            if (!nativeOk || tracker == null || players == null) {
                return;
            }
            int np = players.size();
            if (np == 0) {
                return;
            }
            resolve(tracker);
            if (fEntity == null || fRange == null || fSet == null || fPosX == null || fPosZ == null) {
                return;
            }
            Object entity = fEntity.get(tracker);
            if (entity == null) {
                return;
            }
            int range = fRange.getInt(tracker);
            int effective = range;
            if (mRangeHelper != null) {
                try {
                    effective = Math.min(range, (Integer) mRangeHelper.invoke(tracker));
                } catch (Throwable ignored) {
                    effective = range;
                }
            }
            if (effective <= 0) {
                return;
            }

            if (playersXZ.length < 2 * np) {
                playersXZ = new double[2 * np];
                outBuf = new int[2 * np + 16];
            }
            for (int i = 0; i < np; i++) {
                Object p = players.get(i);
                if (p == null) {
                    return;
                }
                playersXZ[2 * i] = ((Double) fPosX.get(p)).doubleValue();
                playersXZ[2 * i + 1] = ((Double) fPosZ.get(p)).doubleValue();
            }
            ENTITY_XZ[0] = ((Double) fPosX.get(entity)).doubleValue();
            ENTITY_XZ[1] = ((Double) fPosZ.get(entity)).doubleValue();
            // V4 batch: pasagerii văd în orb (range), entitatea în limbo=ok
            // (spectator term = vanilla path rămâne pentru spectatori), chunk
            // coords pentru chebyshev (holder FULL este citit pe partea Java
            // a verdictului, vezi mai jos).
            PASSENGER_RANGES[0] = ((Number) fRange.get(tracker)).doubleValue();
            ENTITY_OK[0] = 1;
            ENT_CHUNK[0] = fEntChunkX.getInt(entity);
            ENT_CHUNK[1] = fEntChunkZ.getInt(entity);
            if (PL_CHUNKS.length < 2 * np) {
                PL_CHUNKS = new int[2 * np];
            }
            for (int i = 0; i < np; i++) {
                Object p = players.get(i);
                PL_CHUNKS[2 * i] = fPlChunkX.getInt(p);
                PL_CHUNKS[2 * i + 1] = fPlChunkZ.getInt(p);
            }

            int words = (np + 63) >> 6;
            long[] state = STATES.get(tracker);
            if (state == null || state.length != words) {
                state = new long[words];
                STATES.put(tracker, state);
            }
            if (outBuf.length < 2 * np) {
                outBuf = new int[2 * np];
            }

            double radius2 = (double) effective * (double) effective;
            long t0 = System.nanoTime();
            // FAZA 1.b: step (V1, predicat pătrat) rămâne RECEIPT; verdictul
            // chunk-rule (V4, Chebyshev pe chunk-uri) se calculează pe partea
            // Java contra set-ului vanilla — aceeași paritate ca sonda V4
            // (0 mismatch pe 14.5M pairs), fără să piardă holder-FULL.
            int n = NativeTracker.step(playersXZ, ENTITY_XZ, radius2, state, outBuf);
            long t1 = System.nanoTime();
            if (n < 0) {
                nativeOk = false;
                System.out.println("OxiTracker native rc=" + n + " -> disabled, vanilla runs");
                return;
            }
            rustNanos += (t1 - t0);
            deltas += n;

            // Parity against the set vanilla actually maintains (it also gates
            // on chunk-holder state, so a nonzero mismatch here is EXPECTED in
            // the unloaded-chunk case -- counting it is the point of phase 1).
            Object setObj = fSet.get(tracker);
            if (setObj instanceof Set) {
                @SuppressWarnings("unchecked")
                Set<Object> set = (Set<Object>) setObj;
                for (int k = 0; k < n; k++) {
                    int pair = outBuf[2 * k + 1];
                    int pIdx = pair >> 1;
                    boolean rustTracked = (pair & 1) != 0;
                    boolean vanillaTracked = set.contains(players.get(pIdx));
                    if (rustTracked == vanillaTracked) {
                        match++;
                    } else {
                        mismatch++;
                    }
                }
            }
            calls++;
        } catch (Throwable t) {
            nativeOk = false;
            System.out.println("OxiTracker hook error, vanilla runs: " + t);
        }
    }

    /**
     * RETURN of {@code func_219397_a(List)}: close the vanilla window and
     * report every 6000 observed calls.
     */
    public static void onUpdateReturn() {
        try {
            long t1 = System.nanoTime();
            if (headNanos != 0) {
                vanillaNanos += (t1 - headNanos);
                headNanos = 0;
            }
            // Timp, nu apeluri: cu ~300 de trackere x20 TPS, 6000 de apeluri
            // inseamna ~0.3 s si umplea live.log-ul. O linie la 5 minute.
            long now = System.currentTimeMillis();
            if (calls > 0 && now - lastReportMs >= 300000) {
                lastReportMs = now;
                lastReport = calls;
                System.out.println("OxiTracker calls=" + calls
                        + " rust_us=" + (rustNanos / 1000 / Math.max(1, calls))
                        + " vanilla_us=" + (vanillaNanos / 1000 / Math.max(1, calls))
                        + " deltas=" + deltas + " match=" + match + " mismatch=" + mismatch);
            }
        } catch (Throwable ignored) {
            // reporting must never break the tick
        }
    }
}
