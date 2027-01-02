package ro.oxihybrid.core.nav;

import ro.oxihybrid.core.NativeLibrary;

import java.lang.reflect.Field;

/**
 * rs-259 — FAZA 1 Navigator: paritatea A* hard pe drumurile REALE.
 *
 * <p>La fiecare pas de AI (ancorat in {@code MobAiStepMixin} — poarta
 * dovedita live), extragem drumul curent al mobului dupa TIP (SRG-proof:
 * MobEntity -> navigator(PathNavigate) -> path(Path) -> PathPoint[]; pe
 * Forge 1.16.5 CLASELE au nume oficiale, doar campurile sunt field_*),
 * si construim o grila unde SINGURELE celule mergabile sunt celulele
 * drumului vanilla (coridor). Când drumul e PUR ORTOGONAL (fiecare pas
 * sare exact 1 in x sau z), coridorul are o SINGURA ruta — kernelul
 * {@code aiAstarPlan} trebuie sa o gaseasca IDENTICA (aceeasi lungime,
 * aceleasi celule, start-first). Orice diferenta = mismatch contorizat
 * (spectator). Drumurile cu pasi diagonali sunt numarate si sarite onest
 * (regula de colturi a kernelului le poate taia — nu e verdict acolo).
 *
 * <p>Nimic nu se intoarce in world. Fail-open, cap strict. Receipt in
 * stilul casei.
 */
public final class NavigatorShadow {
    private NavigatorShadow() {
    }

    /** cate drumuri verificam maximum (esantion, nu tot fluxul). */
    public static final int CAP = 64;

    /** grupam: 1 din 16 pasi de AI verifica un drum (cost control). */
    public static final int SAMPLE = 16;

    /** limita kernelului: grile > 4096 celule sunt refuzate (ERR_BOUNDS). */
    public static final int MAX_CELLS = 4096;

    private static volatile long aiStepsSeen;
    private static volatile long pathsSeen;
    private static volatile long pathsChecked;
    private static volatile long pathsDiagSkipped;
    private static volatile long pathsMatched;
    private static volatile long pathsMismatched;
    private static volatile long kernelRefused;
    private static volatile long tooBig;
    private static volatile long fails;
    private static volatile long nanos;

    private static volatile boolean resolved;
    private static volatile boolean resolveFailed;
    private static Field navField;

    /** Numara si imbraca orice eroare: umbra nu poate rupe un pas de AI. */
    static void noteFail(Throwable t) {
        fails++;
    }

    /** contoare (PUR citire, pentru receipt si gate). */
    public static long pathsChecked() {
        return pathsChecked;
    }

    public static long pathsMismatched() {
        return pathsMismatched;
    }

    /** Poarta chemata din MobAiStepMixin (fail-open). */
    public static void onAiStep(Object mob) {
        if (mob == null) {
            return;
        }
        try {
            if (pathsSeen >= CAP || !NativeLibrary.isLoaded()) {
                return;
            }
            aiStepsSeen++;
            if ((aiStepsSeen & (SAMPLE - 1)) != 0) {
                return;
            }
            long t0 = System.nanoTime();
            try {
                Object nav = navigatorOf(mob);
                if (nav == null) {
                    return;
                }
                Object path = firstFieldOfType(nav,
                        Class.forName("net.minecraft.pathfinding.Path"));
                if (path == null) {
                    return;
                }
                PathPointData data = pointsOf(path);
                if (data == null || data.n < 2) {
                    return;
                }
                pathsSeen++;
                checkPath(data);
            } finally {
                nanos += System.nanoTime() - t0;
            }
        } catch (Throwable t) {
            noteFail(t);
        }
    }

    /** navigator = primul camp de tip PathNavigate din clasamentul mobului. */
    private static Object navigatorOf(Object mob) throws IllegalAccessException {
        if (resolved) {
            if (navField == null) {
                return null;
            }
            return navField.get(mob);
        }
        if (resolveFailed) {
            return null;
        }
        try {
            Field found = fieldOfType(mob, "net.minecraft.pathfinding.PathNavigate");
            navField = found;
            resolved = true;
            return (found != null) ? found.get(mob) : null;
        } catch (Throwable t) {
            resolveFailed = true;
            noteFail(t);
            return null;
        }
    }

