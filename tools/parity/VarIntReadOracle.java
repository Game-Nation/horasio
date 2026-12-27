// Reflectively invoke an operator-supplied Minecraft 1.16.5 PacketBuffer.
// No game code or runtime is distributed by this probe.
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.lang.reflect.Constructor;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;

public final class VarIntReadOracle {
    public static void main(String[] args) throws Exception {
        if (args.length != 1) throw new IllegalArgumentException("supply exact readVarInt method name");
        Class<?> byteBuf = Class.forName("io.netty.buffer.ByteBuf");
        Class<?> unpooled = Class.forName("io.netty.buffer.Unpooled");
        Class<?> packetBuffer = Class.forName("net.minecraft.network.PacketBuffer");
        Constructor<?> constructor = packetBuffer.getConstructor(byteBuf);
        Method read = packetBuffer.getMethod(args[0]);
        Method wrap = unpooled.getMethod("wrappedBuffer", byte[].class);
        Method index = byteBuf.getMethod("readerIndex");
        Method release = byteBuf.getMethod("release");
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.US_ASCII));
        String line;
        while ((line = in.readLine()) != null) {
            if (line.equals("-")) line = "";
            if ((line.length() & 1) != 0) throw new IllegalArgumentException("invalid hex");
            byte[] bytes = new byte[line.length() / 2];
            for (int i = 0; i < bytes.length; i++) {
                bytes[i] = (byte) Integer.parseInt(line.substring(i * 2, i * 2 + 2), 16);
            }
            Object buffer = wrap.invoke(null, (Object) bytes);
            try {
                Object packet = constructor.newInstance(buffer);
                try {
                    int result = (Integer) read.invoke(packet);
                    System.out.println("ok:" + result + ":" + index.invoke(buffer));
                } catch (InvocationTargetException error) {
                    Throwable cause = error.getCause();
                    String name;
                    if (cause instanceof IndexOutOfBoundsException) name = "incomplete";
                    else if (cause.getClass() == RuntimeException.class && "VarInt too big".equals(cause.getMessage())) name = "too_big";
                    else throw error;
                    System.out.println(name + ":" + index.invoke(buffer));
                }
            } finally {
                release.invoke(buffer);
            }
        }
    }
}
