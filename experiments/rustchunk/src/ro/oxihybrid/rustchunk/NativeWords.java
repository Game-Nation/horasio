package ro.oxihybrid.rustchunk;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
public final class NativeWords {
    private static volatile boolean ready;
    private NativeWords() {}
    public static synchronized void load() throws Exception {
        if (ready) return;
        String path = System.getProperty("rustchunk.test.library");
        if (path == null) {
            Path lib = Files.createTempFile("oxirustchunk-", ".so");
            lib.toFile().deleteOnExit();
            try (InputStream in = NativeWords.class.getResourceAsStream("/natives/liboxihybrid_packet_zlib.so")) {
                if (in == null) throw new IllegalStateException("native library absent");
                Files.copy(in, lib, StandardCopyOption.REPLACE_EXISTING);
            }
            path = lib.toAbsolutePath().toString();
        }
        System.load(path);
        ready = true;
        System.out.println("RUSTCHUNK native library loaded");
    }
    static boolean ready() { return ready; }
    public static native int swap(ByteBuffer source, ByteBuffer dest, int count);
    public static native int encodeArray(long[] source, ByteBuffer dest);
}
