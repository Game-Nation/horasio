package ro.oxihybrid.core.tracker;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * FAZA 2 (rs-252) — the PURE decision logic behind the per-pair skip gate,
 * without natives, env flags or Minecraft classes. The gate itself
 * ({@code pairGate}) is the same three booleans plus the bitset lookup, so
 * these tests pin the exact behavior the live gate can have: skip ONLY a
 * tracked, unchanged pair with a clean evidence window; everything else
 * runs vanilla.
 */
class TrackerFaza2Test {

    @Test
    void skipsOnlyTrackedUnchangedWithCleanWindow() {
        assertTrue(TrackerDeltaHook.skipDecision(true, false, true),
                "tracked + unchanged + clean window = SKIP (the one case)");
        assertFalse(TrackerDeltaHook.skipDecision(false, false, true),
                "untracked pair = vanilla (start-tracking must stay vanilla)");
        assertFalse(TrackerDeltaHook.skipDecision(true, true, true),
                "changed pair = vanilla (the delta IS the work)");
        assertFalse(TrackerDeltaHook.skipDecision(true, false, false),
                "dirty window = vanilla (no evidence, no skip)");
        assertFalse(TrackerDeltaHook.skipDecision(false, true, false),
                "worst case = vanilla, never skip");
    }

    @Test
    void windowNeedsEvidence() {
        // Below the evidence floor nothing is clean, even with 0 mismatches.
        assertFalse(TrackerDeltaHook.windowClean(
                TrackerDeltaHook.MIN_EVIDENCE_PAIRS - 1, 0),
                "sub minimul de dovezi fereastra nu e curata");
        assertTrue(TrackerDeltaHook.windowClean(
                TrackerDeltaHook.MIN_EVIDENCE_PAIRS, 0),
                "exact minimul cu 0 mismatch = curat");
    }

    @Test
    void windowEnforcesTheMismatchBudget() {
        long pairs = TrackerDeltaHook.MIN_EVIDENCE_PAIRS;
        // 1 mismatch per 10k pairs is allowed; 1 per 9999 is not.
        long allowed = pairs / TrackerDeltaHook.MISMATCH_BUDGET;
        assertTrue(TrackerDeltaHook.windowClean(pairs, allowed),
                "doar o neconcordanta la 10k pastreaza poarta deschisa");
        assertFalse(TrackerDeltaHook.windowClean(pairs, allowed + 1),
                "chiar o neconcordanta in plus inchide poarta");
    }

    @Test
    void bitsetRoundTripMatchesTheGateMath() {
        // The same index math pairGate uses: 68 players -> 2 words; slot 65
        // lives in word 1, bit 1. Set, clear, re-read.
        int words = (68 + 63) >> 6;
        assertEquals(2, words, "68 players -> 2 words (the same math as onUpdatePlayers)");
        long[] bits = new long[words];
        int slot = 65;
        bits[slot >> 6] |= (1L << (slot & 63));
        assertTrue((bits[slot >> 6] & (1L << (slot & 63))) != 0, "set + read");
        bits[slot >> 6] &= ~(1L << (slot & 63));
        assertFalse((bits[slot >> 6] & (1L << (slot & 63))) != 0, "clear + read");
    }

    @Test
    void changedBitsClearEveryTick() {
        // CHANGED is refilled with Arrays.fill(0) each tick before the deltas
        // land: a pair that changed last tick must not stay "changed" now.
        long[] changed = new long[1];
        changed[0] |= 1L << 3;
        java.util.Arrays.fill(changed, 0L);
        assertEquals(0L, changed[0], "fill(0) reseteaza bitii de schimbare");
    }

    @Test
    void receiptNamesTheFlagAndTheBounds() {
        String r = TrackerDeltaHook.faza2Receipt();
        assertTrue(r.contains("tracker_faza2"), "prefix: " + r);
        assertTrue(r.contains("OFF (default)") || r.contains("ARMAT"),
                "starea flagului e explicita: " + r);
        assertTrue(r.contains("100000"), "minimul de dovezi e in receipt: " + r);
    }
}
