package ro.oxihybrid.rustnet;

import io.netty.buffer.ByteBuf;
import io.netty.buffer.Unpooled;
import java.nio.ByteBuffer;
import java.util.Arrays;
import java.util.Random;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicReference;
import java.util.zip.Inflater;

/** End-to-end frame decoding by the JDK zlib reader, using real Netty buffers. */
public final class FrameEncoderTest {
    static void check(boolean condition, String text) { if (!condition) throw new AssertionError(text); }
    static int varint(ByteBuf b) {
        int value = 0;
        for (int i = 0; i < 5; i++) {
            int part = b.readUnsignedByte(); value |= (part & 127) << (7 * i);
            if ((part & 128) == 0) return value;
        }
        throw new AssertionError("invalid varint");
    }
    static void roundTrip(int n, boolean direct, int seed) throws Exception {
        byte[] bytes = new byte[n]; new Random(seed).nextBytes(bytes);
        // Exercise both incompressible and highly compressible streams.
        if ((seed & 1) == 0) for (int i = 0; i < n; i++) bytes[i] = (byte)(i % 19);
        ByteBuf in = direct ? Unpooled.directBuffer(n + 9) : Unpooled.buffer(n + 9);
        ByteBuf out = Unpooled.buffer();
        try {
            in.writeLong(0); in.writeByte(4); in.writeBytes(bytes); in.skipBytes(9);
            check(FrameEncoder.tryEncode(in, out, 256), "native must process " + n);
            check(!in.isReadable(), "input must be consumed");
            check(varint(out) == n, "uncompressed length");
            byte[] compressed = new byte[out.readableBytes()]; out.readBytes(compressed);
            Inflater inflater = new Inflater();
            try {
                inflater.setInput(compressed);
                byte[] decoded = new byte[n];
                int offset = 0;
                while (!inflater.finished() && offset < n) {
                    int count = inflater.inflate(decoded, offset, n - offset);
                    if (count == 0) break;
                    offset += count;
                }
                check(offset == n && inflater.finished() && inflater.getRemaining() == 0, "incomplete zlib frame");
                check(Arrays.equals(decoded, bytes), "decoded bytes changed");
            } finally { inflater.end(); }
        } finally { in.release(); out.release(); }
    }
    static void afterNativeRefusal() throws Exception {
        // An unfinished Finish previously poisoned a later frame, despite reset.
        int n = 2 * 1024 * 1024;
        byte[] bytes = new byte[n]; new Random(1165).nextBytes(bytes);
        ByteBuffer input = ByteBuffer.allocateDirect(n); input.put(bytes).flip();
        int bound = n + (n >>> 12) + (n >>> 14) + (n >>> 25) + 13;
        ByteBuffer output = ByteBuffer.allocateDirect(bound);
        check(NativeCodec.deflate(input, n, output) == -2, "test must force native refusal");
        roundTrip(8192, true, 12345);
    }
    public static void main(String[] args) throws Exception {
        NativeCodec.load();
        afterNativeRefusal();
        ByteBuf small = Unpooled.buffer().writeZero(255), dst = Unpooled.buffer().writeByte(42);
        try {
            check(!FrameEncoder.tryEncode(small, dst, 256), "below threshold must decline");
            check(small.readerIndex() == 0 && dst.writerIndex() == 1 && dst.getByte(0) == 42, "fallback changed buffers");
        } finally { small.release(); dst.release(); }
        ByteBuffer shared = ByteBuffer.allocateDirect(4096);
        ByteBuffer in = shared.duplicate(); in.limit(1024); in = in.slice();
        ByteBuffer overlap = shared.duplicate(); overlap.position(512); overlap = overlap.slice();
        check(NativeCodec.deflate(in, 1024, overlap) == -5, "overlapping JNI views must be refused");
        for (int n : new int[]{256, 257, 1024, 8192, 65536, 524288}) {
            roundTrip(n, false, n); roundTrip(n, true, n + 1);
        }
        AtomicReference<Throwable> failure = new AtomicReference<>();
        CountDownLatch finished = new CountDownLatch(4);
        for (int t = 0; t < 4; t++) {
            final int thread = t;
            new Thread(() -> {
                try { for (int i = 0; i < 100; i++) roundTrip(256 + (i * 67 % 8000), (i & 1) == 0, i + thread); }
                catch (Throwable e) { failure.compareAndSet(null, e); }
                finally { finished.countDown(); }
            }).start();
        }
        finished.await();
        if (failure.get() != null) throw new AssertionError("concurrent frames", failure.get());
        System.out.println("RUSTNET TEST passed: JDK inflate, heap/direct buffers, thresholds, overlap and concurrent frames; " + FrameEncoder.stats());
    }
}
