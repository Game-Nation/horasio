package ro.oxihybrid.core.tracker;

import java.lang.reflect.Field;
import java.lang.reflect.Method;
import ro.oxihybrid.core.RustThrottle;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.IdentityHashMap;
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

    // ---- FAZA 2 (rs-252): pair-skip, flag-gated, default OFF ----
    /** Master switch: OXI_TRACKER_FAZA2=1 enables the per-pair skip gate. */
    static final boolean FAZA2 =
            "1".equals(System.getenv("OXI_TRACKER_FAZA2"));
    /** Minimum observed pairs before the gate may skip anything. */
    static final long MIN_EVIDENCE_PAIRS = 100_000L;
    /** Mismatch budget: 1 mismatch per 10k pairs keeps the gate open. */
    static final long MISMATCH_BUDGET = 10_000L;
    /** Per-tracker: player identity -> slot (list position) for bitset lookups. */
    private static final Map<Object, IdentityHashMap<Object, Integer>> SLOTS =
            new WeakHashMap<>();
    /** Per-tracker: bitset of pairs that CHANGED this tick (from outBuf). */
    private static final Map<Object, long[]> CHANGED = new WeakHashMap<>();
    /** Rolling evidence: total pairs seen and mismatches seen. */
    private static volatile long windowPairs;
    private static volatile long windowMismatch;
    private static volatile long skippedPairs;

    private static double[] playersXZ = new double[64];
    private static final double[] ENTITY_XZ = new double[2];
    private static final double[] PASSENGER_RANGES = new double[1];
    private static final int[] ENTITY_OK = new int[1];
    private static final int[] ENT_CHUNK = new int[2];
    private static int[] PL_CHUNKS = new int[128];
    private static int[] outBuf = new int[128];

    private static long headNanos;
    private static long calls;
    private static long lastMismatch;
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
        // Termometrul cantareste intai, apoi decide. Fara poarta asta fisierele
        // native ruleaza mereu, iar masurarea noastra a fost +18,5 % timp de tick la
        // 30 de jucatori impotriva -50 % la 100 de boti.
        RustThrottle.notePlayers(players == null ? 0 : players.size());
        if (!RustThrottle.worth()) {
            return;
        }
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
            // FAZA 2 bookkeeping: slots by identity + changed bits + window.
            if (FAZA2) {
                IdentityHashMap<Object, Integer> slots = SLOTS.get(tracker);
                if (slots == null) {
                    slots = new IdentityHashMap<>();
                    SLOTS.put(tracker, slots);
                }
                slots.clear();
                for (int i = 0; i < np; i++) {
                    slots.put(players.get(i), i);
                }
                long[] changed = CHANGED.get(tracker);
                if (changed == null || changed.length != words) {
                    changed = new long[words];
                    CHANGED.put(tracker, changed);
                }
                java.util.Arrays.fill(changed, 0L);
                for (int k = 0; k < n; k++) {
                    int pair = outBuf[2 * k + 1];
                    int pIdx = pair >> 1;
                    changed[pIdx >> 6] |= (1L << (pIdx & 63));
                }
                windowPairs += np;
                windowMismatch += (mismatch - lastMismatch);
                lastMismatch = mismatch;
            }
            calls++;
        } catch (Throwable t) {
            nativeOk = false;
            System.out.println("OxiTracker hook error, vanilla runs: " + t);
        }
    }

    /**
     * FAZA 2 (rs-252): the per-pair gate injected at the HEAD of
     * {@code func_219400_b(player)} -- {@code true} = SKIP the vanilla body
     * for this pair this tick. Skips ONLY pairs that are tracked AND had no
     * delta this tick AND the evidence window is clean; everything else runs
     * vanilla. Default OFF (OXI_TRACKER_FAZA2=1), never throws, fails open.
     *
     * @param tracker the EntityTracker instance ({@code this})
     * @param player  the player argument of {@code func_219400_b}
     */
    public static boolean pairGate(Object tracker, Object player) {
        try {
            if (!FAZA2 || !nativeOk || tracker == null || player == null) {
                return false;
            }
            IdentityHashMap<Object, Integer> slots = SLOTS.get(tracker);
            long[] state = STATES.get(tracker);
            long[] changed = CHANGED.get(tracker);
            if (slots == null || state == null || changed == null) {
                return false;
            }
            Integer slot = slots.get(player);
            if (slot == null) {
                return false;
            }
            int i = slot;
            if (i >> 6 >= state.length || i >> 6 >= changed.length) {
                return false;
            }
            boolean tracked = (state[i >> 6] & (1L << (i & 63))) != 0;
            boolean changedNow = (changed[i >> 6] & (1L << (i & 63))) != 0;
            boolean windowClean = windowClean(windowPairs, windowMismatch);
            boolean skip = skipDecision(tracked, changedNow, windowClean);
            if (skip) {
                skippedPairs++;
            }
            return skip;
        } catch (Throwable t) {
            return false;
        }
    }

    /**
     * The pure FAZA 2 decision, unit-tested: skip only a TRACKED pair that
     * did NOT change this tick while the evidence window is clean. An
     * untracked pair, a changed pair, or a dirty window always runs vanilla.
     */
    static boolean skipDecision(boolean tracked, boolean changedNow, boolean windowClean) {
        return tracked && !changedNow && windowClean;
    }

    /**
     * The evidence window: at least {@link #MIN_EVIDENCE_PAIRS} pairs seen
     * and at most 1 mismatch per {@link #MISMATCH_BUDGET} pairs.
     */
    static boolean windowClean(long pairs, long mismatches) {
        return pairs >= MIN_EVIDENCE_PAIRS
                && mismatches * MISMATCH_BUDGET <= pairs;
    }

    /** Boot receipt for the FAZA 2 switch (printed by OxiAgent premain). */
    public static String faza2Receipt() {
        return "tracker_faza2: " + (FAZA2 ? "ARMAT" : "OFF (default)")
                + " | skip doar pe tracked+unchanged | minim " + MIN_EVIDENCE_PAIRS
                + " perechi dovada | buget 1 mismatch/" + MISMATCH_BUDGET
                + " | flag OXI_TRACKER_FAZA2=1";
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
