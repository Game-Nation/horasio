package ro.oxihybrid.core.mixin;

import java.util.function.BooleanSupplier;
import net.minecraft.world.server.ServerChunkProvider;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import ro.oxihybrid.core.hook.MultiversionHook;

/**
 * Multiversion call-site: FAZA 1 receipts-only, at chunk-provider tick HEAD.
 */
@Mixin(ServerChunkProvider.class)
public abstract class MultiversionTickMixin {

    @Inject(method = "tick", require = 0, at = @At("HEAD"))
    private void oxihybrid$MultiversionTick(BooleanSupplier shouldKeepTicking, final CallbackInfo ci) {
        MultiversionHook.atTick();
    }
}
