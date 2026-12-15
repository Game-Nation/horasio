// Invoke a method from a user-supplied 1.16.5 server and Netty runtime.
// Method naming depends on the supplied mappings. No game code is included.
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.lang.reflect.Constructor;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;

public final class VarIntOracle {
    public static void main(String[] args) throws Exception {
        if (args.length != 1) throw new IllegalArgumentException("supply exact mapped writeVarInt method name");
        Class<?> byteBuf = Class.forName("io.netty.buffer.ByteBuf");
        Class<?> unpooled = Class.forName("io.netty.buffer.Unpooled");
        Class<?> packetBuffer = Class.forName("net.minecraft.network.PacketBuffer");
        Constructor<?> constructor = packetBuffer.getConstructor(byteBuf);
        Method encode = packetBuffer.getMethod(args[0], int.class);
        Method allocate = unpooled.getMethod("buffer", int.class);
        Method readable = byteBuf.getMethod("readableBytes");
        Method index = byteBuf.getMethod("readerIndex");
        Method getBytes = byteBuf.getMethod("getBytes", int.class, byte[].class);
        Method release = byteBuf.getMethod("release");
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.US_ASCII));
        String line;
        while ((line = in.readLine()) != null) {
            int value = Integer.parseInt(line.trim());
            Object buffer = allocate.invoke(null, 8);
            try {
                Object packet = constructor.newInstance(buffer);
                encode.invoke(packet, value);
                byte[] bytes = new byte[(Integer) readable.invoke(buffer)];
                getBytes.invoke(buffer, (Integer) index.invoke(buffer), bytes);
                StringBuilder out = new StringBuilder(bytes.length * 2);
                for (byte b : bytes) out.append(String.format("%02x", b & 255));
                System.out.println(out);
            } finally { release.invoke(buffer); }
        }
    }
}
