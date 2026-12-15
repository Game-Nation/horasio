package ro.oxihybrid.rustnet;

import io.netty.buffer.ByteBuf;
import io.netty.buffer.Unpooled;
import java.lang.reflect.Field;
import java.nio.ByteBuffer;

/** One fresh JVM/thread: inspect retained output capacity, not RSS or peak memory. */
public final class ScratchCapacityTest {
    public static void main(String[] args) throws Exception {
        NativeCodec.load();
        int n = Integer.parseInt(args[0]);
        ByteBuf input = Unpooled.directBuffer(n).writeZero(n), output = Unpooled.buffer();
        try {
            if (!FrameEncoder.tryEncode(input, output, 256)) throw new AssertionError("native declined");
            Field local = FrameEncoder.class.getDeclaredField("SCRATCH"); local.setAccessible(true);
            Object scratch = ((ThreadLocal<?>) local.get(null)).get();
            Field field = scratch.getClass().getDeclaredField("output"); field.setAccessible(true);
            System.out.println("input=" + n + " retained_output_capacity=" + ((ByteBuffer)field.get(scratch)).capacity());
        } finally { input.release(); output.release(); }
    }
}
