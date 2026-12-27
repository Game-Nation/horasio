package ro.oxihybrid.palette;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Puntea Java pentru kernelul #20 `palette_codec` (native/kernels/
 * palette_codec, luat DIN FerrumC, MIT).
 * | Semnatura de mai jos SUNT ABI-ul: numele clasei si ordinea parametrilor
 * | definesc simbolurile `Java_ro_oxihybrid_palette_PaletteCodec_*`, iar
 * | Rust declara aceleasi pozitii. O scriere diferita = UnsatisfiedLinkError
 * | — de aceea verify_jni_names.py le compara la fiecare push.
 * |
 * | Formatul e gandit fara alocari dupa incalzire: Java refoloseste
 * | long[]-urile (o valoare pe intrare la despachetare, packing 1.16.5
 * | fara span la impachetare). Cod negativ = propaga in Java.
 */
public final class PaletteCodec {
    private PaletteCodec() {
    }

    /** intoarce numarul de intrari scrise (>= 0) sau cod negativ. */
    public static native int unpackSection(long[] longs, int longsLen, int bits,
                                           long[] out, int outLen);

    /** intoarce numarul de longi scrisi (>= 0) sau cod negativ. */
    public static native int packSection(long[] values, int valuesLen, int bits,
                                         long[] out, int outLen);

    /** intoarce valoarea intrarii (>= 0) sau cod negativ. */
    public static native int getEntry(long[] longs, int longsLen, int bits, int idx);

    public static native int abiVersion();

    /**
     * Apelul pentru hook-uri: refuza nativul inainte sa existe un martor de
     * ABI, ca sa nu cada un UnsatisfiedLinkError in mijlocul unui sav.
     * -2 = lib-ul nu e incarcat, -6 = argumente lipsa/gresite,
     * -9 = lungimi care nu bat.
     */
    public static int tryUnpackSection(long[] longs, int bits, long[] out) {
        if (!NativeLibrary.isLoaded()) {
            return -2;
        }
        if (longs == null || out == null || bits <= 0 || bits > 16) {
            return -6;
        }
        if (out.length < longs.length) {
            return -9;
        }
        return unpackSection(longs, longs.length, bits, out, out.length);
    }

    /** intoarce -2/-6/-9 ca tryUnpack, valoarea (>= 0) la succes. */
    public static int tryGetEntry(long[] longs, int bits, int idx) {
        if (!NativeLibrary.isLoaded()) {
            return -2;
        }
        if (longs == null || bits <= 0 || bits > 16 || idx < 0) {
            return -6;
        }
        return getEntry(longs, longs.length, bits, idx);
    }
}
