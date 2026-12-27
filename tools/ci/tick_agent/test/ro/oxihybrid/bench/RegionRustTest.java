package ro.oxihybrid.bench;
import java.io.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.zip.InflaterInputStream;
import net.minecraft.world.chunk.storage.RegionFileVersion;
public final class RegionRustTest {
    private static void check(int length, int seed) throws Exception {
        byte[] source = new byte[length];
        new Random(seed).nextBytes(source);
        ByteArrayOutputStream target = new ByteArrayOutputStream();
        OutputStream stream = RegionFileVersion.wrap(target);
        int at = 0;
        while (at < source.length) {
            int size = Math.min(source.length - at, 1379);
            stream.write(source, at, size); at += size;
            if (at < 4000) stream.flush();
        }
        stream.close(); stream.close();
        ByteArrayOutputStream result = new ByteArrayOutputStream();
        try (InputStream in = new InflaterInputStream(new ByteArrayInputStream(target.toByteArray()))) {
            byte[] b = new byte[8192]; int n;
            while ((n = in.read(b)) != -1) result.write(b, 0, n);
        }
        if (!Arrays.equals(source, result.toByteArray())) throw new AssertionError("length " + length);
    }
    public static void main(String[] args) throws Exception {
        ExecutorService pool = Executors.newFixedThreadPool(4);
        List<Future<?>> futures = new ArrayList<>();
        for (int i = 0; i < 20; i++) { final int id = i; futures.add(pool.submit(() -> { try { check(id * 4097, id); } catch (Exception e) { throw new RuntimeException(e); } })); }
        for (Future<?> f : futures) f.get();
        pool.shutdown();
        check(2 * 1024 * 1024 + 1, 31);
        System.out.println("REGION_RUST_TEST concurrent parity and oversized fallback passed");
    }
}
