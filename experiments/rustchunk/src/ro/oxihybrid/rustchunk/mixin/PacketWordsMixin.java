package ro.oxihybrid.rustchunk.mixin;
import io.netty.buffer.ByteBuf;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
import ro.oxihybrid.rustchunk.WordWriter;
@Mixin(targets = "net.minecraft.network.PacketBuffer", remap = false)
public abstract class PacketWordsMixin {
    @Inject(method = "func_186865_a([J)Lnet/minecraft/network/PacketBuffer;", at = @At("HEAD"), cancellable = true, remap = false)
    private void rustchunk$writeWords(long[] data, CallbackInfoReturnable<Object> result) {
        if (WordWriter.write((ByteBuf) (Object) this, data)) result.setReturnValue(this);
    }
}
