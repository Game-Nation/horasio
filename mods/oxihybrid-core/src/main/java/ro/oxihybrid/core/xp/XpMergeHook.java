package ro.oxihybrid.core.xp;

import ro.oxihybrid.core.NativePerf;

import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.List;
import java.util.concurrent.atomic.AtomicLong;

/**
 * XP orb lumping, decided in Rust ({@code clumps_xp}), invoked from the agent.
 *
 * <p><b>Why this hook exists.</b> The kernel {@code native/kernels/clumps_xp}
 * implements Clumps' merge rule 1:1 (MIT, transcribed -- see that crate's
 * docs), and {@code NativePerf.pickOrRefuse} is the Java door. Vanilla 1.16.5
 * has no merge code in {@code ExperienceOrb.tick()}, so {@code OxiAgent.XpGate}
 * injects {@code ALOAD 0; INVOKESTATIC atTick(Object)V} at tick HEAD.
 *
 * <p><b>Confirmed SRG names (1.16.5 {@code joined.tsrg}).</b>
 * <ul>
 *   <li>{@code Entity.world} -> {@code field_70170_p}</li>
 *   <li>{@code World.isRemote} -> {@code field_72995_K}</li>
 *   <li>{@code Entity.isAlive()} -> {@code func_70089_S}</li>
 *   <li>{@code Entity.remove()} -> {@code func_70106_y}</li>
 *   <li>{@code Entity.getX/Y/Z()} -> {@code func_226277_ct_}, {@code func_226278_cu_}, {@code func_226281_cx_}</li>
 *   <li>{@code IEntityReader.getEntitiesOfClass(Class, AxisAlignedBB)} -> {@code func_217357_a}</li>
 *   <li>{@code ExperienceOrbEntity.value} -> {@code field_70530_e}</li>
 * </ul>
 *
 * <p><b>Fail-open, always.</b> Every path that is not a clean, fully-resolved
 * answer does nothing at all. Missing natives, unresolved handles, client side,
 * or unexpected class shapes are all silent no-ops.
 */
public final class XpMergeHook {
    private XpMergeHook() {
    }

    /** Fixed-point scale matching {@code clumps_xp::FP} (1/4096 block). */
    private static final double FP = 4096.0;
    private static final double HALF_BOX = 0.5;
    private static final int MAX_NEARBY = 256;

    /** Set once the first orb tick prints the shape of the class. */
    private static volatile boolean discovered = false;
    /** 0 = unresolved, 1 = ready, -1 = failed (stay fail-open). */
    private static volatile int resolveState = 0;
    private static volatile boolean announcedMerge = false;

    private static Class<?> orbClass;
    private static Field worldField;
    private static Field isRemoteField;
    private static Field valueField;
    private static Method isAliveMethod;
    private static Method removeMethod;
    private static Method getXMethod;
    private static Method getYMethod;
    private static Method getZMethod;
    private static Method getEntitiesMethod;
    private static Constructor<?> aabbCtor;

    private static final AtomicLong mergedCount = new AtomicLong();

    private static final class Scratch {
        final long[] xs = new long[MAX_NEARBY];
        final long[] ys = new long[MAX_NEARBY];
        final long[] zs = new long[MAX_NEARBY];
        final byte[] alive = new byte[MAX_NEARBY];
        final byte[] isSelf = new byte[MAX_NEARBY];
        final long[] px = new long[1];
        final long[] py = new long[1];
        final long[] pz = new long[1];
        final int[] out = new int[1];
        final Object[] orbs = new Object[MAX_NEARBY];
        int prevN = 0;
    }

    private static final ThreadLocal<Scratch> SCRATCH = ThreadLocal.withInitial(Scratch::new);

    public static long mergedCount() {
        return mergedCount.get();
    }

