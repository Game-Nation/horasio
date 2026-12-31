package ro.oxihybrid.core.mixin;

import net.minecraft.tileentity.AbstractFurnaceTileEntity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import ro.oxihybrid.core.hook.StoveCookHook;

/**
 * Furnace call-site (kernel {@code stove_cook}): receipts at tick HEAD.
 * SRG name from the house SRG ledger (srg-research v17, motor self-validant:
 * furnace.tick = func_73660_a), four-line shape like physics/AI/hoppers.
 * FAZA 1 = the mixin never cancels and reads NO private fields (no ledger
 * entry for them yet — the no-invented-hash rule): the hook gets synthetic
 * counters, the receipts only prove the call-site loads and the kernel
 * answers. FAZA 2 shadows the real cook fields and lets the kernel decide
 * the progress write.
 */
@Mixin(AbstractFurnaceTileEntity.class)
public abstract class FurnaceTickMixin {

    @Inject(method = "func_73660_a", require = 0, at = @At("HEAD"))
    private void oxihybrid$stoveDecide(final CallbackInfo ci) {
        StoveCookHook.atTick(this, 0, 1, false);
    }
}
