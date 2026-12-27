import java.io.*;
import java.lang.reflect.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

/** Calls the actual separately supplied Forge C2SModListReply.decode. */
public final class ForgeReplyOracle {
    static String hex(byte[] data) {
        char[] digits = "0123456789abcdef".toCharArray(), out = new char[data.length * 2];
        for (int i = 0; i < data.length; i++) { out[2*i] = digits[(data[i] & 255) >>> 4]; out[2*i+1] = digits[data[i] & 15]; }
        return new String(out);
    }
    static byte[] unhex(String value) {
        if ((value.length() & 1) != 0) throw new IllegalArgumentException("odd hex");
        byte[] result = new byte[value.length()/2];
        for (int i=0; i<result.length; i++) {
            int h=Character.digit(value.charAt(i*2),16), l=Character.digit(value.charAt(i*2+1),16);
            if (h<0 || l<0) throw new IllegalArgumentException("bad hex");
            result[i]=(byte)((h<<4)|l);
        }
        return result;
    }
    static String str(Object obj) { return hex(obj.toString().getBytes(StandardCharsets.UTF_8)); }
    static String list(List<?> list) {
        List<String> result = new ArrayList<>();
        for (Object v : list) result.add(str(v));
        return String.join(",", result);
    }
    static String map(Map<?,?> map) {
        TreeMap<String,String> sorted = new TreeMap<>();
        for (Map.Entry<?,?> e : map.entrySet()) sorted.put(e.getKey().toString(), e.getValue().toString());
        List<String> result = new ArrayList<>();
        for (Map.Entry<String,String> e : sorted.entrySet()) result.add(str(e.getKey())+"="+str(e.getValue()));
        return String.join(",", result);
    }
    public static void main(String[] args) throws Exception {
        Class<?> packet = Class.forName("net.minecraft.network.PacketBuffer"), buf = Class.forName("io.netty.buffer.ByteBuf");
        Class<?> unpooled = Class.forName("io.netty.buffer.Unpooled");
        Class<?> msg = Class.forName("net.minecraftforge.fml.network.FMLHandshakeMessages$C2SModListReply");
        Method wrap = unpooled.getMethod("wrappedBuffer", byte[].class), decode = msg.getMethod("decode", packet);
        Method mods = msg.getMethod("getModList"), channels = msg.getMethod("getChannels"), registries = msg.getMethod("getRegistries");
        Method readable = buf.getMethod("readableBytes"), release = buf.getMethod("release");
        try (BufferedReader input = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8))) {
            for (String line; (line=input.readLine()) != null;) {
                Object raw=wrap.invoke(null, (Object)unhex(line));
                try {
                    Object result=decode.invoke(null, packet.getConstructor(buf).newInstance(raw));
                    System.out.println("OK:"+list((List<?>)mods.invoke(result))+"|"+map((Map<?,?>)channels.invoke(result))+"|"+map((Map<?,?>)registries.invoke(result))+"|"+readable.invoke(raw));
                } finally { release.invoke(raw); }
            }
        }
    }
}
