package ro.oxihybrid.core.storage;

import java.util.concurrent.atomic.AtomicLong;
import java.util.zip.Deflater;
import java.util.zip.DataFormatException;
import java.util.zip.Inflater;

/**
 * Masoara cat costa compressia/decompressia de chunk-uri inainte s-o mutam in Rust.
 * <p><b>De ce exista.</b> Problemele raportate public ale hibrizilor 1.16.5 (TPS 5
 * la explorare, chunk load/unload) sant toate pe IO de regiuni. Inainte sa scriu
 * un nucleu pe banda asta am nevoie de numarul same: cate apeluri pe secunda, cati
 * octeti, cati milisecunde. Fara numarul ala, mutarea in Rust ar fi o parere.
 * <p><b>De ce nu schimba nimic.</b> Metoda noastra apeleaza exact ACELASI lucru ca
 * instructiunea inlocuita ({@code self.deflate(buf, off, len)} / {@code self.inflate(buf, off, len)}),
 * intoarce acelasi int si lasa aceeasi exceptiona sa urce. Inlocuirea se face cu un
 * INVOKESTATIC cu acelasi numar de operanzi de pe stiva (acelasi truc ca
 * {@code EncodeGate}), deci frame-ul nu se atinge.
 * <p><b>Costul sondajului.</b> Doua citiri de ceas pe apel. La 100 de jucatori asta
 * e sub un milisecunda pe secunda; daca nu ar fi, nucleul insu ar fi prea lent.
 */
public final class RegionZipProbe {

    public static final AtomicLong DEFLATE_CALLS = new AtomicLong();
    public static final AtomicLong INFLATE_CALLS = new AtomicLong();
    public static final AtomicLong DEFLATE_MS = new AtomicLong();
    public static final AtomicLong INFLATE_MS = new AtomicLong();
    public static final AtomicLong DEFLATE_BYTES_OUT = new AtomicLong();
    public static final AtomicLong INFLATE_BYTES_IN = new AtomicLong();
    public static final AtomicLong THROWN = new AtomicLong();

    /** Report after this many calls. */
    private static final long EVERY = 20000L;

    private RegionZipProbe() {
    }

    /** Inlocuieste {@code deflater.deflate(buf, off, len)}. */
    public static int deflate(Deflater self, byte[] buf, int off, int len) {
        long t0 = System.nanoTime();
        int n = self.deflate(buf, off, len);
        long dt = (System.nanoTime() - t0) / 1000000L;
        if (n < 0) {
            n = 0;
        }
        long calls = DEFLATE_CALLS.incrementAndGet();
        DEFLATE_MS.addAndGet(dt);
        DEFLATE_BYTES_OUT.addAndGet(n);
        if (calls % EVERY == 0L) {
            say("deflate");
        }
        return n;
    }

    /** Inlocuieste {@code inflater.inflate(buf, off, len)}. */
    public static int inflate(Inflater self, byte[] buf, int off, int len)
            throws java.util.zip.DataFormatException {
        // java.util.zip.Inflater#inflate(byte[],int,int) arunca exceaptie VERIFICATA
        // DataFormatException. Metoda originala din bytecode o declara si apelantul o
        // prinde ca sa zica "chunk-ul nu e comprimat"; de aceeasi exceptie trebuie sa
        // treaca sisonda, altfel clientul primeste altceva decat ar fi primit fara ea.
        long t0 = System.nanoTime();
        int n;
        try {
            n = self.inflate(buf, off, len);
        } catch (DataFormatException t) {
            THROWN.incrementAndGet();
            throw t;
        }
        long dt = (System.nanoTime() - t0) / 1000000L;
        if (n < 0) {
            n = 0;
        }
        long calls = INFLATE_CALLS.incrementAndGet();
        INFLATE_MS.addAndGet(dt);
        INFLATE_BYTES_IN.addAndGet(len - n);
        if (calls % EVERY == 0L) {
            say("inflate");
        }
        return n;
    }

    private static void say(String cine) {
        try {
            long dc = DEFLATE_CALLS.get(), ic = INFLATE_CALLS.get();
            long dm = DEFLATE_MS.get(), im = INFLATE_MS.get();
            System.out.println("OxiRegion: " + cine + " apeluri deflate=" + dc + " inflate=" + ic
                    + " | timp deflate=" + dm + "ms inflate=" + im + "ms"
                    + " | octeti iesiti=" + DEFLATE_BYTES_OUT.get()
                    + " intrati=" + INFLATE_BYTES_IN.get()
                    + " | medie deflate=" + (dc == 0 ? 0 : dm / dc) + "ms inflate="
                    + (ic == 0 ? 0 : im / ic) + "ms | aruncate=" + THROWN.get());
        } catch (Throwable t) {
            // un sondaj nu are voie sa strice serverul
        }
    }

    /** Linia pe care o citeste jobul de deploy, ca sa nu fie nevoie de log human. */
    public static String line() {
        return "deflate=" + DEFLATE_CALLS.get() + "/" + DEFLATE_MS.get() + "ms"
                + " inflate=" + INFLATE_CALLS.get() + "/" + INFLATE_MS.get() + "ms";
    }
}
