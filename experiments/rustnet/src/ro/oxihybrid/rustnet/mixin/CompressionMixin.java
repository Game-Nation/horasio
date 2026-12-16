package ro.oxihybrid.rustnet.mixin;

import ro.oxihybrid.rustnet.FrameEncoder;

import io.netty.buffer.ByteBuf;
import io.netty.channel.ChannelHandlerContext;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Experimental: replace the complete frame, never an individual Deflater call. */
@Mixin(targets = "net.minecraft.network.NettyCompressionEncoder", remap = false)
public abstract class CompressionMixin {
    @Shadow(remap = false) private int field_179301_c;

    @Inject(method = "encode(Lio/netty/channel/ChannelHandlerContext;Lio/netty/buffer/ByteBuf;Lio/netty/buffer/ByteBuf;)V",
            at = @At("HEAD"), cancellable = true, remap = false)
    private void rustnet$encode(ChannelHandlerContext context, ByteBuf input, ByteBuf output, CallbackInfo ci) {
        if (FrameEncoder.tryEncode(input, output, field_179301_c)) ci.cancel();
    }
}
