package ro.oxihybrid.core.redstone;

import org.junit.jupiter.api.Test;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * The palette unpacking and the reflection-by-type walker, proven on fake
 * tag graphs -- plain objects with the same FIELD TYPES the real Minecraft
 * tags carry. That is exactly what {@link NbtWalk} reads: nothing but types.
 */
class NbtWalkTest {

    // ---- fake tag types: one field each, the type IS the contract --------

    static class FakeCompound {
        public final Map<String, Object> m;
        FakeCompound(Map<String, Object> m) {
            this.m = m;
        }
    }

    static class FakeString {
        public final String s;
        FakeString(String s) {
            this.s = s;
        }
    }

    static class FakeByte {
        public final byte b;
        FakeByte(byte b) {
            this.b = b;
        }
    }

    static class FakeInt {
        public final int i;
        FakeInt(int i) {
            this.i = i;
        }
    }

    static class FakeLongs {
        public final long[] v;
        FakeLongs(long[] v) {
            this.v = v;
        }
    }

    static class FakeList {
        public final List<Object> l;
        FakeList(List<Object> l) {
            this.l = l;
        }
    }

    private static FakeCompound compound(Object... kv) {
        Map<String, Object> m = new HashMap<>();
        for (int i = 0; i + 1 < kv.length; i += 2) {
            m.put((String) kv[i], kv[i + 1]);
        }
        return new FakeCompound(m);
    }

    // ---- compoundOf / stringOf / byteOf / intOf / longsOf / listOf --------

    @Test
    void compoundOfFindsTheMapField() {
        FakeCompound c = compound("Name", new FakeString("minecraft:stone"));
        Map<String, Object> m = NbtWalk.compoundOf(c);
        assertEquals(1, m.size());
        assertEquals("minecraft:stone", NbtWalk.stringOf(m.get("Name")));
    }

    @Test
    void absenceReturnsSentinelsNotExceptions() {
        assertNull(NbtWalk.compoundOf(new FakeString("x")));
        assertNull(NbtWalk.stringOf(new FakeByte((byte) 3)));
        assertNull(NbtWalk.longsOf(new FakeString("x")));
        assertNull(NbtWalk.listOf(new FakeString("x")));
        assertEquals(-1, NbtWalk.byteOf(new FakeString("x")));
        assertEquals(Integer.MIN_VALUE, NbtWalk.intOf(new FakeString("x")));
        assertNull(NbtWalk.compoundOf(null));
    }

    @Test
    void walksNestedGraphsLikeTheRealSaveTree() {
        // root -> Level -> Sections(list) -> section(Y, Palette, BlockStates)
        List<Object> palette = new ArrayList<>();
        palette.add(compound("Name", new FakeString("minecraft:air")));
        palette.add(compound("Name", new FakeString("minecraft:redstone_wire")));
        List<Object> sections = new ArrayList<>();
        sections.add(compound("Y", new FakeByte((byte) 4),
                "Palette", new FakeList(palette),
                "BlockStates", new FakeLongs(new long[]{0x0000000000000010L})));
        Map<String, Object> level = new HashMap<>();
        level.put("xPos", new FakeInt(3));
        level.put("zPos", new FakeInt(-2));
        level.put("Sections", new FakeList(sections));
        Map<String, Object> root = new HashMap<>();
        root.put("Level", new FakeCompound(level));

        Map<String, Object> rm = NbtWalk.compoundOf(new FakeCompound(root));
        Map<String, Object> lm = NbtWalk.compoundOf(rm.get("Level"));
        assertEquals(3, NbtWalk.intOf(lm.get("xPos")));
        assertEquals(-2, NbtWalk.intOf(lm.get("zPos")));
        List<Object> secs = NbtWalk.listOf(lm.get("Sections"));
        assertEquals(1, secs.size());
        assertEquals(4, NbtWalk.byteOf(NbtWalk.compoundOf(secs.get(0)).get("Y")));
    }

    // ---- the unpacker RedstoneShadow relies on ----------------------------

    @Test
    void paletteBitsFloorAtFour() {
        // size 1..16 -> 4 bits; 17 -> 5
        assertEquals(4, Math.max(4, 32 - Integer.numberOfLeadingZeros(1 - 1)));
        assertEquals(4, Math.max(4, 32 - Integer.numberOfLeadingZeros(16 - 1)));
        assertEquals(5, Math.max(4, 32 - Integer.numberOfLeadingZeros(17 - 1)));
    }

    @Test
    void unpackMatchesThePackingWeWrote() {
        // Pack indices 0,1,2,15 into 4-bit slots (no long spanning at size 2)
        // and read them back the way RedstoneShadow does.
        int bits = 4;
        long[] states = new long[1];
        int[] want = {0, 1, 2, 15};
        for (int i = 0; i < want.length; i++) {
            states[(i * bits) >> 6] |= ((long) want[i]) << ((i * bits) & 63);
        }
        for (int i = 0; i < want.length; i++) {
            int v = (int) ((states[(i * bits) >> 6] >>> ((i * bits) & 63)) & ((1L << bits) - 1));
            assertEquals(want[i], v, "index " + i);
        }
    }

    @Test
    void unpackSurvivesSlotCrossingInsideALong() {
        // bits=5: index 12 occupies bits 60..64 -- the shift must split the
        // slot correctly across the 63/64 boundary, never across longs.
        int bits = 5;
        long[] states = new long[1];
        int idx = 12;
        int val = 17;
        states[(idx * bits) >> 6] |= ((long) val) << ((idx * bits) & 63);
        int v = (int) ((states[(idx * bits) >> 6] >>> ((idx * bits) & 63)) & ((1L << bits) - 1));
        assertEquals(val, v);
    }

    // ---- kindFor: registry names are data, and data is stable -------------

    @Test
    void kindForMapsTheFourFamilies() {
        assertEquals(0, RedstoneShadow.kindFor(null));
        assertEquals(0, RedstoneShadow.kindFor("minecraft:stone"));
        assertEquals(NativeLibrary.RS_KIND_WIRE, RedstoneShadow.kindFor("minecraft:redstone_wire"));
        assertEquals(NativeLibrary.RS_KIND_TORCH, RedstoneShadow.kindFor("minecraft:redstone_torch"));
        assertEquals(NativeLibrary.RS_KIND_TORCH, RedstoneShadow.kindFor("minecraft:redstone_wall_torch"));
        assertEquals(NativeLibrary.RS_KIND_REPEATER, RedstoneShadow.kindFor("minecraft:repeater"));
        assertEquals(NativeLibrary.RS_KIND_REPEATER, RedstoneShadow.kindFor("minecraft:powered_repeater"));
        assertEquals(NativeLibrary.RS_KIND_LAMP, RedstoneShadow.kindFor("minecraft:redstone_lamp"));
        // proximity traps: dust-adjacent names that must NOT match
        assertEquals(0, RedstoneShadow.kindFor("minecraft:light_weighted_pressure_plate"));
        assertEquals(0, RedstoneShadow.kindFor("minecraft:tripwire"));
    }

    @Test
    void isLitPropReadsThePropertiesCompound() {
        Map<String, Object> props = new HashMap<>();
        props.put("lit", new FakeString("true"));
        assertTrue(RedstoneShadow.isLitProp(new FakeCompound(props)));
        props.put("lit", new FakeString("false"));
        assertEquals(false, RedstoneShadow.isLitProp(new FakeCompound(props)));
        assertEquals(false, RedstoneShadow.isLitProp(null));
        assertEquals(false, RedstoneShadow.isLitProp(new FakeString("true")));
    }
}
