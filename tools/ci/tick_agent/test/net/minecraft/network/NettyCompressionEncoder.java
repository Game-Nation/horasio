package net.minecraft.network;
import io.netty.buffer.ByteBuf;
import io.netty.channel.ChannelHandlerContext;
public class NettyCompressionEncoder {
    public void encode(ChannelHandlerContext ctx, ByteBuf input, ByteBuf output) {
        for (int i = 0; i < 1000; i++) Math.sqrt(i);
    }
}
