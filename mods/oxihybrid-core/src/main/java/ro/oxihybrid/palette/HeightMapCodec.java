package ro.oxihybrid.palette;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Puntea Java pentru kernelul #21 `heightmap_codec` (native/kernels/
 * heightmap_codec; regulile din FerrumC/BeichenMC, header Apache-2.0).
 * | ABI: numele clasei + ordinea parametrilor definesc simbolurile
 * | `Java_ro_oxihybrid_palette_HeightMapCodec_*`. verify_jni_names.py le
 * | compara automat la fiecare push.
 * | Format 1.16.5: 7 harti x 256 inaltimi, 9 biti fara span (7 valori pe
 * | long, 37 longi). Zero alocari dupa incalzire; cod negativ = propaga.
 */
public final class HeightMapCodec {
    private HeightMapCodec() {
    }

    /** intoarce numarul de valori scrise (256) sau cod negativ. */
    public static native int unpackMap(long[] longs, int longsLen, long[] out, int outLen);

    /** intoarce numarul de longi scrisi (37) sau cod negativ. */
    public static native int packMap(long[] values, int valuesLen, long[] out, int outLen);

    /** intoarce inaltimea (0..511) sau cod negativ. */
    public static native int getHeight(long[] longs, int longsLen, int idx);

    public static native int abiVersion();

    /** guardat ca tryGetEntry la kernelul #20: -2/-6/-9, inaltimea la succes. */
    public static int tryGetHeight(long[] longs, int idx) {
        if (!NativeLibrary.isLoaded()) {
            return -2;
        }
        if (longs == null || idx < 0 || idx >= 256) {
            return -6;
        }
        return getHeight(longs, longs.length, idx);
    }
}
