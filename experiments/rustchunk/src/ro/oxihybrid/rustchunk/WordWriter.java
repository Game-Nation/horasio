package ro.oxihybrid.rustchunk;

import io.netty.buffer.ByteBuf;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.concurrent.atomic.LongAdder;

/** Opt-in whole-long-array packet encoding, not a world or mod replacement. */
public final class WordWriter {
    private static final int MIN = 64, MAX = 8192;
    private static volatile boolean enabled;
    private static final ThreadLocal<Boolean> VALIDATING = ThreadLocal.withInitial(() -> false);
    private static final LongAdder calls = new LongAdder(), words = new LongAdder(), declined = new LongAdder();
    private static final ThreadLocal<Scratch> SCRATCH = ThreadLocal.withInitial(Scratch::new);
    private static final class Scratch {
        final ByteBuffer src = ByteBuffer.allocateDirect(MAX * 8).order(ByteOrder.nativeOrder());
        final ByteBuffer dst = ByteBuffer.allocateDirect(MAX * 8);
    }
    private WordWriter() {}

    /** False means the original method must run; true means it was completed. */
    public static boolean write(ByteBuf buf, long[] data) {
        if ((!enabled && !VALIDATING.get()) || data == null || !NativeWords.ready() || data.length < MIN || data.length > MAX ||
                buf.order() != ByteOrder.BIG_ENDIAN || buf.isReadOnly()) return false;
        final Scratch s;
        try {
            s = SCRATCH.get();
            s.src.clear();
            s.src.asLongBuffer().put(data);
            s.dst.clear();
            int len = NativeWords.swap(s.src, s.dst, data.length);
            if (len != data.length * 8) { declined.increment(); return false; }
            s.dst.position(0); s.dst.limit(len);
        } catch (LinkageError | RuntimeException error) {
            declined.increment();
            return false; // no packet byte written yet
        }
        // Do not pre-expand: if the original writer would encounter a capacity
        // limit halfway through, it must retain its original partial-write and
        // exception behaviour. Decline without modifying the packet instead.
        int len = data.length;
        int varintSize = 1;
        for (int x = len; (x & ~127) != 0; x >>>= 7) varintSize++;
        if (buf.writableBytes() < varintSize + len * 8) { declined.increment(); return false; }
        // From here errors propagate; never retry after modifying the packet.
        int x = len;
        while ((x & ~127) != 0) { buf.writeByte((x & 127) | 128); x >>>= 7; }
        buf.writeByte(x);
        buf.writeBytes(s.dst);
        calls.increment(); words.add(len);
        return true;
    }
    static void validating(boolean value) { VALIDATING.set(value); }
    static long callCount() { return calls.sum(); }
    static void enable() { calls.reset(); words.reset(); declined.reset(); enabled = true; }
    public static String stats() {
        return "RUSTCHUNK arrays=" + calls.sum() + " words=" + words.sum() + " declined=" + declined.sum();
    }
}
