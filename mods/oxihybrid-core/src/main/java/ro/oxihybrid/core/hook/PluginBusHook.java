package ro.oxihybrid.core.hook;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * The native plugin bus (kernel #30): the Java side of the dispatch.
 *
 * FAZA 2 = real events through the flat table: the host registers one slot
 * per tracked plugin (abi=1, disabled=0, budget=2ms default), every event
 * the agent forwards crosses ONCE per tick (the batched-JNI discipline,
 * never per event), and the verdict bits come back per slot. FAZA 2 still
 * NEVER changes plugin behaviour — the verdicts are receipts; the policy
 * (skip a plugin's callback on budget refusal) is FAZA 3, after the
 * receipts say the numbers are sane.
 *
 * The registry is deliberately tiny: the agent feeds (pluginId, kind)
 * pairs as it instruments callback heads; the hook maps ids to slots.
 * Plugins not in the table = vanilla behaviour, zero involvement.
 *
 * Fail-open: the first negative rc or Throwable disables the bus for the
 * session — plugins keep running on vanilla paths, and the receipt says so.
 * Kill switch: OXIHYBRID_DECIDE=0.
 */
public final class PluginBusHook {

    /** Verdict bits, mirroring kernel #30 (PluginBusDispatch). */
    public static final int O_RAN = 1;
    public static final int O_CANCELLED = 2;
    public static final int O_BUDGET = 4;
    public static final int O_DISABLED = 8;
    /** Event flag: the kind may be cancelled by a listener. */
    public static final int EV_CANCELABLE = 1;

    /** FAZA policy: 2 = dispatch real events, receipts only (no skip). */
    public static final int POLICY = 2;

    /** Hard cap so a bad registration cannot grow the table forever. */
    private static final int MAX_SLOTS = 256;

    private static volatile boolean disabled = System.getenv("OXIHYBRID_DECIDE") != null
            && "0".equals(System.getenv("OXIHYBRID_DECIDE"));

    /** plugin id (agent-provided, e.g. "essentialsx") -> slot index. */
    private static final Map<String, Integer> SLOTS = new ConcurrentHashMap<>();
    private static final Object LOCK = new Object();
    private static int slotCount = 0;

    private static final int[] ABI = new int[MAX_SLOTS];
    private static final byte[] DISABLED = new byte[MAX_SLOTS];
    private static final float[] BUDGET_MS = new float[MAX_SLOTS];
    private static final float[] ELAPSED = new float[MAX_SLOTS];
    private static final byte[] CANCELLED = new byte[MAX_SLOTS];
    private static final byte[] OUT = new byte[MAX_SLOTS];

    /** Receipts: events forwarded, dispatch passes, budget refusals. */
    public static volatile long eventsForwarded;
    public static volatile long dispatchPasses;
    public static volatile long budgetRefusals;

    private PluginBusHook() {
    }

    /**
     * Register a plugin slot (agent calls this once per tracked plugin at
     * instrumentation time). Unknown ids after the cap stay vanilla — that
     * is the fail-open behaviour, not a crash path.
     */
    public static int register(final String pluginId) {
        if (pluginId == null || pluginId.isEmpty() || disabled) {
            return -1;
        }
        try {
            return SLOTS.computeIfAbsent(pluginId, k -> {
                synchronized (LOCK) {
                    if (slotCount >= MAX_SLOTS) {
                        return -1;
                    }
                    final int idx = slotCount++;
                    ABI[idx] = 1;               // bus ABI 1 (kernel #30)
                    DISABLED[idx] = 0;
                    BUDGET_MS[idx] = 2.0f;      // qexed default: 2 ms/tick
                    return idx;
                }
            });
        } catch (final Throwable t) {
            disabled = true;
            return -1;
        }
    }

    /**
     * One dispatch pass for one event. `slot` is a register() index, -1 =
     * the plugin is not on the bus (vanilla behaviour). `elapsedMs` is what
     * the agent measured for that plugin's callback this tick (0 = unknown).
     * `cancelable` marks Forge-cancelable event kinds.
     * FAZA 2: the verdict is a RECEIPT — nothing is skipped by it.
     */
    public static void dispatch(final int slot, final int eventKind,
                                final boolean cancelable, final long elapsedNanos) {
        if (disabled || slot < 0 || slot >= slotCount) {
            return;
        }
        try {
            eventsForwarded++;
            ELAPSED[slot] = Math.max(0.0f, elapsedNanos / 1_000_000.0f);
            CANCELLED[slot] = 0;
            final int rc = ro.oxihybrid.core.NativeLibrary.pluginBusDispatch(
                    ABI, DISABLED, BUDGET_MS, eventKind,
                    cancelable ? EV_CANCELABLE : 0,
                    ELAPSED, CANCELLED, OUT, slotCount);
            if (rc < 0) {
                disabled = true;
                return;
            }
            dispatchPasses++;
            if ((OUT[slot] & O_BUDGET) != 0) {
                budgetRefusals++;
            }
        } catch (final Throwable t) {
            disabled = true;
        }
    }

    /** One line for the boot receipt. */
    public static String receipt() {
        synchronized (LOCK) {
            return "plugin_bus: slots=" + slotCount
                    + " events=" + eventsForwarded
                    + " passes=" + dispatchPasses
                    + " budget=" + budgetRefusals
                    + " disabled=" + disabled;
        }
    }
}
