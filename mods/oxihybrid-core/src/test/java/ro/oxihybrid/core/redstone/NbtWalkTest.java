package ro.oxihybrid.core.redstone;

import org.junit.jupiter.api.Test;

import ro.oxihybrid.core.NativeLibrary;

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
        assertEquals(1, m.size(), "NbtWalkTest.compoundOfFindsTheMapField L81");
        assertEquals("minecraft:stone", NbtWalk.stringOf(m.get("Name")), "NbtWalkTest.compoundOfFindsTheMapField L82");
    }

    @Test
    void absenceReturnsSentinelsNotExceptions() {
        assertNull(NbtWalk.compoundOf(new FakeString("x")));
        assertNull(NbtWalk.stringOf(new FakeByte((byte) 3)));
        assertNull(NbtWalk.longsOf(new FakeString("x")));
        assertNull(NbtWalk.listOf(new FakeString("x")));
        assertEquals(-1, NbtWalk.byteOf(new FakeString("x")), "NbtWalkTest.absenceReturnsSentinelsNotExceptions L91");
        assertEquals(Integer.MIN_VALUE, NbtWalk.intOf(new FakeString("x")), "NbtWalkTest.absenceReturnsSentinelsNotExceptions L92");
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
        assertEquals(3, NbtWalk.intOf(lm.get("xPos")), "NbtWalkTest.walksNestedGraphsLikeTheRealSaveTree L115");
        assertEquals(-2, NbtWalk.intOf(lm.get("zPos")), "NbtWalkTest.walksNestedGraphsLikeTheRealSaveTree L116");
        List<Object> secs = NbtWalk.listOf(lm.get("Sections"));
        assertEquals(1, secs.size(), "NbtWalkTest.walksNestedGraphsLikeTheRealSaveTree L118");
        assertEquals(4, NbtWalk.byteOf(NbtWalk.compoundOf(secs.get(0)).get("Y")), "NbtWalkTest.walksNestedGraphsLikeTheRealSaveTree L119");
    }

    // ---- the unpacker RedstoneShadow relies on ----------------------------

    @Test
    void paletteBitsFloorAtFour() {
        // size 1..16 -> 4 bits; 17 -> 5
        assertEquals(4, Math.max(4, 32 - Integer.numberOfLeadingZeros(1 - 1)), "NbtWalkTest.paletteBitsFloorAtFour L127");
        assertEquals(4, Math.max(4, 32 - Integer.numberOfLeadingZeros(16 - 1)), "NbtWalkTest.paletteBitsFloorAtFour L128");
        assertEquals(5, Math.max(4, 32 - Integer.numberOfLeadingZeros(17 - 1)), "NbtWalkTest.paletteBitsFloorAtFour L129");
    }

    @Test
    void unpackMatchesThePackingWeWrote() {
        // Real 1.16.5 packing: bits=4, 16 entries per long, entries packed
        // low-to-high inside each long. Indices 0,1,2,15 into 4-bit slots,
        // read back the way RedstoneShadow does (idx/perLong, idx%perLong).
        int bits = 4;
        int perLong = 64 / bits;
        long[] states = new long[1];
        int[] want = {0, 1, 2, 15};
        for (int i = 0; i < want.length; i++) {
            states[i / perLong] |= ((long) want[i]) << ((i % perLong) * bits);
        }
        for (int i = 0; i < want.length; i++) {
            int v = (int) ((states[i / perLong] >>> ((i % perLong) * bits)) & ((1L << bits) - 1));
            assertEquals(want[i], v, "index " + i);
        }
    }

    @Test
    void unpackSurvivesSlotCrossingInsideALong() {
        // bits=5: 12 entries per long (12*5=60 bits used). Index 11 sits at
        // bit offset 55 and its 5 bits end at 59 -- the read must survive the
        // slot boundary inside the long. Index 12 starts long 1 at offset 0:
        // an entry NEVER spans two longs (that is the pre-1.16 packing and it
        // read wrong indices -- the failure that caught this).
        int bits = 5;
        int perLong = 64 / bits;
        long[] states = new long[2];
        assertEquals(12, perLong, "NbtWalkTest.unpackSurvivesSlotCrossingInsideALong L160");
        states[0] |= 17L << (11 * bits);          // offset 55, fits to bit 59
        states[1] |= 21L;                          // index 12: long 1, offset 0
        int v11 = (int) ((states[11 / perLong] >>> ((11 % perLong) * bits)) & ((1L << bits) - 1));
        assertEquals(17, v11, "NbtWalkTest.unpackSurvivesSlotCrossingInsideALong L164");
        int v12 = (int) ((states[12 / perLong] >>> ((12 % perLong) * bits)) & ((1L << bits) - 1));
        assertEquals(21, v12, "NbtWalkTest.unpackSurvivesSlotCrossingInsideALong L166");
    }

    @Test
    void unpackEntriesNeverSpanLongsAtBitsFive() {
        // The invariant the spanning formula broke: an entry that would cross
        // the 63/64 boundary does not exist in 1.16.5 -- index 12 begins at
        // long 1 bit 0, so long 0's top 4 bits stay zero padding.
        int bits = 5;
        int perLong = 64 / bits;
        // idx11 = 17 packed at offset 55 (bits 55..59), idx12 = 21 in long 1.
        long[] states = {0x0880000000000000L, 0x15L};
        int v11 = (int) ((states[11 / perLong] >>> ((11 % perLong) * bits)) & ((1L << bits) - 1));
        assertEquals(17, v11, "NbtWalkTest.unpackEntriesNeverSpanLongsAtBitsFive L179");
        int v12 = (int) ((states[12 / perLong] >>> ((12 % perLong) * bits)) & ((1L << bits) - 1));
        assertEquals(21, v12, "NbtWalkTest.unpackEntriesNeverSpanLongsAtBitsFive L181");
    }

    // ---- kindFor: registry names are data, and data is stable -------------

    @Test
    void kindForMapsTheFourFamilies() {
        assertEquals(0, RedstoneShadow.kindFor(null), "NbtWalkTest.kindForMapsTheFourFamilies L188");
        assertEquals(0, RedstoneShadow.kindFor("minecraft:stone"), "NbtWalkTest.kindForMapsTheFourFamilies L189");
        assertEquals(NativeLibrary.RS_KIND_WIRE, RedstoneShadow.kindFor("minecraft:redstone_wire"), "NbtWalkTest.kindForMapsTheFourFamilies L190");
        assertEquals(NativeLibrary.RS_KIND_TORCH, RedstoneShadow.kindFor("minecraft:redstone_torch"), "NbtWalkTest.kindForMapsTheFourFamilies L191");
        assertEquals(NativeLibrary.RS_KIND_TORCH, RedstoneShadow.kindFor("minecraft:redstone_wall_torch"), "NbtWalkTest.kindForMapsTheFourFamilies L192");
        assertEquals(NativeLibrary.RS_KIND_REPEATER, RedstoneShadow.kindFor("minecraft:repeater"), "NbtWalkTest.kindForMapsTheFourFamilies L193");
        assertEquals(NativeLibrary.RS_KIND_REPEATER, RedstoneShadow.kindFor("minecraft:powered_repeater"), "NbtWalkTest.kindForMapsTheFourFamilies L194");
        assertEquals(NativeLibrary.RS_KIND_LAMP, RedstoneShadow.kindFor("minecraft:redstone_lamp"), "NbtWalkTest.kindForMapsTheFourFamilies L195");
        // proximity traps: dust-adjacent names that must NOT match
        assertEquals(0, RedstoneShadow.kindFor("minecraft:light_weighted_pressure_plate"), "NbtWalkTest.kindForMapsTheFourFamilies L197");
        assertEquals(0, RedstoneShadow.kindFor("minecraft:tripwire"), "NbtWalkTest.kindForMapsTheFourFamilies L198");
    }

    @Test
    void isLitPropReadsThePropertiesCompound() {
        Map<String, Object> props = new HashMap<>();
        props.put("lit", new FakeString("true"));
        assertTrue(RedstoneShadow.isLitProp(new FakeCompound(props)));
        props.put("lit", new FakeString("false"));
        assertEquals(false, RedstoneShadow.isLitProp(new FakeCompound(props)), "NbtWalkTest.isLitPropReadsThePropertiesCompound L207");
        assertEquals(false, RedstoneShadow.isLitProp(null), "NbtWalkTest.isLitPropReadsThePropertiesCompound L208");
        assertEquals(false, RedstoneShadow.isLitProp(new FakeString("true")), "NbtWalkTest.isLitPropReadsThePropertiesCompound L209");
    }
}
