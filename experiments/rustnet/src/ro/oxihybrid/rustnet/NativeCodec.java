package ro.oxihybrid.rustnet;

import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

/** Isolated experiment; JNI uses the packet_zlib Rust crate. */
public final class NativeCodec {
    private static volatile boolean ready;
    private NativeCodec() {}
    public static synchronized void load() throws Exception {
        if (ready) return;
        String testPath = System.getProperty("rustnet.test.library");
        if (testPath != null) {
            System.load(testPath);
        } else {
            Path lib = Files.createTempFile("oxihybrid-rustnet-", ".so");
            lib.toFile().deleteOnExit();
            try (InputStream in = NativeCodec.class.getResourceAsStream("/natives/liboxihybrid_packet_zlib.so")) {
                if (in == null) throw new IllegalStateException("native library missing from mod");
                Files.copy(in, lib, StandardCopyOption.REPLACE_EXISTING);
            }
            System.load(lib.toAbsolutePath().toString());
        }
        ready = true;
        System.out.println("RUSTNET native library loaded");
    }
    public static boolean ready() { return ready; }
    public static native int deflate(ByteBuffer input, int length, ByteBuffer output);
}
