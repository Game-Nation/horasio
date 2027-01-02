package ro.oxihybrid.core.light;

import org.junit.jupiter.api.Test;

import java.lang.reflect.Field;
import java.util.Arrays;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * rs-255 — teste pure pentru integrity-shadow-ul luminii (FAZA 2 beta).
 * Fara Minecraft si fara natives: doar logica pura (unpack/pack/compare)
 * si contractul receipt-ului. Regula casei: testul calculeaza, nu hardcodeaza.
 */
class LightParityTest {

    private static final int LEVELS = 4096;
    private static final int NIBBLE_BYTES = 2048;

    private static byte[] nibbleFor(int[] levels) {
        byte[] nib = new byte[NIBBLE_BYTES];
        for (int i = 0; i < LEVELS; i++) {
            int v = levels[i] & 0xF;
            if ((i & 1) == 0) {
                nib[i >> 1] = (byte) (nib[i >> 1] | v);
            } else {
                nib[i >> 1] = (byte) (nib[i >> 1] | (v << 4));
            }
        }
        return nib;
    }

    @Test
    void unpackRoundTripsThroughPack() {
        int[] levels = new int[LEVELS];
        for (int i = 0; i < LEVELS; i++) {
            levels[i] = (i * 7 + (i >> 3)) & 0xF;
        }
        byte[] nib = nibbleFor(levels);
        byte[] out = new byte[LEVELS];
        LightParityShadow.unpack(nib, out);
        byte[] repacked = LightParityShadow.pack(out);
        assertTrue(Arrays.equals(nib, repacked),
                "unpack->pack trebuie sa fie identitatea pe nibble-ul 4-bit");
        for (int i = 0; i < LEVELS; i++) {
            assertEquals(levels[i], out[i] & 0xF, "celula " + i + " trebuie sa iasa la fel");
        }
    }

    @Test
    void compareSameCountsIdenticalFields() {
        byte[] a = new byte[LEVELS];
        byte[] b = new byte[LEVELS];
        for (int i = 0; i < LEVELS; i++) {
            a[i] = (byte) (i & 0xF);
            b[i] = (byte) (i & 0xF);
        }
        assertEquals(LEVELS, LightParityShadow.compareSame(a, b),
                "campuri identice => toate cele 4096 celule egale");
        b[17] = (byte) ((b[17] + 1) & 0xF);
        assertEquals(LEVELS - 1, LightParityShadow.compareSame(a, b),
                "o singura celula diferita => exact 4095 egale");
        assertNotEquals(LightParityShadow.compareSame(a, b), LEVELS);
    }

    @Test
    void solidBoxIsFilledWithFullOpacity() throws Exception {
        Field f = LightParityShadow.class.getDeclaredField("SOLID");
        f.setAccessible(true);
        byte[] solid = (byte[]) f.get(null);
        assertEquals(LEVELS, solid.length);
        int full = 0;
        for (byte v : solid) {
            if ((v & 0xF) == 15) {
                full++;
            }
        }
        assertEquals(LEVELS, full,
                "cutia solida = 15 peste tot (propagarea trebuie sa fie NOP pe loc)");
    }

    @Test
    void limitsAreHonestConstants() throws Exception {
        assertEquals(8, LightParityShadow.class.getDeclaredField("CAP").getInt(null));
        assertEquals(4, LightParityShadow.class.getDeclaredField("SECTIONS_PER_CHUNK").getInt(null));
    }

    @Test
    void receiptNamesLimitsAndSpectatorPromise() {
        String r = LightParityShadow.receipt();
        assertTrue(r.contains("light_faza2"), "receipt incepe cu numele fazei");
        assertTrue(r.contains("spectator"), "promisiunea: nimic nu se intoarce in world");
        assertTrue(r.contains("byte-identic"), "verificarea hard: nop-solid-box");
        assertTrue(r.contains("cap 8 chunkuri x 4 sectiuni"), "limitele reale in receipt");
        assertTrue(r.contains("rs-257"), "urmatorul pas numit, nu ascuns");
        assertTrue(r.contains("oracol pur"), "rs-256: paleta prin kernel vs oracol, in receipt");
        assertFalse(r.contains("null"), "niciun null scapat in text");
    }

    @Test
    void onChunkSaveIsSilentWithoutNatives() {
        // in test-env nu exista natives => poarta trebuie sa iasa pe loc,
        // fara exceptie, fara sa mistris contoarele.
        long before = 0;
        LightParityShadow.onChunkSave(null);
        LightParityShadow.onChunkSave(new Object());
        String r = LightParityShadow.receipt();
        assertTrue(r.contains("nibble-uri 0"), "fara natives: niciun nibble checkat");
        assertTrue(r.contains("bytes 0"), "fara natives: niciun byte comparat");
        assertTrue(before == 0);
    }
}
