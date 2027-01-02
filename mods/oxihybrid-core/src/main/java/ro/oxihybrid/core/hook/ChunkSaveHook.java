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
 * <p>rs-238: acelasi NBT real alimenteaza acum si {@code redstone} prin
 * {@link ro.oxihybrid.core.redstone.RedstoneShadow#onChunkNbt(Object)}
 * (paleta reala -> lume kernel -> tick -> sonde), iar exercitatorii
 * sintetici rs-220..rs-235 s-au mutat la boot in {@code BootExercisers}
 * -- pe calea de save raman doar umbrele care consuma date REALE.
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

            // rs-255: FAZA 2 beta — integrity-shadow light_full pe TOATE
            // nibble-urile reale (solid-box nop identity). Spectator,
            // fail-open, cap propriu; vanilla nu primeste nimic inapoi.
            try {
                ro.oxihybrid.core.light.LightParityShadow.onChunkSave(chunk);
            } catch (Throwable t) {
                // numarat in clasa; sav-ul vanilla continua indiferent
            }

            // rs-258: FAZA 2 heightmap — kernel unpackMap vs oracol pur pe
            // hartile reale (bit-exact). Spectator, fail-open, cap propriu.
            try {
                ro.oxihybrid.core.light.HeightMapParityShadow.onChunkSave(chunk);
            } catch (Throwable t) {
                // numarat in clasa; sav-ul vanilla continua indiferent
            }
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
        // rs-238: acelasi graph real -> redstone shadow (paleta reala, pozitii
        // reale, tick kernel, sonde isLit/powerAt). Ambele sub acelasi cap 16.
        if (nbt != null && saveHits <= 16) {
            try {
                ro.oxihybrid.core.redstone.RedstoneShadow.onChunkNbt(nbt);
            } catch (Throwable t) {
                nbtRefused++;
            }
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
