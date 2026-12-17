package ro.oxihybrid.core.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import ro.oxihybrid.core.hook.LightCallProbe;

/**
 * Server-only timing probe for the vanilla light node update. Targets are given
 * by name so this file does not depend on the Minecraft classes at compile time.
 * It only measures; it never replaces the value the vanilla method returns.
 */
@Mixin(targets = {
        "net.minecraft.world.lighting.BlockLightEngine",
        "net.minecraft.world.lighting.SkyLightEngine"
})
public abstract class LightCallProbeMixin {

    @Inject(method = "func_215480_b", at = @At("HEAD"), require = 0)
    private void oxi$probeEnter(long a, long b, int c, CallbackInfoReturnable<Integer> cir) {
        LightCallProbe.enter();
    }

    @Inject(method = "func_215480_b", at = @At("RETURN"), require = 0)
    private void oxi$probeExit(long a, long b, int c, CallbackInfoReturnable<Integer> cir) {
        LightCallProbe.exit();
    }
}
