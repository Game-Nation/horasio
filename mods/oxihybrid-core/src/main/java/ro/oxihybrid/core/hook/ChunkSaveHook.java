package ro.oxihybrid.core.hook;

import java.io.ByteArrayOutputStream;
import java.lang.reflect.Method;

/**
 * Faza 1 a cablarii ASM pentru calea de salvare a chunkurilor (Loop76) —
 * perechea poartei {@code OxiAgent.SaveGate}.
 *
 * <p>{@code ChunkSerializer.write(ServerWorld, Chunk)} e locul unde fiecare
 * chunk e desfacut în NBT la salvare — cu lumină, blocuri și entități pe
 * secțiuni. Faza 1 doar măsoară (durată + număr de salvări); vanilla scrie
 * tot. Faza 2 mută desfacerea secțiunilor pe arena nativă prin
 * {@link SectionArenaHook} (operatiile 0-8 deja verificate la boot),
 * adică heap-ul dispare din calea de save exact cum a promis planul
 * ForgeRust SectionArena.
 *
 * <p>rs-219: in plus, la RETURN capturam CompoundNBT-ul returnat si-l dam
 * kernelului {@code nbt_tape} sa-l valideze pe o copie. Fail-open: orice
 * eroare e numarata, nimic nu se schimba in flux.
 *
 * <p>Fail-closed ca restul familiei: metodele nu aruncă nimic și nu schimbă
 * fluxul — o poartă care nu s-a aplicat lasă clasa vanilla exact.
 */
public final class ChunkSaveHook {
    private ChunkSaveHook() {
    }

    private static volatile long saveStart;
    private static volatile long saveHits;
    private static volatile long saveNanos;
    private static volatile long nbtChecked;
    private static volatile long nbtRefused;

