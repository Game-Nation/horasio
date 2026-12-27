import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;

/** Calls actual Forge FMLLoginWrapper.wrapPacket on synthetic payloads. */
public final class ForgeWrapperOracle {
    public static void main(String[] args) throws Exception {
        Class<?> locClass = Class.forName("net.minecraft.util.ResourceLocation");
        Class<?> packetClass = Class.forName("net.minecraft.network.PacketBuffer");
        Class<?> byteBuf = Class.forName("io.netty.buffer.ByteBuf");
        Class<?> unpooled = Class.forName("io.netty.buffer.Unpooled");
        Class<?> wrapperClass = Class.forName("net.minecraftforge.fml.network.FMLLoginWrapper");
        // Avoid starting Forge networking/registries. wrapPacket does not read
        // instance fields; Unsafe is used only to construct this test receiver.
        Class<?> unsafeClass = Class.forName("sun.misc.Unsafe");
        Field field = unsafeClass.getDeclaredField("theUnsafe"); field.setAccessible(true);
        Object wrapper = unsafeClass.getMethod("allocateInstance", Class.class).invoke(field.get(null), wrapperClass);
        Method wrap = wrapperClass.getDeclaredMethod("wrapPacket", locClass, packetClass); wrap.setAccessible(true);
        Object channel = locClass.getConstructor(String.class).newInstance("fml:handshake");
        Constructor<?> packet = packetClass.getConstructor(byteBuf);
        Method buffer = unpooled.getMethod("buffer"), write = byteBuf.getMethod("writeBytes", byte[].class);
        Method skip = byteBuf.getMethod("skipBytes", int.class), read = byteBuf.getMethod("readBytes", byte[].class);
        Method readable = byteBuf.getMethod("readableBytes"), reader = byteBuf.getMethod("readerIndex");
        Method writer = byteBuf.getMethod("writerIndex"), release = byteBuf.getMethod("release");
        try (BufferedReader input = new BufferedReader(new InputStreamReader(System.in, "UTF-8"))) {
            for (String line; (line = input.readLine()) != null;) {
                String[] fields = line.split(":", -1);
                if (fields.length != 2) throw new IllegalArgumentException("bad input");
                int prefix = Integer.parseInt(fields[0]);
                byte[] payload = unhex(fields[1]);
                Object raw = buffer.invoke(null), result = null;
                try {
                    write.invoke(raw, (Object)new byte[prefix]);
                    write.invoke(raw, (Object)payload);
                    skip.invoke(raw, prefix);
                    int before = (Integer)reader.invoke(raw), end = (Integer)writer.invoke(raw);
                    result = wrap.invoke(wrapper, channel, packet.newInstance(raw));
                    if ((Integer)reader.invoke(raw) != before + payload.length || (Integer)writer.invoke(raw) != end)
                        throw new AssertionError("unexpected Java source buffer indices");
                    byte[] bytes = new byte[(Integer)readable.invoke(result)];
                    read.invoke(result, (Object)bytes);
                    System.out.println("OK:" + hex(bytes));
                } finally {
                    if (result != null) release.invoke(result);
                    release.invoke(raw);
                }
            }
        }
    }
    private static byte[] unhex(String value) {
        if ((value.length() & 1) != 0) throw new IllegalArgumentException("odd hex");
        byte[] bytes = new byte[value.length() / 2];
        for (int i = 0; i < bytes.length; i++) {
            int hi = Character.digit(value.charAt(i * 2), 16), lo = Character.digit(value.charAt(i * 2 + 1), 16);
            if (hi < 0 || lo < 0) throw new IllegalArgumentException("bad hex");
            bytes[i] = (byte)((hi << 4) | lo);
        }
        return bytes;
    }
    private static String hex(byte[] bytes) {
        char[] alphabet = "0123456789abcdef".toCharArray(), result = new char[bytes.length * 2];
        for (int i = 0; i < bytes.length; i++) {
            result[i * 2] = alphabet[(bytes[i] & 255) >>> 4];
            result[i * 2 + 1] = alphabet[bytes[i] & 15];
        }
        return new String(result);
    }
}
