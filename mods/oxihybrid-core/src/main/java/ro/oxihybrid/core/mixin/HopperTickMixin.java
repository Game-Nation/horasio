package ro.oxihybrid.core.mixin;

import net.minecraft.tileentity.TileEntity;
import net.minecraft.tileentity.TileEntityHopper;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import ro.oxihybrid.core.hook.HopperDecideHook;

/**
 * Hopper call-site (kernel #27): the batch decision at updateHopper HEAD.
 * SRG names, four-line shape like physics/AI: ask the hook, use the answer.
 * FAZA 1 = the hook never cancels — this mixin can only add receipts.
 */
@Mixin(TileEntityHopper.class)
public abstract class HopperTickMixin {

    @Shadow
    public int field_145892_a;

    @Shadow
    public net.minecraft.world.World field_145850_b;

    @Inject(method = "func_145887_i", require = 0, at = @At("HEAD"), cancellable = true)
    private void oxihybrid$hopperDecide(final CallbackInfo ci) {
        final TileEntityHopper self = (TileEntityHopper) (Object) this;
        final long tick = (this.field_145850_b == null) ? 0L
                : this.field_145850_b.func_82737_E();
        if (HopperDecideHook.updateSkip(self, this.field_145892_a, tick)) {
            ci.cancel();
        }
    }
}
