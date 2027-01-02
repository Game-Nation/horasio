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
        // rs-259: FAZA 1 tick_budget — masuratoarea reala a tick-ului
        // (durata + verdict buget 50 ms). Fail-open; RETURN e in poarta
        // de mai jos.
        try {
            ro.oxihybrid.core.hook.TickBudgetHook.onTickStart();
        } catch (Throwable t) {
            // masuratoarea nu poate rupe tick-ul
        }
    }

    @Inject(method = "tick", require = 0, at = @At("RETURN"))
    private void oxihybrid$GcPoolTickEnd(BooleanSupplier shouldKeepTicking, final CallbackInfo ci) {
        try {
            ro.oxihybrid.core.hook.TickBudgetHook.onTickEnd();
        } catch (Throwable t) {
            // masuratoarea nu poate rupe tick-ul
        }
    }
}
