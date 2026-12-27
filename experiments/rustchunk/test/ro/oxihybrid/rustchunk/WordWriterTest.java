package ro.oxihybrid.rustchunk;
import io.netty.buffer.ByteBuf;
import io.netty.buffer.Unpooled;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.Random;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicReference;

public final class WordWriterTest {
    private static void check(boolean condition, String message) { if (!condition) throw new AssertionError(message); }
    private static void varint(ByteBuf b, int x) { while ((x & ~127) != 0) { b.writeByte((x & 127) | 128); x >>>= 7; } b.writeByte(x); }
    private static void oracle(ByteBuf b, long[] words) { varint(b, words.length); for (long word : words) b.writeLong(word); }
    private static void test(int length, boolean direct, int seed) {
        long[] words = new long[length]; Random random = new Random(seed);
        for (int i = 0; i < length; i++) words[i] = random.nextLong();
        ByteBuf expected = direct ? Unpooled.directBuffer(length * 8 + 16) : Unpooled.buffer(length * 8 + 16);
        ByteBuf actual = direct ? Unpooled.directBuffer(length * 8 + 16) : Unpooled.buffer(length * 8 + 16);
        try {
            expected.writeInt(seed); actual.writeInt(seed);
            oracle(expected, words);
            check(WordWriter.write(actual, words), "native refused " + length);
            check(expected.equals(actual), "byte mismatch len=" + length + " direct=" + direct);
        } finally { expected.release(); actual.release(); }
    }
    public static void main(String[] args) throws Exception {
        NativeWords.load();
        WordWriter.enable();
        ByteBuf small = Unpooled.buffer().writeInt(3);
        try {
            check(!WordWriter.write(small, new long[63]), "small fallback");
            check(small.writerIndex() == 4, "fallback changed writer index");
            ByteBuf little = small.order(ByteOrder.LITTLE_ENDIAN);
            check(!WordWriter.write(little, new long[256]), "little-endian fallback");
            check(small.writerIndex() == 4, "little-endian fallback changed index");
            check(!WordWriter.write(small, new long[128]), "insufficient writable bytes must fallback");
            check(small.writerIndex() == 4, "capacity fallback changed index");
            check(!WordWriter.write(small.asReadOnly(), new long[128]), "read-only must fallback");
        } finally { small.release(); }
        ByteBuffer shared = ByteBuffer.allocateDirect(4096);
        ByteBuffer a = shared.duplicate(); a.limit(2048); a = a.slice();
        ByteBuffer b = shared.duplicate(); b.position(1024); b = b.slice();
        check(NativeWords.swap(a, b, 256) == -5, "overlap must be rejected");
        check(NativeWords.swap(ByteBuffer.allocateDirect(8), ByteBuffer.allocateDirect(8), 2) == -6, "capacity must be checked");
        check(NativeWords.encodeArray(new long[2], ByteBuffer.allocateDirect(8)) == -6, "array output capacity must be checked");
        check(NativeWords.encodeArray(new long[8193], ByteBuffer.allocateDirect(8193 * 8)) == -6, "array bound must be checked");
        check(NativeWords.encodeArray(new long[2], ByteBuffer.allocate(16)) == -5, "heap output must be rejected");
        for (int n : new int[]{64, 127, 128, 256, 512, 1024, 8192}) { test(n, false, n); test(n, true, n + 1); }
        AtomicReference<Throwable> failure = new AtomicReference<>();
        CountDownLatch latch = new CountDownLatch(4);
        for (int t = 0; t < 4; t++) {
            final int seed = t;
            new Thread(() -> {
                try { for (int i = 0; i < 100; i++) test(64 + (i * 59 % 2000), (i & 1) == 0, seed * 100 + i); }
                catch (Throwable error) { failure.compareAndSet(null, error); }
                finally { latch.countDown(); }
            }).start();
        }
        latch.await();
        if (failure.get() != null) throw new AssertionError(failure.get());
        System.out.println("RUSTCHUNK TEST passed: exact Netty bytes, thresholds, endian, overlap, capacity and concurrency; " + WordWriter.stats());
    }
}
