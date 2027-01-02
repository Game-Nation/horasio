package ro.oxihybrid.palette;

/**
 * rs-256/258 — ORACOLUL PUR JAVA pentru structurile de biți 1.16.5.
 *
 * <p>Verificarea hard „kernel vs oracol independent": același long[] real
 * e citit O DATĂ prin kernel (JNI) și O DATĂ prin matematica pură de aici,
 * iar rezultatele trebuie să fie bit-exact identice. Oracolul e scris de la
 * zero pe spec (wiki.vg / vanilla BitArray), fără să privească la codul
 * nativ — exact ca un test parității pe date REALE la sav.
 *
 * <p>Heightmap: 9 biți fără span (7 valori pe long, 37 longi × 256 intrări).
 * Paletă: bits 4..13, valuesPerLong = 64/bits, fără span.
 * Pur Java, zero alocări, testabil fără Minecraft și fără natives.
 */
public final class BitsOracle {
    private BitsOracle() {
    }

    /** Inaltimea la idx (0..255) din stocarea 9-bit/37-lungi, pur Java. */
    public static int readHeightEntry(long[] storage, int idx) {
        if (storage == null || storage.length != 37 || idx < 0 || idx >= 256) {
            return -6;
        }
        long word = storage[idx / 7];
        int shift = (idx % 7) * 9;
        return (int) ((word >>> shift) & 0x1FFL);
    }

    /** Intrarea de paleta la idx cu latimea data (4..13), pur Java. */
    public static int readPaletteEntry(long[] storage, int bits, int idx) {
        if (storage == null || storage.length == 0) {
            return -6;
        }
        if (bits < 4 || bits > 13) {
            return -6;
        }
        int vpl = 64 / bits;
        if (idx < 0 || idx >= vpl * storage.length) {
            return -6;
        }
        long word = storage[idx / vpl];
        int shift = (idx % vpl) * bits;
        int mask = (1 << bits) - 1;
        return (int) ((word >>> shift) & mask);
    }

    /**
     * Latimile posibile pentru o stocare de lungime data (4..13 biți).
     * len(bits) = ceil(4096 / floor(64/bits)); ambiguitatea 11/12 (ambele
     * 820 longi) se rezolva la runtime cu un citire kernel de proba.
     */
    public static int[] candidateBits(int storageLen) {
        int[] tmp = new int[10];
        int n = 0;
        for (int bits = 4; bits <= 13; bits++) {
            int vpl = 64 / bits;
            int len = (4096 + vpl - 1) / vpl;
            if (len == storageLen) {
                tmp[n++] = bits;
            }
        }
        int[] out = new int[n];
        System.arraycopy(tmp, 0, out, 0, n);
        return out;
    }
}
