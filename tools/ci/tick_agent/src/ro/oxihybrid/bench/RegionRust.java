package ro.oxihybrid.bench;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.util.concurrent.atomic.AtomicLong;
import java.util.zip.DeflaterOutputStream;
import ro.oxihybrid.rustnet.NativeCodec;

/** Experimental, opt-in zlib encoder for Minecraft's region-file version 2.
 * Region header, sectors, NBT serialization and reader stay in Minecraft. */
public final class RegionRust {
    private static final int LIMIT = 2 * 1024 * 1024;
    private static final AtomicLong frames = new AtomicLong();
    private static final AtomicLong fallback = new AtomicLong();
    private RegionRust() {}

    public static void init(String library) throws Exception {
        System.setProperty("rustnet.test.library", library);
        NativeCodec.load();
        Runtime.getRuntime().addShutdownHook(new Thread(() -> System.out.println(
            "REGION_RUST frames=" + frames.get() + " fallback=" + fallback.get())));
    }
    public static OutputStream wrap(OutputStream out) { return new ChunkStream(out); }

    private static final class ChunkStream extends OutputStream {
        private final OutputStream out;
        private ByteArrayOutputStream data = new ByteArrayOutputStream(8192);
        private DeflaterOutputStream java;
        private boolean closed;
        ChunkStream(OutputStream out) { this.out = out; }
        private void ensureOpen() throws IOException { if (closed) throw new IOException("stream closed"); }
        private void useJava() throws IOException {
            if (java != null) return;
            java = new DeflaterOutputStream(out);
            data.writeTo(java);
            data = null;
            fallback.incrementAndGet();
        }
        @Override public void write(int value) throws IOException {
            ensureOpen();
            if (java == null && data.size() == LIMIT) useJava();
            if (java != null) java.write(value); else data.write(value);
        }
        @Override public void write(byte[] bytes, int off, int len) throws IOException {
            ensureOpen();
            if (off < 0 || len < 0 || off > bytes.length - len) throw new IndexOutOfBoundsException();
            if (java == null && len > LIMIT - data.size()) useJava();
            if (java != null) java.write(bytes, off, len); else data.write(bytes, off, len);
        }
        @Override public void flush() throws IOException {
            ensureOpen();
            // DeflaterOutputStream default syncFlush=false. No compressed bytes
            // are promised until finish; a flush must still reach the delegate.
            if (java != null) java.flush(); else out.flush();
        }
        @Override public void close() throws IOException {
            if (closed) return;
            closed = true;
            if (java != null) { java.close(); return; }
            byte[] bytes = data.toByteArray();
            ByteBuffer src = ByteBuffer.allocateDirect(Math.max(1, bytes.length));
            ByteBuffer dst = ByteBuffer.allocateDirect(bytes.length * 2 + 65536);
            src.put(bytes);
            int size;
            try { size = NativeCodec.deflate(src, bytes.length, dst); }
            catch (LinkageError error) { size = -1; }
            if (size < 0 || size > dst.capacity()) {
                // Never write partial native output to the world.
                DeflaterOutputStream fallbackStream = new DeflaterOutputStream(out);
                fallback.incrementAndGet();
                try { fallbackStream.write(bytes); } finally { fallbackStream.close(); }
                return;
            }
            long completed = frames.incrementAndGet();
            if (completed == 1 || completed % 1000 == 0) System.out.println("REGION_RUST completed=" + completed);
            byte[] buffer = new byte[8192];
            dst.position(0); dst.limit(size);
            try {
                while (dst.hasRemaining()) {
                    int count = Math.min(buffer.length, dst.remaining());
                    dst.get(buffer, 0, count);
                    out.write(buffer, 0, count);
                }
            } finally { out.close(); }
        }
    }
}