    /** cauta recursiv (super-clase) primul camp de tipul cu numele dat. */
    private static Field fieldOfType(Object holder, String typeName) {
        try {
            Class<?> target = Class.forName(typeName);
            for (Class<?> c = holder.getClass(); c != null; c = c.getSuperclass()) {
                for (Field f : c.getDeclaredFields()) {
                    if (f.getType() == target) {
                        f.setAccessible(true);
                        return f;
                    }
                }
            }
        } catch (Throwable t) {
            noteFail(t);
        }
        return null;
    }

    /** primul camp de tipul dat (pe obiectul dat), SRG-proof. */
    private static Object firstFieldOfType(Object holder, Class<?> type) {
        try {
            for (Class<?> c = holder.getClass(); c != null; c = c.getSuperclass()) {
                for (Field f : c.getDeclaredFields()) {
                    if (f.getType() == type) {
                        f.setAccessible(true);
                        return f.get(holder);
                    }
                }
            }
        } catch (Throwable t) {
            noteFail(t);
        }
        return null;
    }

    /** recipientul pur pentru punctele unui drum real. */
    static final class PathPointData {
        final int n;
        final int[] x;
        final int[] z;
        PathPointData(int[] x, int[] z) {
            this.n = Math.min(x.length, z.length);
            this.x = x;
            this.z = z;
        }
    }

    /**
     * Punctele reale: PathPoint[] dupa TIP; x/z din campurile int ale
     * fiecarui punct, in ORDINEA DE DECLARARE (x, y, z sunt primele trei
     * campuri int oficiale ale PathPoint). Umidor la drift: daca numarul
     * de campuri int e sub 3, intoarce null (onest, contorizat la erori).
     */
    private static PathPointData pointsOf(Object path) {
        try {
            Class<?> ppCls = Class.forName("net.minecraft.pathfinding.PathPoint");
            Object[] pts = null;
            for (Class<?> c = path.getClass(); c != null && pts == null; c = c.getSuperclass()) {
                for (Field f : c.getDeclaredFields()) {
                    if (f.getType().isArray() && f.getType().getComponentType() == ppCls) {
                        f.setAccessible(true);
                        Object v = f.get(path);
                        if (v instanceof Object[]) {
                            pts = (Object[]) v;
                        }
                        break;
                    }
                }
            }
            if (pts == null || pts.length == 0) {
                return null;
            }
            int[] xs = new int[pts.length];
            int[] zs = new int[pts.length];
            int n = 0;
            for (Object p : pts) {
                if (p == null) {
                    break;
                }
                int[] xyz = intFieldsInOrder(p, 3);
                if (xyz == null) {
                    return null;
                }
                xs[n] = xyz[0];
                zs[n] = xyz[2];
                n++;
            }
            if (n < 2) {
                return null;
            }
            return new PathPointData(java.util.Arrays.copyOf(xs, n),
                    java.util.Arrays.copyOf(zs, n));
        } catch (Throwable t) {
            noteFail(t);
            return null;
        }
    }

    /** primele `want` campuri int, in ordinea declararii (pur cititor). */
    private static int[] intFieldsInOrder(Object o, int want) {
        try {
            int[] out = new int[want];
            int n = 0;
            for (Field f : o.getClass().getDeclaredFields()) {
                if (f.getType() == int.class) {
                    f.setAccessible(true);
                    out[n++] = f.getInt(o);
                    if (n == want) {
                        return out;
                    }
                }
            }
        } catch (Throwable t) {
            noteFail(t);
        }
        return null;
    }

    /**
     * PUR: drumul e pur ortogonal? (fiecare pas sare exact 1 in x sau z).
     * Testabil fara Minecraft si fara natives.
     */
    static boolean purelyOrthogonal(int[] x, int[] z) {
        for (int i = 1; i < x.length; i++) {
            int dx = Math.abs(x[i] - x[i - 1]);
            int dz = Math.abs(z[i] - z[i - 1]);
            if (!((dx == 1 && dz == 0) || (dx == 0 && dz == 1))) {
                return false;
            }
        }
        return true;
    }

