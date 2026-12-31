package ro.oxihybrid.core.redstone;

import ro.oxihybrid.core.NativeLibrary;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/**
 * rs-238: the redstone kernel's REAL call-site -- the saved chunk's own
 * palette, not the synthetic plot from the boot exerciser.
 *
 * <p><b>The path.</b> The save gate already captures the {@code CompoundNBT}
 * a chunk save returns (rs-219, {@code ChunkSaveHook.onWriteReturn}). This
 * shadow walks that REAL graph with {@link NbtWalk}: per section it reads
 * the palette ({@code Name} strings) and the packed {@code BlockStates},
 * extracts every redstone component with its WORLD position, builds a
 * kernel redstone world from them, ticks it once, and probes the result:
 * every lamp's {@code isLit} against the lit flag its own palette carries,
 * and a bounded sample of wire {@code powerAt} reads. Vanilla gets nothing
 * back -- spectator, exactly like the light shadow -- but the kernel now
 * eats Minecraft's own circuits, not fixed synthetic bytes.
 *
 * <p><b>Honest parity.</b> {@code lampOk}/{@code lampBad} are OBSERVATIONS,
 * not a verdict: a lamp driven by a torch in a NEIGHBOR chunk has no source
 * in this kernel world and reads unlit by construction -- that counts as
 * {@code lampBad} without being a kernel bug. The number is still the proof
 * the kernel processes real circuits; the caveat is printed in the summary
 * so nobody reads a mismatch rate as a defect rate.
 *
 * <p><b>Bounds.</b> Sampled to the first {@value #CAP_CHUNKS} chunk saves
 * (the same cap the NBT validation uses), {@value #MAX_SECTIONS} sections
 * and {@value #MAX_COMPONENTS} components per chunk, so a redstone-dense
 * chunk cannot make the save path slow. Fail-open: any throw is counted and
 * the save continues.
 */
public final class RedstoneShadow {
    private RedstoneShadow() {
    }

    static final int CAP_CHUNKS = 16;
    static final int MAX_SECTIONS = 32;
    static final int MAX_COMPONENTS = 256;
    static final int MAX_WIRE_PROBES = 8;

    private static volatile long chunksSeen;
    private static volatile long sectionsSeen;
    private static volatile long componentsPlaced;
    private static volatile long worldsTicked;
    private static volatile long lampsChecked;
    private static volatile long lampOk;
    private static volatile long lampBad;
    private static volatile long wireProbes;
    private static volatile long refused;

    /**
     * Called from {@code ChunkSaveHook.onWriteReturn} with the chunk's
     * returned root tag. Never throws; refuses silently when the native
     * library is absent or the sample cap is spent.
     */
    public static void onChunkNbt(Object root) {
        if (root == null || !NativeLibrary.isLoaded()) {
            return;
        }
        if (chunksSeen >= CAP_CHUNKS) {
            return;
        }
        chunksSeen++;
        try {
            walk(root);
        } catch (Throwable t) {
            refused++;
        }
    }

