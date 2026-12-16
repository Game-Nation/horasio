// Invokes the caller-supplied, unmodified Minecraft 1.16.5 PacketBuffer.
// No Minecraft code is included or redistributed here.
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.lang.reflect.Constructor;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;

public final class PacketWordsOracle {
    public static void main(String[] args) throws Exception {
        Class<?> byteBuf = Class.forName("io.netty.buffer.ByteBuf");
        Class<?> unpooled = Class.forName("io.netty.buffer.Unpooled");
        Class<?> packetBuffer = Class.forName("net.minecraft.network.PacketBuffer");
        Constructor<?> constructor = packetBuffer.getConstructor(byteBuf);
        Method encode = packetBuffer.getMethod("func_186865_a", long[].class);
        Method allocate = unpooled.getMethod("buffer", int.class);
        Method readable = byteBuf.getMethod("readableBytes");
        Method index = byteBuf.getMethod("readerIndex");
        Method getBytes = byteBuf.getMethod("getBytes", int.class, byte[].class);
        Method release = byteBuf.getMethod("release");
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.US_ASCII));
        String line;
        while ((line = in.readLine()) != null) {
            line = line.trim();
            String[] parts = line.equals("-") ? new String[0] : line.split("\\s+");
            if (parts.length > 8192) throw new IllegalArgumentException("too many words");
            long[] words = new long[parts.length];
            for (int i = 0; i < parts.length; i++) words[i] = Long.parseUnsignedLong(parts[i], 16);
            Object buffer = allocate.invoke(null, words.length * 8 + 16);
            try {
                Object packet = constructor.newInstance(buffer);
                encode.invoke(packet, (Object) words);
                byte[] bytes = new byte[(Integer) readable.invoke(buffer)];
                getBytes.invoke(buffer, (Integer) index.invoke(buffer), bytes);
                StringBuilder out = new StringBuilder(bytes.length * 2);
                for (byte b : bytes) out.append(String.format("%02x", b & 255));
                System.out.println(out);
            } finally { release.invoke(buffer); }
        }
    }
}
