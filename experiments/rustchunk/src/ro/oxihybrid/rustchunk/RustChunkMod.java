package ro.oxihybrid.rustchunk;
import net.minecraftforge.fml.common.Mod;
@Mod("oxirustchunk")
public final class RustChunkMod {
    public RustChunkMod() {
        try { NativeWords.load(); RuntimeParity.verify(); WordWriter.enable(); System.out.println("RUSTCHUNK runtime parity passed"); }
        catch (Throwable error) { System.err.println("RUSTCHUNK validation failed; vanilla packet encoding: " + error); }
        Runtime.getRuntime().addShutdownHook(new Thread(() -> System.out.println(WordWriter.stats()), "rustchunk-stats"));
    }
}
