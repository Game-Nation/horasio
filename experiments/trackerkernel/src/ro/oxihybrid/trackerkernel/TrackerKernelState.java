package ro.oxihybrid.trackerkernel;

import net.minecraft.entity.player.ServerPlayerEntity;

/** DRAFT. Placeholder state hook. Keeps no state; the kernel bitset sync goes here later. */
public final class TrackerKernelState {
    private TrackerKernelState() {}

    public static void onPair(Object tracker, ServerPlayerEntity player, boolean tracked) {
        // Intentionally empty in the draft.
    }
}
