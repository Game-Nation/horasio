package bench.oxiprobe.mixin;

import net.minecraft.entity.LivingEntity;
import net.minecraft.entity.player.PlayerEntity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/**
 * BENCH-ONLY A/B arm (not gameplay, off unless -Doxi.aithrottle=true).
 * Idea: skip most living-entity ticks when no player is within 32 blocks, so the
 * cost of mob AI far from players is measured. Entities with a player near them
 * are never touched. Target is Entity tick func_70071_h_ as declared on LivingEntity (seen in the lithium debug stack); require=0
 * so a missing name is a no-op, and the run notice shows whether it applied.
 */
@Mixin(LivingEntity.class)
public abstract class AiThrottleProbeMixin {

    @Inject(method = "func_70071_h_", at = @At("HEAD"), cancellable = true, require = 0)
    private void oxi$throttle(CallbackInfo ci) {
        if (!Boolean.getBoolean("oxi.aithrottle")) {
            return;
        }
        LivingEntity self = (LivingEntity) (Object) this;
        if (self instanceof PlayerEntity) {
            return;
        }
        if (self.ticksExisted % 4 == 0) {
            return;
        }
        if (self.world.getClosestPlayer(self.getPosX(), self.getPosY(), self.getPosZ(), 32.0D, false) != null) {
            return;
        }
        ci.cancel();
    }
}
