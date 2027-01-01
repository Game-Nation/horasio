package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Boot exercisers: the synthetic one-shot calls that used to live in
 * {@code ChunkSaveHook.onWrite} and ran on EVERY chunk save.
 *
 * <p><b>Why they moved.</b> rs-220..rs-235 added one shadow block per kernel
 * to the save gate. Each block is a fixed synthetic input -- the same bytes,
 * the same plot, the same two slots -- so running it per save bought nothing
 * after the first pass proved the symbols bind, but it cost real allocations
 * on the save path every time (two 4 KiB arrays, direct buffers, a pool
 * init). The boot self-test is the right place for "do the symbols answer":
 * once per process, on the JVM's startup thread, where cost is free.
 *
 * <p><b>What stays on the save path.</b> Only call-sites that consume REAL
 * data: {@code SectionShadow.shadowChunk} (light on real nibbles) and
 * {@code RedstoneShadow.onChunkNbt} (rs-238, real palette). Synthetic
 * exercise belongs here; real shadow belongs on the path. That is the line.
 *
 * <p>Fail-open like everything else: any throw is caught and counted in the
 * returned note; nothing here can stop a boot or a save.
 */
public final class BootExercisers {
    private BootExercisers() {
    }

    private static volatile long runs;

    /**
     * Runs every synthetic exerciser once. Returns a compact note for the
     * boot receipt; never throws.
     */
    public static String run() {
        runs++;
        int ok = 0;
        int failed = 0;
        // rs-220: gc_free -- pool init + get/put. (The production pool is
        // armed first by GcPoolBoot; this small init is refused with code 2
        // when it exists, and the get/put below exercises THAT pool.)
        ok += exerciser("gc_free", () -> {
            int gi = NativeLibrary.gcPoolInit(4, 64);
            if (gi == 0 || gi == 2) {
                long gh = NativeLibrary.gcPoolGet();
                if (gh > 0) {
                    NativeLibrary.gcPoolPut(gh);
                }
            }
        });
        // rs-221: limbo -- the four 754 encoders on a real buffer.
        ok += exerciser("limbo", () -> {
            byte[] lb = new byte[512];
            NativeLibrary.limboKeepalive754(lb, 1L);
            NativeLibrary.limboJoinGame754(lb, 1);
            NativeLibrary.limboPosition754(lb, 0.0, 64.0, 0.0, 0f, 0f, 1);
            NativeLibrary.limboKickReconnect754(lb);
        });
        // rs-222: redstone -- plot + torch + wire + lamp + tick + free.
        ok += exerciser("redstone", () -> {
            long rid = NativeLibrary.redstoneNew();
            if (rid > 0) {
                NativeLibrary.redstonePlace(rid, 0, 0, 0, NativeLibrary.RS_KIND_TORCH, 0, 0);
                NativeLibrary.redstonePlace(rid, 1, 0, 0, NativeLibrary.RS_KIND_WIRE, 0, 0);
                NativeLibrary.redstonePlace(rid, 2, 0, 0, NativeLibrary.RS_KIND_LAMP, 0, 0);
                NativeLibrary.redstoneTick(rid);
                NativeLibrary.redstoneFree(rid);
            }
        });
        // rs-223: multiversion -- map three protocols + one read.
        ok += exerciser("multiversion", () -> {
            NativeLibrary.mvMapProtocol(754);
            NativeLibrary.mvMapProtocol(578);
            NativeLibrary.mvMapProtocol(1);
            byte[] mvb = {(byte) 0xF2, 0x05};
            NativeLibrary.mvReadProtocol(mvb);
        });
        // rs-224: light_propagate on a 3x3x3 grid.
        ok += exerciser("light_propagate", () -> {
            byte[] opaque = new byte[27];
            byte[] light = new byte[27];
            light[0] = 15;
            opaque[13] = 1;
            NativeLibrary.lightPropagate(opaque, light, 3, 3, 3);
        });
        // rs-226: light_full on a full 16x16x16 section.
        ok += exerciser("light_full", () -> {
            byte[] fo = new byte[4096];
            byte[] fl = new byte[4096];
            fl[0] = 15;
            fo[17] = 1;
            NativeLibrary.lightFullPropagate(fo, fl, 16, 16, 16);
        });
        // rs-234: ai_decide_all, two passes with different dist2.
        ok += exerciser("ai_decide", () -> {
            int[] dist2 = {4, 900, 5184, 16};
            byte[] flags = {1, 2, 4, 8};
            int[] ids = {10, 20, 30, 40};
            byte[] out = new byte[4];
            NativeLibrary.aiDecideAll(dist2, flags, ids, 5L, out, 4);
        });
        // rs-248: ai_decide v2 — A* plan on an 8x8 open grid (boot 1x).
        ok += exerciser("ai_astar", () -> {
            int[] grid = new int[64];
            int[] coords = {1, 1, 6, 6};
            int[] out = new int[64];
            int rc = NativeLibrary.aiAstarPlan(grid, coords, out, 8, 8);
            if (rc <= 0) {
                throw new IllegalStateException("ai_astar rc=" + rc);
            }
        });
        // rs-233: afk_decide_all.
        ok += exerciser("afk_decide", () -> {
            long[] la = {100L, 200L, 300L, 400L};
            byte[] na = {1, 1, 0, 1};
            byte[] ca = {1, 0, 1, 0};
            byte[] ke = {0, 0, 1, 0};
            byte[] ao = new byte[4];
            NativeLibrary.afkDecideAll(la, na, ca, ke, 500L, 300L, 600L, ao, 4);
        });
        // rs-232: plugin_bus_dispatch on two slots.
        ok += exerciser("plugin_bus", () -> {
            int[] abi = {1, 1};
            byte[] dis = {0, 0};
            float[] bud = {1.0f, 1.0f};
            float[] el = {0.1f, 0.2f};
            byte[] canc = {0, 0};
            byte[] pbo = new byte[2];
            NativeLibrary.pluginBusDispatch(abi, dis, bud, 0, 0, el, canc, pbo, 2);
        });
        // rs-231: cramming_tick on two mobs.
        ok += exerciser("cramming", () -> {
            double[] cbox = {0, 0, 0, 1, 1, 1, 2, 0, 0, 3, 1, 1};
            double[] cpx = {0.5, 2.5};
            double[] cpz = {0.5, 0.5};
            double[] cout = new double[6];
            NativeLibrary.crammingTick(cbox, cpx, cpz, cout, 2);
        });
        // rs-230: hoppers_decide_all.
        ok += exerciser("hoppers", () -> {
            int[] hcd = {0, 3, 7, 8};
            byte[] hca = {1, 3, 0, 2};
            byte[] hco = new byte[4];
            NativeLibrary.hoppersDecideAll(hcd, hca, hco, 4);
        });
        // rs-229: physics_decide_all.
        ok += exerciser("physics", () -> {
            byte[] phf = {1, 2, 4, 32};
            int[] pha = {0, 1, 2, 0};
            byte[] pho = new byte[4];
            NativeLibrary.physicsDecideAll(phf, pha, 1L, pho, 4);
        });
        // rs-228: ai_decide_all (first pass shape, kept for parity with the
        // original per-save exerciser set).
        ok += exerciser("ai_decide_1", () -> {
            int[] dist2 = {100, 900, 2304, 4};
            byte[] flags = {1, 2, 4, 8};
            int[] ids = {1, 2, 3, 4};
            byte[] out = new byte[4];
            NativeLibrary.aiDecideAll(dist2, flags, ids, 1L, out, 4);
        });
        // rs-227: packet deflate+inflate round trip on direct buffers.
        ok += exerciser("packet_zlib", () -> {
            java.nio.ByteBuffer in = java.nio.ByteBuffer.allocateDirect(64);
            byte[] inb = new byte[64];
            for (int i = 0; i < inb.length; i++) {
                inb[i] = (byte) (i * 3 + 1);
            }
            in.put(inb);
            in.flip();
            int bound = NativeLibrary.packetBound(64);
            java.nio.ByteBuffer out = java.nio.ByteBuffer.allocateDirect(bound);
            int n = NativeLibrary.packetDeflate(in, 64, out);
            if (n > 0) {
                out.flip();
                java.nio.ByteBuffer dec = java.nio.ByteBuffer.allocateDirect(64);
                NativeLibrary.packetInflate(out, n, dec, 64);
            }
        });
        // rs-225 + rs-235: static_store put/get/remove + ABI surface.
        ok += exerciser("static_store", () -> {
            NativeLibrary.storeInit(1L << 16);
            byte[] blob = new byte[64];
            for (int i = 0; i < blob.length; i++) {
                blob[i] = (byte) (i * 7 + 3);
            }
            java.nio.ByteBuffer src = java.nio.ByteBuffer.allocateDirect(blob.length);
            src.put(blob);
            src.flip();
            NativeLibrary.storePut(0x5EEDL, src, blob.length);
            int entries = NativeLibrary.storeEntries();
            long cap = NativeLibrary.storeCapacity();
            int abi = NativeLibrary.storeAbiVersion();
            int used = (int) NativeLibrary.storeUsed();
            java.nio.ByteBuffer back = java.nio.ByteBuffer.allocateDirect(blob.length);
            NativeLibrary.storeGet(0x5EEDL, back, blob.length);
            NativeLibrary.storeRemove(0x5EEDL);
            NativeLibrary.storeClear();
            if (entries < 0 || cap <= 0 || abi < 0 || used < 0) {
                throw new IllegalStateException("static_store ABI negativ");
            }
        });
        if (ok == 0 && failedCount == 0) {
            // Native library absent: every exerciser skipped itself. Say so.
            return "; boot-exercisers: sariti (nativul nu e incarcat)";
        }
        return "; boot-exercisers: " + ok + " ok, " + failedCount + " picate (1 rulare/boot)";
    }

    private static volatile long failedCount;

    @FunctionalInterface
    private interface Exerciser {
        void run() throws Throwable;
    }

    private static int exerciser(String name, Exerciser e) {
        try {
            if (!NativeLibrary.isLoaded()) {
                return 0;
            }
            e.run();
            return 1;
        } catch (Throwable t) {
            failedCount++;
            return 0;
        }
    }

    public static long runs() {
        return runs;
    }
}
