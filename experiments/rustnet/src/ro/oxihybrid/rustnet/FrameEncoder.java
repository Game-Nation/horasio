package ro.oxihybrid.rustnet;

import io.netty.buffer.ByteBuf;
import java.nio.ByteBuffer;
import java.util.concurrent.atomic.LongAdder;

/** Entire Minecraft compression-frame body, or an untouched vanilla fallback. */
public final class FrameEncoder {
    private static final int MAX_INPUT = 2 * 1024 * 1024;
    private static final int MIN_INPUT = 256;
    private static final LongAdder FRAMES = new LongAdder(), INPUT = new LongAdder(), OUTPUT = new LongAdder();
    private static final ThreadLocal<Scratch> SCRATCH = ThreadLocal.withInitial(Scratch::new);
    private static volatile boolean disabled;
    private FrameEncoder() {}

    private static final class Scratch {
        ByteBuffer input, output;
        ByteBuffer input(int size) {
            if (input == null || input.capacity() < size) input = ByteBuffer.allocateDirect(size);
            input.clear(); input.limit(size); return input;
        }
        ByteBuffer output(int size) {
            if (output == null || output.capacity() < size) output = ByteBuffer.allocateDirect(size);
            output.clear(); return output;
        }
    }

    /** Returns true only after writing a complete frame; never mutates buffers on fallback. */
    public static boolean tryEncode(ByteBuf source, ByteBuf target, int threshold) {
        int n = source.readableBytes();
        if (!NativeCodec.ready() || disabled || n < threshold || n < MIN_INPUT || n > MAX_INPUT) return false;
        ByteBuffer compressed;
        int written;
        try {
            Scratch scratch = SCRATCH.get();
            ByteBuffer raw = null;
            if (source.nioBufferCount() == 1) {
                ByteBuffer view = source.nioBuffer(source.readerIndex(), n);
                if (view.isDirect()) raw = view.slice();
            }
            if (raw == null) {
                raw = scratch.input(n);
                source.getBytes(source.readerIndex(), raw);
                raw.flip();
            }
            // Conservative space; native refuses if zlib-rs cannot complete.
            int capacity = n + (n >>> 12) + (n >>> 14) + (n >>> 25) + 128;
            compressed = scratch.output(capacity);
            written = NativeCodec.deflate(raw, n, compressed);
            if (written <= 0 || written > compressed.capacity()) {
                System.err.println("RUSTNET native declined code=" + written + " input=" + n + " output_capacity=" + compressed.capacity());
                return false;
            }
        } catch (Throwable failure) {
            disabled = true;
            System.err.println("RUSTNET disabled, vanilla fallback: " + failure);
            return false;
        }
        // No fallback after output changes: an exception must propagate rather
        // than append vanilla data to a partially written frame.
        target.ensureWritable(written + 5);
        int value = n;
        while ((value & ~0x7f) != 0) { target.writeByte((value & 0x7f) | 0x80); value >>>= 7; }
        target.writeByte(value);
        compressed.position(0); compressed.limit(written);
        target.writeBytes(compressed);
        source.skipBytes(n);
        FRAMES.increment(); INPUT.add(n); OUTPUT.add(written);
        return true;
    }
    public static String stats() {
        return "RUSTNET frames=" + FRAMES.sum() + " input_bytes=" + INPUT.sum() + " output_bytes=" + OUTPUT.sum() + " disabled=" + disabled;
    }
}
