package ro.oxihybrid.core.mixin;

import net.minecraft.entity.LivingEntity;
import net.minecraft.util.math.vector.Vector3d;
import net.minecraft.world.server.ServerWorld;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import ro.oxihybrid.core.hook.EntityDecideHook;

/**
 * Physics call-site (kernel #28): a resting entity skips travel this tick —
 * the Pufferfish-proven "sleeping entities" idea; the decision belongs to
 * the hook, the mixin stays small. SRG names everywhere (compile + runtime
 * are the obfuscated pair), exactly like every mixin in this package.
 */
@Mixin(LivingEntity.class)
public abstract class LivingEntityPhysicsMixin {

    @Inject(method = "func_213352_e", require = 0, at = @At("HEAD"), cancellable = true)
    private void oxihybrid$decideTravel(final Vector3d travelVector, final CallbackInfo ci) {
        final LivingEntity self = (LivingEntity) (Object) this;
        int flags = EntityDecideHook.PH_FAR; // cleared below when a player is near
        if (self.func_199227_a()) {
            flags |= EntityDecideHook.PH_ON_GROUND;
        }
        if (self.func_213317_d().lengthSquared() == 0.0D) {
            flags |= EntityDecideHook.PH_VELOCITY_0;
        }
        if (self.field_70737_aN > 0) {
            flags |= EntityDecideHook.PH_HURT;
        }
        if (self.func_70055_a()) {
            flags |= EntityDecideHook.PH_IN_FLUID;
        }
        if (self.func_184187_bx()) {
            flags |= EntityDecideHook.PH_RIDDEN;
        }
        if (self.field_70170_p instanceof ServerWorld) {
            for (final Object o : ((ServerWorld) self.field_70170_p).func_73033_a()) {
                final net.minecraft.entity.player.PlayerEntity p =
                        (net.minecraft.entity.player.PlayerEntity) o;
                if (p != null && p.func_70089_S()) {
                    final double dx = p.func_226277_ct_() - self.func_226277_ct_();
                    final double dy = p.func_226278_cy_() - self.func_226278_cy_();
                    final double dz = p.func_226281_cx_() - self.func_226281_cx_();
                    if (dx * dx + dy * dy + dz * dz < (double) EntityDecideHook.FAR_DIST2) {
                        flags &= ~EntityDecideHook.PH_FAR;
                        break;
                    }
                }
            }
        }
        if (EntityDecideHook.physicsSkip(flags, self.field_70170_p.func_82737_E())) {
            ci.cancel();
        }
    }
}
