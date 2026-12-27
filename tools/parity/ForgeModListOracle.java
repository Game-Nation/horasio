import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.lang.reflect.Constructor;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Calls a separately supplied actual Forge S2CModList.encode. No game code is bundled. */
public final class ForgeModListOracle {
    public static void main(String[] args) throws Exception {
        Class<?> location = Class.forName("net.minecraft.util.ResourceLocation");
        Class<?> packet = Class.forName("net.minecraft.network.PacketBuffer");
        Class<?> byteBuf = Class.forName("io.netty.buffer.ByteBuf");
        Class<?> unpooled = Class.forName("io.netty.buffer.Unpooled");
        Class<?> message = Class.forName("net.minecraftforge.fml.network.FMLHandshakeMessages$S2CModList");
        Constructor<?> loc = location.getConstructor(String.class);
        Constructor<?> packetCtor = packet.getConstructor(byteBuf);
        Constructor<?> messageCtor = message.getDeclaredConstructor(List.class, Map.class, List.class);
        messageCtor.setAccessible(true);
        Method buffer = unpooled.getMethod("buffer");
        Method encode = message.getMethod("encode", packet);
        Method size = byteBuf.getMethod("readableBytes");
        Method read = byteBuf.getMethod("readBytes", byte[].class);
        Method release = byteBuf.getMethod("release");
        try (BufferedReader input = new BufferedReader(new InputStreamReader(System.in, "UTF-8"))) {
            for (String line; (line = input.readLine()) != null;) {
                String[] fields = line.split("\\|", -1);
                if (fields.length != 3) throw new IllegalArgumentException("bad corpus line");
                Object raw = null;
                try {
                    List<String> mods = list(fields[0]);
                    Map<Object, String> channels = new LinkedHashMap<>();
                    for (String entry : list(fields[1])) {
                        String[] kv = entry.split("=", -1);
                        if (kv.length != 2) throw new IllegalArgumentException("bad channel");
                        if (channels.put(loc.newInstance(kv[0]), kv[1]) != null)
                            throw new IllegalArgumentException("duplicate canonical channel in corpus");
                    }
                    List<Object> registries = new ArrayList<>();
                    for (String entry : list(fields[2])) registries.add(loc.newInstance(entry));
                    Object msg = messageCtor.newInstance(mods, channels, registries);
                    raw = buffer.invoke(null);
                    Object buf = packetCtor.newInstance(raw);
                    encode.invoke(msg, buf);
                    byte[] result = new byte[(Integer) size.invoke(raw)];
                    read.invoke(raw, (Object) result);
                    StringBuilder hex = new StringBuilder();
                    for (byte b : result) hex.append(String.format("%02x", b & 255));
                    System.out.println("OK:" + hex);
                } catch (InvocationTargetException error) {
                    String kind = error.getCause().getClass().getName();
                    if (kind.equals("net.minecraft.util.ResourceLocationException")) System.out.println("ERR:resource");
                    else if (kind.equals("io.netty.handler.codec.EncoderException")) System.out.println("ERR:length");
                    else throw error;
                } finally {
                    if (raw != null) release.invoke(raw);
                }
            }
        }
    }
    private static List<String> list(String field) {
        List<String> result = new ArrayList<>();
        if (!field.isEmpty()) for (String s : field.split(",", -1)) result.add(s);
        return result;
    }
}