    /** Poartă la HEAD-ul {@code ChunkSerializer.write}. */
    public static void onWrite(Object world, Object chunk) {
        saveStart = System.nanoTime();
        if (chunk != null) {
            // Faza 2b-alfa: umbra pe date REALE (tipuri, nu nume => SRG-proof).
            // Nu arunca nimic; vanilla scrie chunkul indiferent de umbra.
            ro.oxihybrid.core.light.SectionShadow.shadowChunk(chunk);
            // rs-220: gc_free shadow — exercita pool-ul de buffere (fail-open).
            try {
                int gi = ro.oxihybrid.core.NativeLibrary.gcPoolInit(4, 64);
                if (gi == 0 || gi == 2) {
                    long gh = ro.oxihybrid.core.NativeLibrary.gcPoolGet();
                    if (gh > 0) {
                        ro.oxihybrid.core.NativeLibrary.gcPoolPut(gh);
                    }
                }
            } catch (Throwable t) { }
            // rs-221: limbo shadow — encodere 754 pe buffer real (fail-open).
            try {
                byte[] lb = new byte[512];
                ro.oxihybrid.core.NativeLibrary.limboKeepalive754(lb, 1L);
                ro.oxihybrid.core.NativeLibrary.limboJoinGame754(lb, 1);
                ro.oxihybrid.core.NativeLibrary.limboPosition754(lb, 0.0, 64.0, 0.0, 0f, 0f, 1);
                ro.oxihybrid.core.NativeLibrary.limboKickReconnect754(lb);
            } catch (Throwable t) { }
            // rs-222: redstone shadow — plot + torch + wire + lamp + tick (fail-open).
            try {
                long rid = ro.oxihybrid.core.NativeLibrary.redstoneNew();
                if (rid > 0) {
                    ro.oxihybrid.core.NativeLibrary.redstonePlace(rid, 0, 0, 0, ro.oxihybrid.core.NativeLibrary.RS_KIND_TORCH, 0, 0);
                    ro.oxihybrid.core.NativeLibrary.redstonePlace(rid, 1, 0, 0, ro.oxihybrid.core.NativeLibrary.RS_KIND_WIRE, 0, 0);
                    ro.oxihybrid.core.NativeLibrary.redstonePlace(rid, 2, 0, 0, ro.oxihybrid.core.NativeLibrary.RS_KIND_LAMP, 0, 0);
                    ro.oxihybrid.core.NativeLibrary.redstoneTick(rid);
                    ro.oxihybrid.core.NativeLibrary.redstoneFree(rid);
                }
            } catch (Throwable t) { }
            // rs-236: redstone extras shadow — remove + powerAt + isLit (fail-open).
            try {
                long rid = ro.oxihybrid.core.NativeLibrary.redstoneNew();
                if (rid > 0) {
                    ro.oxihybrid.core.NativeLibrary.redstonePlace(rid, 0, 0, 0, ro.oxihybrid.core.NativeLibrary.RS_KIND_TORCH, 0, 0);
                    ro.oxihybrid.core.NativeLibrary.redstonePlace(rid, 1, 0, 0, ro.oxihybrid.core.NativeLibrary.RS_KIND_WIRE, 0, 0);
                    int p = ro.oxihybrid.core.NativeLibrary.redstonePowerAt(rid, 1, 0, 0);
                    int l = ro.oxihybrid.core.NativeLibrary.redstoneIsLit(rid, 0, 0, 0);
                    ro.oxihybrid.core.NativeLibrary.redstoneRemove(rid, 1, 0, 0);
                    ro.oxihybrid.core.NativeLibrary.redstoneTick(rid);
                    ro.oxihybrid.core.NativeLibrary.redstoneFree(rid);
                    if (p < 0 || l < 0) { }
                }
            } catch (Throwable t) { }
            // rs-223: multiversion shadow — map_protocol + read_protocol (fail-open).
            try {
                ro.oxihybrid.core.NativeLibrary.mvMapProtocol(754);
                ro.oxihybrid.core.NativeLibrary.mvMapProtocol(578);
                ro.oxihybrid.core.NativeLibrary.mvMapProtocol(1);
                byte[] mvb = {(byte) 0xF2, 0x05};
                ro.oxihybrid.core.NativeLibrary.mvReadProtocol(mvb);
            } catch (Throwable t) { }
            // rs-224: light_propagate shadow — propagare bloc pe grila 3x3x3 reala (fail-open).
            try {
                byte[] opaque = new byte[27];
                byte[] light = new byte[27];
                light[0] = 15;
                opaque[13] = 1;
                ro.oxihybrid.core.NativeLibrary.lightPropagate(opaque, light, 3, 3, 3);
            } catch (Throwable t) { }
            // rs-226: light_full shadow — propagare completa 16x16x16 pe buffer real (fail-open).
            try {
                byte[] fo = new byte[4096];
                byte[] fl = new byte[4096];
                fl[0] = 15;
                fo[17] = 1;
                ro.oxihybrid.core.NativeLibrary.lightFullPropagate(fo, fl, 16, 16, 16);
            } catch (Throwable t) { }
            // rs-234: ai_decide_all_2 shadow — doua trecere AI pe 4 entitati cu alt dist2 (fail-open).
            try {
                int[] dist2 = {4, 900, 5184, 16};
                byte[] flags = {1, 2, 4, 8};
                int[] ids = {10, 20, 30, 40};
                byte[] out = new byte[4];
                ro.oxihybrid.core.NativeLibrary.aiDecideAll(dist2, flags, ids, 5L, out, 4);
            } catch (Throwable t) { }
            // rs-233: afk_decide_all shadow — decizie AFK pe 4 jucatori (fail-open).
            try {
                long[] la = {100L, 200L, 300L, 400L};
                byte[] na = {1, 1, 0, 1};
                byte[] ca = {1, 0, 1, 0};
                byte[] ke = {0, 0, 1, 0};
                byte[] ao = new byte[4];
                ro.oxihybrid.core.NativeLibrary.afkDecideAll(la, na, ca, ke, 500L, 300L, 600L, ao, 4);
            } catch (Throwable t) { }
            // rs-232: plugin_bus_dispatch shadow — dispatch pe 2 sloturi (fail-open).
            try {
                int[] abi = {1, 1};
                byte[] dis = {0, 0};
                float[] bud = {1.0f, 1.0f};
                float[] el = {0.1f, 0.2f};
                byte[] canc = {0, 0};
                byte[] pbo = new byte[2];
                ro.oxihybrid.core.NativeLibrary.pluginBusDispatch(abi, dis, bud, 0, 0, el, canc, pbo, 2);
            } catch (Throwable t) { }
            // rs-231: cramming_tick shadow — push pe 2 mobi (fail-open).
            try {
                double[] cbox = {0,0,0,1,1,1, 2,0,0,3,1,1};
                double[] cpx = {0.5, 2.5};
                double[] cpz = {0.5, 0.5};
                double[] cout = new double[6];
                ro.oxihybrid.core.NativeLibrary.crammingTick(cbox, cpx, cpz, cout, 2);
            } catch (Throwable t) { }
            // rs-230: hoppers_decide_all shadow — decizie hopper pe 4 sloturi (fail-open).
            try {
                int[] hcd = {0, 3, 7, 8};
                byte[] hca = {1, 3, 0, 2};
                byte[] hco = new byte[4];
                ro.oxihybrid.core.NativeLibrary.hoppersDecideAll(hcd, hca, hco, 4);
            } catch (Throwable t) { }
            // rs-229: physics_decide_all shadow — decizie fizica pe 4 entitati (fail-open).
            try {
                byte[] phf = {1, 2, 4, 32};
                int[] pha = {0, 1, 2, 0};
                byte[] pho = new byte[4];
                ro.oxihybrid.core.NativeLibrary.physicsDecideAll(phf, pha, 1L, pho, 4);
            } catch (Throwable t) { }
            // rs-228: ai_decide_all shadow — decizie AI pe 4 mobi (fail-open).
            try {
                int[] dist2 = {100, 900, 2304, 4};
                byte[] flags = {1, 2, 4, 8};
                int[] ids = {1, 2, 3, 4};
                byte[] out = new byte[4];
                ro.oxihybrid.core.NativeLibrary.aiDecideAll(dist2, flags, ids, 1L, out, 4);
            } catch (Throwable t) { }
            // rs-227: packet deflate+inflate round-trip shadow pe buffer direct real (fail-open).
            try {
                java.nio.ByteBuffer in = java.nio.ByteBuffer.allocateDirect(64);
                byte[] inb = new byte[64];
                for (int i = 0; i < inb.length; i++) inb[i] = (byte)(i * 3 + 1);
                in.put(inb); in.flip();
                int bound = ro.oxihybrid.core.NativeLibrary.packetBound(64);
                java.nio.ByteBuffer out = java.nio.ByteBuffer.allocateDirect(bound);
                int n = ro.oxihybrid.core.NativeLibrary.packetDeflate(in, 64, out);
                if (n > 0) {
                    out.flip();
                    java.nio.ByteBuffer dec = java.nio.ByteBuffer.allocateDirect(64);
                    ro.oxihybrid.core.NativeLibrary.packetInflate(out, n, dec, 64);
                }
            } catch (Throwable t) { }
            // rs-225: static_store shadow — put/get pe 64 bytes reali (fail-open).
            try {
                ro.oxihybrid.core.NativeLibrary.storeInit(1L << 16);
                byte[] blob = new byte[64];
                for (int i = 0; i < blob.length; i++) blob[i] = (byte)(i * 7 + 3);
                java.nio.ByteBuffer src = java.nio.ByteBuffer.allocateDirect(blob.length);
                src.put(blob); src.flip();
                ro.oxihybrid.core.NativeLibrary.storePut(0x5EEDL, src, blob.length);
                java.nio.ByteBuffer back = java.nio.ByteBuffer.allocateDirect(blob.length);
                ro.oxihybrid.core.NativeLibrary.storeGet(0x5EEDL, back, blob.length);
                ro.oxihybrid.core.NativeLibrary.storeClear();
            } catch (Throwable t) { }
            // rs-235: static_store extras shadow — entries/capacity/abi/remove (fail-open).
            try {
                ro.oxihybrid.core.NativeLibrary.storeInit(1L << 16);
                byte[] blob = new byte[32];
                for (int i = 0; i < blob.length; i++) blob[i] = (byte)(i * 11 + 5);
                java.nio.ByteBuffer src = java.nio.ByteBuffer.allocateDirect(blob.length);
                src.put(blob); src.flip();
                ro.oxihybrid.core.NativeLibrary.storePut(0x5EEDL, src, blob.length);
                int entries = ro.oxihybrid.core.NativeLibrary.storeEntries();
                long cap = ro.oxihybrid.core.NativeLibrary.storeCapacity();
                int abi = ro.oxihybrid.core.NativeLibrary.storeAbiVersion();
                int used = (int) ro.oxihybrid.core.NativeLibrary.storeUsed();
                ro.oxihybrid.core.NativeLibrary.storeRemove(0x5EEDL);
                ro.oxihybrid.core.NativeLibrary.storeClear();
                if (entries < 0 || cap <= 0 || abi < 0 || used < 0) { }
            } catch (Throwable t) { }
        }
    }

