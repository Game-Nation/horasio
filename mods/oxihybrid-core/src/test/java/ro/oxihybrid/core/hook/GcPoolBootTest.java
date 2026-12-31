package ro.oxihybrid.core.hook;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * GcPoolBoot without a native library: arm() must refuse with a note that
 * says exactly what happened, be idempotent, and never throw. The armed
 * path itself is proven by the boot receipt on a real server (the pool
 * init is a native call; a stub JVM cannot exercise it).
 */
class GcPoolBootTest {

    @Test
    void armWithoutNativeRefusesAndNamesItself() {
        String note = GcPoolBoot.arm();
        assertTrue(note.contains("gc_pool: "), "receipt prefix missing: " + note);
        assertTrue(note.contains("refuzat") || note.contains("deja"),
                "fara nativ, arm() trebuie sa refuze explicit: " + note);
    }

    @Test
    void armIsIdempotent() {
        String first = GcPoolBoot.arm();
        String second = GcPoolBoot.arm();
        assertEquals(first, second, "a doua armare nu are voie sa reinitalizeze");
    }

    @Test
    void sizesAreTheProductionOnes() {
        // 256 x 32 KiB = 8 MiB off-heap: the constant pair the receipt
        // prints. If someone changes the size, change the receipt too --
        // the test exists so the number cannot drift silently.
        assertEquals(256, GcPoolBoot.BLOCKS);
        assertEquals(32 * 1024, GcPoolBoot.BLOCK_BYTES);
        assertNotEquals(0, GcPoolBoot.BLOCKS * GcPoolBoot.BLOCK_BYTES);
    }
}
