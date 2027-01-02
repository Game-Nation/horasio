package ro.oxihybrid.core.mixin;

import net.minecraft.entity.MobEntity;
import net.minecraft.world.server.ServerWorld;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import ro.oxihybrid.core.hook.EntityDecideHook;

/**
 * AI call-site (kernel #26): a far, calm mob runs serverAiStep every 4th
 * tick — the Pufferfish-proven "dab" idea; near/urgent mobs are vanilla.
 * SRG names, four-line shape: ask the hook, use the answer.
 */
@Mixin(MobEntity.class)
public abstract class MobAiStepMixin {

    @Inject(method = "func_70632_aY", require = 0, at = @At("HEAD"), cancellable = true)
    private void oxihybrid$decideServerAiStep(final CallbackInfo ci) {
        final MobEntity self = (MobEntity) (Object) this;
        if (!(self.field_70170_p instanceof ServerWorld)) {
            return;
        }
        int flagsAi = 0;
        if (self.func_70638_az() != null) {
            flagsAi |= EntityDecideHook.F_GOAL;
        }
        if (self.field_70737_aN > 0) {
            flagsAi |= EntityDecideHook.F_HURT;
        }
        if (self.func_70090_H() || self.func_180799_ab()) {
            flagsAi |= EntityDecideHook.F_WATER;
        }
        int dist2 = EntityDecideHook.FAR_DIST2;
        for (final Object o : ((ServerWorld) self.field_70170_p).func_73033_a()) {
            final net.minecraft.entity.player.PlayerEntity p =
                    (net.minecraft.entity.player.PlayerEntity) o;
            if (p != null && p.func_70089_S()) {
                final double dx = p.func_226277_ct_() - self.func_226277_ct_();
                final double dy = p.func_226278_cy_() - self.func_226278_cy_();
                final double dz = p.func_226281_cx_() - self.func_226281_cx_();
                final int d2 = (int) (dx * dx + dy * dy + dz * dz);
                if (d2 < dist2) {
                    dist2 = d2;
                }
            }
        }
        // PH_* and F_* share values 1/2/4/8 -- they must NEVER be OR-ed
        // together; the kernel reads the distance from dist2, not from flags.
        if (EntityDecideHook.aiSkip(flagsAi, dist2,
                self.field_70170_p.func_82737_E())) {
            ci.cancel();
            return;
        }
        // rs-259: FAZA 1 Navigator — paritatea A* pe drumurile reale
        // (coridor unic, spectator, fail-open, cap). Un pas de AI poate
        // duce un drum; umbra nu decide nimic.
        try {
            ro.oxihybrid.core.nav.NavigatorShadow.onAiStep(self);
        } catch (Throwable t) {
            // numarat in clasa; pasul de AI continua vanilla
        }
    }
}
