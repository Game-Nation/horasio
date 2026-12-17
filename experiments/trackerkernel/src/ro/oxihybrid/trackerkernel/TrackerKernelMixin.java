package ro.oxihybrid.trackerkernel;

import java.util.Set;
import ro.oxihybrid.trackerentry.TrackerKernelState;
import net.minecraft.entity.Entity;
import net.minecraft.entity.player.ServerPlayerEntity;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/**
 * DRAFT, bench only. Observes func_219400_b: predicts the inside decision at HEAD and
 * compares it with the set membership at RETURN (see TrackerKernelState). Changes no decision.
 *
 * Field and method names verified from the 1.16.5 bytecode dump (runs 49944605904, 49947371039).
 */
@Mixin(targets = "net.minecraft.world.server.ChunkManager$EntityTracker")
public abstract class TrackerKernelMixin {

    @Shadow(remap = false)
    @Final
    private Set<ServerPlayerEntity> field_219406_f;

    @Shadow(remap = false)
    private Entity field_219403_c;

    @Inject(method = "func_219400_b", at = @At("HEAD"), remap = false, require = 1)
    private void trackerkernel$beforePair(ServerPlayerEntity player, CallbackInfo ci) {
        TrackerKernelState.pre(this, this.field_219403_c, player);
    }

    @Inject(method = "func_219400_b", at = @At("RETURN"), remap = false, require = 1)
    private void trackerkernel$afterPair(ServerPlayerEntity player, CallbackInfo ci) {
        TrackerKernelState.post(this, player, this.field_219406_f.contains(player));
    }

    @Inject(method = "func_219399_a", at = @At("RETURN"), remap = false, require = 1)
    private void trackerkernel$afterUntrack(ServerPlayerEntity player, CallbackInfo ci) {
        // Untrack path is not part of the probe.
    }
}
