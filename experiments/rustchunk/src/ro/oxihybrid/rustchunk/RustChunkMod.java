package ro.oxihybrid.rustchunk;
import net.minecraftforge.fml.common.Mod;
@Mod("oxirustchunk")
public final class RustChunkMod {
    public RustChunkMod() {
        try { NativeWords.load(); }
        catch (Throwable error) { System.err.println("RUSTCHUNK native unavailable; vanilla packet encoding: " + error); }
        Runtime.getRuntime().addShutdownHook(new Thread(() -> System.out.println(WordWriter.stats()), "rustchunk-stats"));
    }
}