    /**
     * Called at the HEAD of the orb's tick, injected by the agent.
     * Side effects only; never throws; never changes control flow.
     *
     * @param self the orb instance ({@code this}); null is a no-op
     */
    public static void atTick(Object self) {
        if (self == null) {
            return;
        }
        if (!discovered) {
            discover(self.getClass());
        }
        if (resolveState == 0) {
            resolve(self.getClass());
        }
        if (resolveState != 1) {
            return;
        }
        try {
            Object world = worldField.get(self);
            if (world == null || isRemoteField.getBoolean(world)) {
                return;
            }
            if (!Boolean.TRUE.equals(isAliveMethod.invoke(self))) {
                return;
            }
            double x = ((Number) getXMethod.invoke(self)).doubleValue();
            double y = ((Number) getYMethod.invoke(self)).doubleValue();
            double z = ((Number) getZMethod.invoke(self)).doubleValue();

            Object box = aabbCtor.newInstance(
                    x - HALF_BOX, y - HALF_BOX, z - HALF_BOX,
                    x + HALF_BOX, y + HALF_BOX, z + HALF_BOX);
            @SuppressWarnings("unchecked")
            List<Object> nearby = (List<Object>) getEntitiesMethod.invoke(world, orbClass, box);
            if (nearby == null || nearby.size() <= 1) {
                return;
            }

            Scratch s = SCRATCH.get();
            int n = 0;
            for (int i = 0; i < nearby.size() && n < MAX_NEARBY; i++) {
                Object o = nearby.get(i);
                if (o == null || !orbClass.isInstance(o)) {
                    continue;
                }
                double ox = ((Number) getXMethod.invoke(o)).doubleValue();
                double oy = ((Number) getYMethod.invoke(o)).doubleValue();
                double oz = ((Number) getZMethod.invoke(o)).doubleValue();
                s.orbs[n] = o;
                s.xs[n] = (long) Math.rint(ox * FP);
                s.ys[n] = (long) Math.rint(oy * FP);
                s.zs[n] = (long) Math.rint(oz * FP);
                s.alive[n] = (byte) (Boolean.TRUE.equals(isAliveMethod.invoke(o)) ? 1 : 0);
                s.isSelf[n] = (byte) (o == self ? 1 : 0);
                n++;
            }
            // Clear stale entries left over from a larger previous tick so
            // clumps_xp never matches them and dead entity references can be GC'd.
            for (int i = n; i < s.prevN; i++) {
                s.orbs[i] = null;
                s.alive[i] = 0;
                s.isSelf[i] = 0;
            }
            s.prevN = n;
            if (n <= 1) {
                return;
            }

            s.px[0] = (long) Math.rint(x * FP);
            s.py[0] = (long) Math.rint(y * FP);
            s.pz[0] = (long) Math.rint(z * FP);
            s.out[0] = -1;

            int rc = NativePerf.pickOrRefuse(
                    s.xs, s.ys, s.zs, s.alive, s.isSelf,
                    s.px, s.py, s.pz, s.out);
            if (rc < 0) {
                return;
            }
            int idx = s.out[0];
            if (idx < 0 || idx >= n) {
                return;
            }
            Object target = s.orbs[idx];
            if (target == null || target == self) {
                return;
            }
            if (!Boolean.TRUE.equals(isAliveMethod.invoke(target))) {
                return;
            }
            int selfVal = valueField.getInt(self);
            if (selfVal <= 0) {
                return;
            }
            int targetVal = valueField.getInt(target);
            long combined = (long) targetVal + (long) selfVal;
            if (combined > Integer.MAX_VALUE) {
                combined = Integer.MAX_VALUE;
            }
            valueField.setInt(target, (int) combined);
            // Zero self's value before remove() so the trailing vanilla tick()
            // body cannot award duplicate XP if touched during this tick.
            valueField.setInt(self, 0);
            removeMethod.invoke(self);
            mergedCount.incrementAndGet();
            if (!announcedMerge) {
                announcedMerge = true;
                System.out.println("OxiAgent: xp merge active (rs-214, clumps_xp)");
            }
        } catch (Throwable t) {
            // Fail-open: never break entity ticking.
        }
    }

    private static synchronized void resolve(Class<?> c) {
        if (resolveState != 0) {
            return;
        }
        try {
            Class<?> entityClass = c.getSuperclass();
            if (entityClass == null) {
                resolveState = -1;
                return;
            }
            Field w = findField(entityClass, "field_70170_p");
            Field v = findField(c, "field_70530_e");
            Method alive = findMethod(entityClass, "func_70089_S");
            Method rem = findMethod(entityClass, "func_70106_y");
            Method gx = findMethod(entityClass, "func_226277_ct_");
            Method gy = findMethod(entityClass, "func_226278_cu_");
            Method gz = findMethod(entityClass, "func_226281_cx_");
            Class<?> worldType = w.getType();
            Field remote = findField(worldType, "field_72995_K");
            Class<?> aabbClass = Class.forName("net.minecraft.util.math.AxisAlignedBB", false, c.getClassLoader());
            Constructor<?> ctor = aabbClass.getConstructor(
                    double.class, double.class, double.class,
                    double.class, double.class, double.class);
            Method entities = worldType.getMethod("func_217357_a", Class.class, aabbClass);

            orbClass = c;
            worldField = w;
            isRemoteField = remote;
            valueField = v;
            isAliveMethod = alive;
            removeMethod = rem;
            getXMethod = gx;
            getYMethod = gy;
            getZMethod = gz;
            getEntitiesMethod = entities;
            aabbCtor = ctor;
            resolveState = 1;
            System.out.println("OxiAgent: xp merge resolved SRG handles (rs-214)");
        } catch (Throwable t) {
            resolveState = -1;
            System.out.println("OxiAgent: xp merge resolve failed (fail-open): " + t);
        }
    }

    private static Field findField(Class<?> start, String name) throws NoSuchFieldException {
        for (Class<?> cur = start; cur != null; cur = cur.getSuperclass()) {
            try {
                Field f = cur.getDeclaredField(name);
                f.setAccessible(true);
                return f;
            } catch (NoSuchFieldException ignored) {
            }
        }
        throw new NoSuchFieldException(start.getName() + "." + name);
    }

    private static Method findMethod(Class<?> start, String name) throws NoSuchMethodException {
        for (Class<?> cur = start; cur != null; cur = cur.getSuperclass()) {
            try {
                Method m = cur.getDeclaredMethod(name);
                m.setAccessible(true);
                return m;
            } catch (NoSuchMethodException ignored) {
            }
        }
        throw new NoSuchMethodException(start.getName() + "." + name + "()");
    }

    /**
     * Prints the class' full shape exactly once for runtime verification.
     */
    private static synchronized void discover(Class<?> c) {
        if (discovered) {
            return;
        }
        discovered = true;
        try {
            StringBuilder sb = new StringBuilder("OxiAgent: xp discover ");
            sb.append(c.getName()).append(" | declared:");
            for (Method m : c.getDeclaredMethods()) {
                sb.append(' ').append(m.getName()).append(m.toGenericString().substring(
                        m.toGenericString().indexOf('('))).append(';');
            }
            sb.append(" | fields:");
            for (Field f : c.getDeclaredFields()) {
                sb.append(' ').append(f.getName()).append(':').append(f.getType().getSimpleName()).append(';');
            }
            System.out.println(sb);
        } catch (Throwable t) {
            System.out.println("OxiAgent: xp discover esuat: " + t);
        }
    }
}
