package ro.oxihybrid.core.light;

import org.junit.jupiter.api.Test;

import java.lang.reflect.Field;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * rs-256/257/258 — teste pure pentru cele trei piese FAZA 2 lumina:
 * oracolul pur de biti, poarta de flip (fereastra+flag) si contractele
 * umbrelor. Fara Minecraft si fara natives. Testul calculeaza, nu
 * hardcodeaza.
 */
class LightFaza2Test {

    private static long[] packHeightEntries(int[] values) {
        long[] out = new long[37];
        for (int i = 0; i < 256 && i < values.length; i++) {
            int word = i / 7;
            int shift = (i % 7) * 9;
            out[word] |= (values[i] & 0x1FFL) << shift;
        }
        return out;
    }

    @Test
    void heightOracleMatchesKnownVectors() {
        int[] values = new int[256];
        for (int i = 0; i < 256; i++) {
            values[i] = (i * 11 + 7) & 0x1FF;
        }
        long[] storage = packHeightEntries(values);
        assertEquals(37, storage.length, "9 biti, 7 valori pe long => 37 longi");
        for (int i = 0; i < 256; i++) {
            assertEquals(values[i], ro.oxihybrid.palette.BitsOracle.readHeightEntry(storage, i),
                    "inaltimea " + i + " trebuie sa iasa identic din oracol");
        }
    }

    @Test
    void heightOracleRejectsWrongShapes() {
        assertEquals(-6, ro.oxihybrid.palette.BitsOracle.readHeightEntry(null, 0));
        assertEquals(-6, ro.oxihybrid.palette.BitsOracle.readHeightEntry(new long[36], 0));
        assertEquals(-6, ro.oxihybrid.palette.BitsOracle.readHeightEntry(new long[37], 256));
    }

    @Test
    void paletteOracleReadsEveryWidth() {
        for (int bits = 4; bits <= 13; bits++) {
            int vpl = 64 / bits;
            int len = (4096 + vpl - 1) / vpl;
            long[] storage = new long[len];
            int mask = (1 << bits) - 1;
            for (int idx = 0; idx < 64; idx++) {
                int val = (idx * 13 + 5) & mask;
                int word = idx / vpl;
                int shift = (idx % vpl) * bits;
                storage[word] |= ((long) val) << shift;
                assertEquals(val, ro.oxihybrid.palette.BitsOracle.readPaletteEntry(storage, bits, idx),
                        "paleta " + bits + " biti, intrarea " + idx + " trebuie sa iasa identic");
            }
        }
    }

    @Test
    void candidateBitsSolveStorageLength() {
        assertEquals(1, ro.oxihybrid.palette.BitsOracle.candidateBits(256).length);
        assertEquals(4, ro.oxihybrid.palette.BitsOracle.candidateBits(256)[0]);
        assertEquals(1, ro.oxihybrid.palette.BitsOracle.candidateBits(1024).length);
        assertEquals(13, ro.oxihybrid.palette.BitsOracle.candidateBits(1024)[0]);
        assertEquals(2, ro.oxihybrid.palette.BitsOracle.candidateBits(820).length,
                "820 longi = ambiguitatea 11/12 (rezolvata cu citire kernel de proba)");
        assertEquals(0, ro.oxihybrid.palette.BitsOracle.candidateBits(37).length);
    }

    @Test
    void windowCleanNeedsMinimumEvidenceAndBudget() {
        assertFalse(LightFaza2Gate.windowClean(99_999, 0), "sub minim = nu");
        assertTrue(LightFaza2Gate.windowClean(100_000, 0), "minim cu zero mismatch = da");
        assertTrue(LightFaza2Gate.windowClean(100_000, 10), "1/10000 exact la buget = da");
        assertFalse(LightFaza2Gate.windowClean(100_000, 11), "peste buget = nu");
        assertFalse(LightFaza2Gate.windowClean(1_000_000, 101), "mismatch peste buget la orice scara = nu");
    }

    @Test
    void flipNeedsFlagAndCleanWindow() {
        assertFalse(LightFaza2Gate.canFlip(100_000, 0),
                "flag default OFF: niciun flip chiar cu fereastra curata");
    }

    @Test
    void gatesReceiptNamesLimitsAndFailOpen() {
        String r = LightFaza2Gate.receipt();
        assertTrue(r.contains("OFF (default"), "receipt spune explicit: default OFF");
        assertTrue(r.contains("100000"), "minimul in receipt");
        assertTrue(r.contains("1 mismatch/10000"), "bugetul in receipt");
        assertFalse(LightFaza2Gate.receipt().contains("null"));
    }

    @Test
    void shadowsAreSilentAndHonestWithoutNatives() throws Exception {
        long hc = (long) LightParityShadow.class.getDeclaredField("chunksSeen").getLong(null);
        LightParityShadow.onChunkSave(null);
        HeightMapParityShadow.onChunkSave(null);
        HeightMapParityShadow.onChunkSave(new Object());
        long hc2 = (long) LightParityShadow.class.getDeclaredField("chunksSeen").getLong(null);
        assertEquals(hc, hc2, "null chunk nu misora contoarele");
        String h = HeightMapParityShadow.receipt();
        assertTrue(h.contains("spectator"), "heightmap: spectator in receipt");
        assertTrue(h.contains("harti 0"), "fara natives: nicio harta procesata");
        assertTrue(LightParityShadow.receipt().contains("oracol pur"), "rs-256 in receipt");
    }

    @Test
    void constantsAreHonest() throws Exception {
        Field cap = HeightMapParityShadow.class.getDeclaredField("CAP");
        cap.setAccessible(true);
        assertEquals(8, cap.getInt(null));
        Field mp = HeightMapParityShadow.class.getDeclaredField("MAPS_PER_CHUNK");
        mp.setAccessible(true);
        assertEquals(2, mp.getInt(null));
        Field pe = LightParityShadow.class.getDeclaredField("PALETTE_ENTRIES_PER_SECTION");
        pe.setAccessible(true);
        assertEquals(64, pe.getInt(null));
        Field me = LightFaza2Gate.class.getDeclaredField("MIN_EVIDENCE");
        me.setAccessible(true);
        assertEquals(100_000L, me.getLong(null));
    }
}
