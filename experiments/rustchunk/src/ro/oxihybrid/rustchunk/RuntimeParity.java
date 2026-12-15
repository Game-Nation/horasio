package ro.oxihybrid.rustchunk;

import io.netty.buffer.ByteBuf;
import io.netty.buffer.Unpooled;
import java.lang.reflect.Constructor;
import java.lang.reflect.Method;
import java.util.Random;

/** Compare the actual runtime's original method with the injected candidate. */
final class RuntimeParity {
    private RuntimeParity() {}
    static void verify() throws Exception {
        Class<?> type = Class.forName("net.minecraft.network.PacketBuffer");
        Constructor<?> constructor = type.getConstructor(ByteBuf.class);
        Method method = type.getMethod("func_186865_a", long[].class);
        long before = WordWriter.callCount();
        try {
            for (boolean direct : new boolean[]{false, true}) {
                for (int length : new int[]{63, 64, 127, 128, 256, 1024, 8192, 8193}) {
                    long[] words = new long[length];
                    Random random = new Random(length * 19L + (direct ? 1 : 0));
                    for (int i = 0; i < length; i++) words[i] = random.nextLong();
                    ByteBuf a = direct ? Unpooled.directBuffer(length * 8 + 32) : Unpooled.buffer(length * 8 + 32);
                    ByteBuf b = direct ? Unpooled.directBuffer(length * 8 + 32) : Unpooled.buffer(length * 8 + 32);
                    try {
                        a.writeInt(0x18273645); b.writeInt(0x18273645);
                        Object original = constructor.newInstance(a), candidate = constructor.newInstance(b);
                        WordWriter.validating(false);
                        if (method.invoke(original, (Object) words) != original) throw new AssertionError("original return value");
                        WordWriter.validating(true);
                        if (method.invoke(candidate, (Object) words) != candidate) throw new AssertionError("candidate return value");
                        WordWriter.validating(false);
                        if (!a.equals(b) || a.writerIndex() != b.writerIndex()) throw new AssertionError("packet encoding differs: " + length + " direct=" + direct);
                    } finally { a.release(); b.release(); }
                }
            }
            if (WordWriter.callCount() <= before) throw new AssertionError("mixin or native fast path not invoked");
        } finally { WordWriter.validating(false); }
    }
}
