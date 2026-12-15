package ro.oxihybrid.rustnet;

import io.netty.buffer.ByteBuf;
import io.netty.buffer.Unpooled;
import io.netty.channel.ChannelHandlerContext;
import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.Random;
import java.util.zip.Deflater;
import java.util.zip.Inflater;

/** Compares RustNet with a separately supplied actual 1.16.5 encoder, without booting a server. */
public final class VanillaCompressionOracleTest {
    private static final Class<?> ENCODER;
    private static final Constructor<?> CONSTRUCTOR;
    private static final Method ENCODE;
    private static final Field DEFLATER;
    static {
        try {
            ENCODER = Class.forName("net.minecraft.network.NettyCompressionEncoder");
            CONSTRUCTOR = ENCODER.getConstructor(int.class);
            ENCODE = ENCODER.getDeclaredMethod("encode", ChannelHandlerContext.class, ByteBuf.class, ByteBuf.class);
            ENCODE.setAccessible(true);
            DEFLATER = ENCODER.getDeclaredField("field_179300_b");
            DEFLATER.setAccessible(true);
        } catch (ReflectiveOperationException e) { throw new ExceptionInInitializerError(e); }
    }
    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
    private static int varint(ByteBuf input) {
        int value = 0;
        for (int shift = 0; shift < 35; shift += 7) {
            int b = input.readUnsignedByte(); value |= (b & 127) << shift;
            if ((b & 128) == 0) return value;
        }
        throw new AssertionError("bad VarInt");
    }
    private static byte[] payload(ByteBuf framed, int expectedLength, boolean compressed) throws Exception {
        int prefix = varint(framed);
        check(prefix == (compressed ? expectedLength : 0), "incorrect length prefix");
        byte[] body = new byte[framed.readableBytes()]; framed.readBytes(body);
        if (!compressed) return body;
        Inflater inflater = new Inflater();
        try {
            inflater.setInput(body);
            byte[] decoded = new byte[expectedLength];
            int used = 0;
            while (!inflater.finished() && used < decoded.length) {
                int n = inflater.inflate(decoded, used, decoded.length - used);
                if (n == 0) break;
                used += n;
            }
            check(used == expectedLength && inflater.finished() && inflater.getRemaining() == 0,
                  "incomplete or trailing compressed stream");
            return decoded;
        } finally { inflater.end(); }
    }
    private static ByteBuf source(byte[] bytes, boolean direct) {
        ByteBuf b = direct ? Unpooled.directBuffer(bytes.length + 3) : Unpooled.buffer(bytes.length + 3);
        b.writeMedium(0x123456); b.writeBytes(bytes); b.skipBytes(3); return b;
    }
    private static void run(byte[] data, int threshold, boolean direct) throws Exception {
        Object encoder = CONSTRUCTOR.newInstance(threshold);
        ByteBuf javaInput = source(data, direct), rustInput = source(data, direct);
        ByteBuf javaOutput = Unpooled.buffer().writeByte(42), rustOutput = Unpooled.buffer().writeByte(42);
        try {
            ENCODE.invoke(encoder, null, javaInput, javaOutput);
            int before = rustInput.readerIndex();
            boolean handled = FrameEncoder.tryEncode(rustInput, rustOutput, threshold);
            if (!handled) {
                check(rustInput.readerIndex() == before && rustOutput.writerIndex() == 1 && rustOutput.getByte(0) == 42,
                      "fallback mutated buffers");
                ENCODE.invoke(encoder, null, rustInput, rustOutput);
            }
            check(javaInput.readerIndex() == rustInput.readerIndex(), "input consumption differs");
            check(javaOutput.readByte() == 42 && rustOutput.readByte() == 42, "output prefix changed");
            // Exact frame bytes only for vanilla fallback; zlib levels can differ on native success.
            if (!handled) check(javaOutput.equals(rustOutput), "fallback bytes differ");
            boolean compressed = data.length >= threshold;
            if (compressed && data.length == 0) {
                // Inflater needs an output byte to consume an empty compressed stream.
                check(javaOutput.equals(rustOutput), "empty fallback differs");
            } else {
                byte[] expected = payload(javaOutput, data.length, compressed);
                byte[] actual = payload(rustOutput, data.length, compressed);
                check(Arrays.equals(expected, data) && Arrays.equals(actual, expected), "decoded payload differs");
            }
        } finally {
            ((Deflater) DEFLATER.get(encoder)).end();
            javaInput.release(); rustInput.release(); javaOutput.release(); rustOutput.release();
        }
    }
    public static void main(String[] args) throws Exception {
        NativeCodec.load();
        Random rng = new Random(1165);
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        int cases = 0;
        for (int size : new int[]{0, 1, 255, 256, 257, 511, 1024, 8192, 65536, 524288, 2097152, 2097153}) {
            for (int pattern = 0; pattern < 2; pattern++) {
                byte[] data = new byte[size]; rng.nextBytes(data);
                if (pattern == 0) for (int i = 0; i < size; i++) data[i] = (byte)(i % 19);
                digest.update(data);
                for (int threshold : new int[]{0, 256, 4096}) {
                    try { run(data, threshold, (cases & 1) == 0); }
                    catch (Throwable failure) { throw new AssertionError("size=" + size + " pattern=" + pattern + " threshold=" + threshold + " case=" + cases + " " + FrameEncoder.stats(), failure); }
                    cases++;
                }
            }
        }
        for (int i = 0; i < 400; i++) {
            byte[] data = new byte[rng.nextInt(16385)]; rng.nextBytes(data); digest.update(data);
            int threshold = i % 2 == 0 ? 256 : 4096;
            run(data, threshold, (i & 1) == 0); cases++;
        }
        StringBuilder hash = new StringBuilder();
        for (byte b : digest.digest()) hash.append(String.format("%02x", b & 255));
        System.out.println("RUSTNET ORACLE cases=" + cases + " seed=1165 inputs_sha256=" + hash + " " + FrameEncoder.stats());
    }
}
