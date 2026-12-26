package ro.oxihybrid.item;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Puntea Java pentru kernelul Rust `item_stack` (native/kernels/item_stack).
 * | Semnaturile de mai jos SUNT ABI-ul: numele clasei + ordinea parametrilor
 * | definesc simbolul `Java_ro_oxihybrid_item_ItemStackMerge_plan`, iar Rust
 * | le declara aceeasi. O scriere diferita = `UnsatisfiedLinkError` la apel.
 * | Fiecare vector vine cu lungimea lui, ca la celelalte kerneluri batch.
 */
public final class ItemStackMerge {
    /** 0 = regulile vanilla (o fuziune pe entitate), 1 = cap mode ca la zItemStacker. */
    public static final int MODE_VANILLA = 0;
    public static final int MODE_CAP = 1;

    private ItemStackMerge() {
    }

    /** intoate numarul de fuziuni aplicate, sau cod negativ = ruleaza Java. */
    public static native int plan(double[] x, int xLen, double[] y, int yLen, double[] z, int zLen,
                                  double[] w, int wLen, double[] h, int hLen,
                                  int[] item, int itemLen, long[] tag, int tagLen,
                                  int[] age, int ageLen, byte[] alive, int aliveLen,
                                  int[] maxStack, int maxStackLen, int[] count, int countLen,
                                  int[] merged, int mergedLen, int mode);

    public static native int abiVersion();

    /**
     * Apelul pe care il foloseste hook-ul: refuza nativul inainte sa existe un
     * martor de ABI, ca sa nucada un `UnsatisfiedLinkError` in mijlocul tickului.
     * intoate -2 cand lib-ul nu e incarcat, -3 cand numarile nu bat.
     */
    public static int tryPlan(double[] x, double[] y, double[] z, double[] w, double[] h,
                              int[] item, long[] tag, int[] age, byte[] alive, int[] maxStack,
                              int[] count, int[] merged, int mode) {
        if (!NativeLibrary.isLoaded()) {
            return -2;
        }
        final int n = x.length;
        if (n == 0 || y.length != n || z.length != n || w.length != n || h.length != n
                || item.length != n || tag.length != n || age.length != n || alive.length != n
                || maxStack.length != n || count.length != n || merged.length != n) {
            return -3;
        }
        return plan(x, n, y, n, z, n, w, n, h, n, item, n, tag, n, age, n, alive, n,
                maxStack, n, count, n, merged, n, mode);
    }
}
