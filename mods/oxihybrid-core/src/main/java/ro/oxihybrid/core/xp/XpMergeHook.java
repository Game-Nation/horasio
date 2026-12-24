package ro.oxihybrid.core.xp;

/**
 * XP orb lumping, decided in Rust ({@code clumps_xp}), invoked from the agent.
 *
 * <p><b>Why this hook exists.</b> The owner's work order step 3 is
 * "Clumps in Rust": the kernel {@code native/kernels/clumps_xp} already
 * implements Clumps' merge rule 1:1 (MIT, transcribed -- see that crate's
 * docs), and {@code NativePerf.pickOrRefuse} is the Java door. What was
 * missing is a caller: vanilla 1.16.5 has <em>no</em> merge code in
 * {@code ExperienceOrb.tick()} at all (read from the MCP 1.16.5 source,
 * 2026-12-24), so there is nothing to swap -- the call has to be added at
 * tick HEAD by {@code OxiAgent.XpGate}.
 *
 * <p><b>Shape of the injection (chosen for zero verify risk).</b> The agent
 * inserts exactly {@code ALOAD 0; INVOKESTATIC atTick(Object)V} before the
 * method body: no branch, no new frame, no max-stack change the writer does
 * not recompute. The hook performs the merge as a side effect and returns
 * void; the vanilla tick then runs its course on an entity the hook has just
 * removed, which the world ignores from the next tracker pass on. Skipping
 * the tick body is an optimization for a later, proven step -- never the
 * mechanism.
 *
 * <p><b>Fail-open, always.</b> Every path that is not a clean, fully-resolved
 * answer does nothing at all. Missing natives, unresolved handles,
 * unexpected class shapes: all no-ops. The class must load and the server
 * must boot even if this file is wrong -- the same contract as the encode
 * gate.
 *
 * <p><b>Discovery.</b> The first orb tick prints the class' methods and
 * fields once ({@code OxiAgent: xp discover ...}), because runtime names are
 * SRG ({@code func_} / {@code field_} names) and guessing them is how bugs
 * are born.
 */
public final class XpMergeHook {
    private XpMergeHook() {
    }

    /** Set once the first orb tick prints the shape of the class. */
    private static volatile boolean discovered = false;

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
        // Pasul doi (dupa ce numele SRG din discover sunt fixate aici):
        // resolve accesatorii + query-ul de box, apoi NativePerf.pickOrRefuse
        // decide absorbtia. Pana atunci: doar discover, vanilla ruleaza.
        return;
    }

    /**
     * Prints the class' full shape exactly once, so the next commit can pin
     * real names instead of guessing. Discovery is the point of this run:
     * one line in live.log buys a correct second step.
     */
    private static synchronized void discover(Class<?> c) {
        if (discovered) {
            return;
        }
        discovered = true;
        try {
            StringBuilder sb = new StringBuilder("OxiAgent: xp discover ");
            sb.append(c.getName()).append(" | declared:");
            for (java.lang.reflect.Method m : c.getDeclaredMethods()) {
                sb.append(' ').append(m.getName()).append(m.toGenericString().substring(
                        m.toGenericString().indexOf('('))).append(';');
            }
            sb.append(" | fields:");
            for (java.lang.reflect.Field f : c.getDeclaredFields()) {
                sb.append(' ').append(f.getName()).append(':').append(f.getType().getSimpleName()).append(';');
            }
            System.out.println(sb);
        } catch (Throwable t) {
            System.out.println("OxiAgent: xp discover esuat: " + t);
        }
    }
}