    /**
     * PUR: grila-coridor pentru drumul dat. intoarce null daca fereastra
     * depaseste {@value #MAX_CELLS} celule (limita kernelului — onest).
     * Celulele drumului = 0 (mergabil); restul = 1 (blocat). scrie
     * dimensiunile in outDims {w, h} si originea in outOrigin {xmin, zmin}.
     */
    static int[] corridorGrid(int[] x, int[] z, int[] outDims, int[] outOrigin) {
        int xmin = Integer.MAX_VALUE, xmax = Integer.MIN_VALUE;
        int zmin = Integer.MAX_VALUE, zmax = Integer.MIN_VALUE;
        for (int i = 0; i < x.length; i++) {
            if (x[i] < xmin) xmin = x[i];
            if (x[i] > xmax) xmax = x[i];
            if (z[i] < zmin) zmin = z[i];
            if (z[i] > zmax) zmax = z[i];
        }
        int w = xmax - xmin + 1;
        int h = zmax - zmin + 1;
        if ((long) w * h > MAX_CELLS) {
            return null;
        }
        outDims[0] = w;
        outDims[1] = h;
        outOrigin[0] = xmin;
        outOrigin[1] = zmin;
        int[] grid = new int[w * h];
        java.util.Arrays.fill(grid, 1);
        for (int i = 0; i < x.length; i++) {
            grid[(z[i] - zmin) * w + (x[i] - xmin)] = 0;
        }
        return grid;
    }

    /**
     * PUR: compara ruta kernelului (packed row*w+col, start-first) cu
     * drumul vanilla. intoarce true daca SECVENTA e identica.
     */
    static boolean routeMatches(int[] route, int n, int[] x, int[] z, int w, int xmin, int zmin) {
        if (n != x.length) {
            return false;
        }
        for (int i = 0; i < n; i++) {
            int packed = route[i];
            int col = packed % w;
            int row = packed / w;
            if (col != x[i] - xmin || row != z[i] - zmin) {
                return false;
            }
        }
        return true;
    }

    /** verificarea hard pe un drum real (kernel vs coridor unic). */
    private static void checkPath(PathPointData data) {
        if (!purelyOrthogonal(data.x, data.z)) {
            pathsDiagSkipped++;
            return;
        }
        int[] dims = new int[2];
        int[] origin = new int[2];
        int[] grid = corridorGrid(data.x, data.z, dims, origin);
        if (grid == null) {
            tooBig++;
            return;
        }
        int w = dims[0];
        int h = dims[1];
        int[] coords = {0, 0, data.x[data.n - 1] - origin[0], data.z[data.n - 1] - origin[1]};
        int[] out = new int[64];
        int r = NativeLibrary.aiAstarPlan(grid, coords, out, w, h);
        if (r < 0) {
            kernelRefused++;
            return;
        }
        pathsChecked++;
        boolean ok = routeMatches(out, r, data.x, data.z, w, origin[0], origin[1]);
        if (ok) {
            pathsMatched++;
        } else {
            pathsMismatched++;
        }
    }

    /** Receipt-ul FAZA 1 Navigator, in stilul casei. Pur Java. */
    public static String receipt() {
        return "navigator_faza1: spectator | cap " + CAP + " drumuri, sample 1/" + SAMPLE
                + " | A* kernel vs coridorul unic al drumului vanilla (pur ortogonal)"
                + " | pasi AI " + aiStepsSeen + " | drumuri " + pathsSeen
                + " | verificate " + pathsChecked + " | match " + pathsMatched
                + " | mismatch " + pathsMismatched + " | diag-sarite " + pathsDiagSkipped
                + " | refuzuri " + kernelRefused + " | prea-mari " + tooBig
                + " | erori " + fails + " | flip la decident = rs-260 (cens la boot)";
    }
}
