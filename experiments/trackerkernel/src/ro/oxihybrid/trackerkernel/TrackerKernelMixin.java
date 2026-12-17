package ro.oxihybrid.trackerkernel;

import java.util.Set;
import net.minecraft.entity.Entity;
import net.minecraft.entity.player.ServerPlayerEntity;
import net.minecraft.world.server.ChunkManager;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/**
 * DRAFT, NOT CONFIGURED. Compile-check only.
 *
 * Field and method names are verified from the 1.16.5 bytecode dump (runs
 * 49944605904, 49947371039):
 *   field_219403_c  Entity              tracked entity
 *   field_219406_f  Set<ServerPlayerEntity>  tracked players
 *   func_219400_b   updatePlayer(ServerPlayerEntity)   add-or-remove for one pair
 *   func_219399_a   untrack(ServerPlayerEntity)        remove
 *
 * This draft only observes the set after each pair update, through a state
 * hook that does nothing yet. It exists so the names and the injection points
 * are compiled against the real server jar. It is not in mixins.json.
 */
@Mixin(ChunkManager.EntityTracker.class)
public abstract class TrackerKernelMixin {

    @Shadow(remap = false)
    @Final
    private Set<ServerPlayerEntity> field_219406_f;

    @Shadow(remap = false)
    private Entity field_219403_c;

    @Inject(method = "func_219400_b", at = @At("RETURN"), remap = false, require = 0)
    private void trackerkernel$afterPair(ServerPlayerEntity player, CallbackInfo ci) {
        TrackerKernelState.onPair(this, player, this.field_219406_f.contains(player));
    }

    @Inject(method = "func_219399_a", at = @At("RETURN"), remap = false, require = 0)
    private void trackerkernel$afterUntrack(ServerPlayerEntity player, CallbackInfo ci) {
        TrackerKernelState.onPair(this, player, this.field_219406_f.contains(player));
    }
}
