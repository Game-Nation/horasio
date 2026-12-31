package ro.oxihybrid.core.mixin;

import java.util.function.BooleanSupplier;
import net.minecraft.world.server.ServerChunkProvider;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import ro.oxihybrid.core.hook.GcPoolHook;

/**
 * GcPool call-site: FAZA 1 receipts-only, at chunk-provider tick HEAD.
 */
@Mixin(ServerChunkProvider.class)
public abstract class GcPoolTickMixin {

    @Inject(method = "tick", require = 0, at = @At("HEAD"))
    private void oxihybrid$GcPoolTick(BooleanSupplier shouldKeepTicking, final CallbackInfo ci) {
        GcPoolHook.atTick();
    }
}
