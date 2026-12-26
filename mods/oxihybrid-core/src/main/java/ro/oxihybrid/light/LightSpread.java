package ro.oxihybrid.light;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Puntea Java pentru kernelul Rust `light_pool` (native/kernels/light_pool).
 * | Semnatura de mai jos SUNT ABI-ul: numele clasei si ordinea parametrilor
 * | definesc simbolul `Java_ro_oxihybrid_light_LightSpread_spreadSection`, iar
 * | Rust declara aceleasi pozitii. O scriere diferita = UnsatisfiedLinkError.
 * |
 * | Formatul e gandit sa nu aloce deloc in Java: un byte[4096] de niveluri si
 * | unul de opacitate per sectiune, tinute in cache-ul de sectiuni si redate
 * | la fiecare pas de lumina. Nivelele se intoarce in acelasi vector.
 * | Paralelismul vine din faptul ca fiecare thread de lighting isi are propria
 * | grila in Rust (thread_local), nu din impartirea unei grile pe threaduri.
 */
public final class LightSpread {
    /** o sectiune de 16x16x16 = 4096 de celule */
    public static final int CELLS = 4096;

    private LightSpread() {
    }

    /** intoate numarul de celule mutate (>= 0) sau cod negativ = propaga in Java. */
    public static native int spreadSection(byte[] level, int levelLen, byte[] opaque, int opaqueLen);

    public static native int abiVersion();

    /**
     * Apelul pe care il foloseste hook-ul: refuza nativul inainte sa existe un
     * martor de ABI, ca sa nu cada un UnsatisfiedLinkError in mijlocul tickului.
     * intoate -2 cand lib-ul nu e incarcat, -6 cand datele lips, -9 cand
     * numarile nu bat (sectiunea trebuie sa fie fix 4096 de celule).
     */
    public static int trySpread(byte[] level, byte[] opaque) {
        if (!NativeLibrary.isLoaded()) {
            return -2;
        }
        if (level == null || opaque == null) {
            return -6;
        }
        if (level.length != CELLS || opaque.length != CELLS) {
            return -9;
        }
        return spreadSection(level, level.length, opaque, opaque.length);
    }
}