    private static void walk(Object root) {
        Map<String, Object> rootMap = NbtWalk.compoundOf(root);
        if (rootMap == null) {
            refused++;
            return;
        }
        Object level = rootMap.get("Level");
        Map<String, Object> lm = NbtWalk.compoundOf(level);
        if (lm == null) {
            refused++;
            return;
        }
        int cx = NbtWalk.intOf(lm.get("xPos"));
        int cz = NbtWalk.intOf(lm.get("zPos"));
        if (cx == Integer.MIN_VALUE || cz == Integer.MIN_VALUE) {
            refused++;
            return;
        }
        List<Object> sections = NbtWalk.listOf(lm.get("Sections"));
        if (sections == null || sections.isEmpty()) {
            refused++;
            return;
        }
        long id = NativeLibrary.redstoneNew();
        if (id <= 0) {
            refused++;
            return;
        }
        try {
            int placed = 0;
            List<int[]> lamps = new ArrayList<>();
            List<int[]> wires = new ArrayList<>();
            for (Object sec : sections) {
                if (placed >= MAX_COMPONENTS || sectionsSeen >= MAX_SECTIONS) {
                    break;
                }
                Map<String, Object> sm = NbtWalk.compoundOf(sec);
                if (sm == null) {
                    continue;
                }
                int y = NbtWalk.byteOf(sm.get("Y"));
                if (y < 0 || y > 15) {
                    continue;
                }
                List<Object> palette = NbtWalk.listOf(sm.get("Palette"));
                long[] states = NbtWalk.longsOf(sm.get("BlockStates"));
                if (palette == null || palette.isEmpty() || states == null || states.length == 0) {
                    continue;
                }
                // Classify each palette entry once per section.
                int[] kinds = new int[palette.size()];
                boolean[] lit = new boolean[palette.size()];
                boolean redstoneInside = false;
                for (int i = 0; i < palette.size(); i++) {
                    Map<String, Object> entry = NbtWalk.compoundOf(palette.get(i));
                    String name = entry == null ? null : NbtWalk.stringOf(entry.get("Name"));
                    kinds[i] = kindFor(name);
                    lit[i] = entry != null && isLitProp(entry.get("Properties"));
                    if (kinds[i] > 0) {
                        redstoneInside = true;
                    }
                }
                if (!redstoneInside) {
                    continue;
                }
                sectionsSeen++;
                // 1.16.5 palette packing: bits = max(4, ceil(log2(size))) and
                // indices NEVER span longs -- each long holds
                // floor(64/bits) whole entries. The pre-1.16 spanning formula
                // reads wrong indices here and the tests caught it (rs-243).
                int bits = Math.max(4, 32 - Integer.numberOfLeadingZeros(palette.size() - 1));
                int perLong = 64 / bits;
                int count = (int) Math.min((long) perLong * states.length, 4096L);
                for (int idx = 0; idx < count && placed < MAX_COMPONENTS; idx++) {
                    int v = (int) ((states[idx / perLong] >>> ((idx % perLong) * bits))
                            & ((1L << bits) - 1));
                    if (v < 0 || v >= kinds.length || kinds[v] <= 0) {
                        continue;
                    }
                    int wx = (cx << 4) + (idx & 15);
                    int wy = (y << 4) + ((idx >> 4) & 15);
                    int wz = (cz << 4) + ((idx >> 8) & 15);
                    if (NativeLibrary.redstonePlace(id, wx, wy, wz, kinds[v], 0, 0) == 0) {
                        placed++;
                        componentsPlaced++;
                        if (kinds[v] == NativeLibrary.RS_KIND_LAMP) {
                            if (lamps.size() < MAX_COMPONENTS) {
                                lamps.add(new int[]{wx, wy, wz, lit[v] ? 1 : 0});
                            }
                        } else if (kinds[v] == NativeLibrary.RS_KIND_WIRE
                                && wires.size() < MAX_WIRE_PROBES) {
                            wires.add(new int[]{wx, wy, wz});
                        }
                    }
                }
            }
            if (placed > 0) {
                NativeLibrary.redstoneTick(id);
                worldsTicked++;
                for (int[] lamp : lamps) {
                    lampsChecked++;
                    int got = NativeLibrary.redstoneIsLit(id, lamp[0], lamp[1], lamp[2]);
                    if ((got == 1) == (lamp[3] == 1)) {
                        lampOk++;
                    } else {
                        lampBad++;
                    }
                }
                for (int[] w : wires) {
                    NativeLibrary.redstonePowerAt(id, w[0], w[1], w[2]);
                    wireProbes++;
                }
            }
        } finally {
            NativeLibrary.redstoneFree(id);
        }
    }

    /** Registry name (DATA, never SRG) to kernel kind; 0 = not ours. */
    static int kindFor(String name) {
        if (name == null) {
            return 0;
        }
        if (name.contains("redstone_wire")) {
            return NativeLibrary.RS_KIND_WIRE;
        }
        // "redstone_wall_torch" does NOT contain "redstone_torch" (the wall_
        // gap breaks the substring) -- the test caught this on CI, rs-243.
        if (name.contains("redstone_torch") || name.contains("redstone_wall_torch")) {
            return NativeLibrary.RS_KIND_TORCH;
        }
        if (name.contains("repeater")) {
            return NativeLibrary.RS_KIND_REPEATER;
        }
        if (name.contains("redstone_lamp")) {
            return NativeLibrary.RS_KIND_LAMP;
        }
        return 0;
    }

    /** Properties compound's {@code lit} == "true" (string tags everywhere). */
    static boolean isLitProp(Object properties) {
        Map<String, Object> props = NbtWalk.compoundOf(properties);
        if (props == null) {
            return false;
        }
        Object v = props.get("lit");
        if (v == null) {
            v = props.get("powered");
        }
        String s = v == null ? null : NbtWalk.stringOf(v);
        return "true".equals(s);
    }

    public static long chunksSeen() {
        return chunksSeen;
    }

    public static long sectionsSeen() {
        return sectionsSeen;
    }

    public static long componentsPlaced() {
        return componentsPlaced;
    }

    public static long worldsTicked() {
        return worldsTicked;
    }

    public static long lampsChecked() {
        return lampsChecked;
    }

    public static long lampOk() {
        return lampOk;
    }

    public static long lampBad() {
        return lampBad;
    }

    public static long wireProbes() {
        return wireProbes;
    }

    public static long refused() {
        return refused;
    }

    /** One line for the boot receipt; the caveat is part of the truth. */
    public static String summary() {
        return "redstone-shadow: chunks=" + chunksSeen + " sections=" + sectionsSeen
                + " comps=" + componentsPlaced + " ticked=" + worldsTicked
                + " lamps=" + lampsChecked + " (ok=" + lampOk + " bad=" + lampBad
                + " [include surse din chunkuri vecine]) wires=" + wireProbes
                + " refused=" + refused;
    }
}