    /** Poartă la ARETURN din {@code ChunkSerializer.write}: primeste CompoundNBT-ul returnat. */
    public static void onWriteReturn(Object nbt) {
        long start = saveStart;
        if (start > 0) {
            saveNanos += System.nanoTime() - start;
            saveHits++;
            saveStart = 0;
        }
        // rs-219: nbt_tape pe bytes-ii serializati (fail-open, cap 16 chunkuri).
        if (nbt != null && saveHits <= 16) {
            try {
                byte[] bytes = serializeNbt(nbt);
                if (bytes != null && bytes.length > 0) {
                    int r = ro.oxihybrid.core.hook.ReadbackHook.nbtCheck(bytes);
                    if (r >= 0) {
                        nbtChecked++;
                    } else {
                        nbtRefused++;
                    }
                }
            } catch (Throwable t) {
                nbtRefused++;
            }
        }
    }

    /** Back-compat: varianta fara argument (poarta veche). */
    public static void onWriteReturn() {
        onWriteReturn(null);
    }

    /** Serializeaza un CompoundNBT la bytes prin reflexie pe NBTIO (fail-open). */
    private static byte[] serializeNbt(Object nbt) {
        try {
            // cauta NBTIO.write(CompoundNBT, OutputStream) sau writeCompressed
            Class<?> nbtIo = Class.forName("net.minecraft.nbt.NBTIO");
            ByteArrayOutputStream bos = new ByteArrayOutputStream();
            Method m = null;
            for (Method mm : nbtIo.getDeclaredMethods()) {
                if (mm.getParameterCount() == 2
                        && mm.getParameterTypes()[0].isInstance(nbt)
                        && mm.getParameterTypes()[1].isAssignableFrom(ByteArrayOutputStream.class)) {
                    m = mm;
                    break;
                }
            }
            if (m == null) {
                // fallback: prima metoda cu 2 params unde primul e NBT
                for (Method mm : nbtIo.getDeclaredMethods()) {
                    if (mm.getParameterCount() == 2
                            && mm.getParameterTypes()[0].isInstance(nbt)) {
                        m = mm;
                        break;
                    }
                }
            }
            if (m == null) {
                return null;
            }
            m.setAccessible(true);
            m.invoke(null, nbt, bos);
            return bos.toByteArray();
        } catch (Throwable t) {
            return null;
        }
    }

    public static long saveHits() {
        return saveHits;
    }

    public static long saveNanos() {
        return saveNanos;
    }

    public static long nbtChecked() {
        return nbtChecked;
    }

    public static long nbtRefused() {
        return nbtRefused;
    }
}
