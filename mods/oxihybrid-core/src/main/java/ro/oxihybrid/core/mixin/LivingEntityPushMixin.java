package ro.oxihybrid.core.mixin;

import net.minecraft.entity.LivingEntity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import ro.oxihybrid.core.hook.CrammingDecideHook;

/**
 * Cramming call-site (kernel #31): the decision at pushEntities HEAD.
 * SRG name {@code func_85033_bc} confirmed by the official join
 * (srg-research: server.txt 41285beda x joined.tsrg, descriptor-matched).
 * Four-line shape like physics/AI/hopper: ask the hook, use the answer.
 * FAZA 1 = the hook never cancels — this mixin can only add receipts.
 */
@Mixin(LivingEntity.class)
public abstract class LivingEntityPushMixin {

    @Shadow
    public net.minecraft.world.World field_70170_p;

    @Inject(method = "func_85033_bc", require = 0, at = @At("HEAD"), cancellable = true)
    private void oxihybrid$crammingDecide(final CallbackInfo ci) {
        final LivingEntity self = (LivingEntity) (Object) this;
        final long tick = (this.field_70170_p == null) ? 0L
                : this.field_70170_p.func_82737_E();
        if (CrammingDecideHook.pushSkip(self, tick)) {
            ci.cancel();
        }
    }
}
