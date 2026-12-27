package ro.oxihybrid.rustnet;

import net.minecraftforge.fml.common.Mod;

@Mod("oxirustnet")
public final class RustNetMod {
    public RustNetMod() {
        try { NativeCodec.load(); }
        catch (Throwable error) { System.err.println("RUSTNET native unavailable; vanilla compression: " + error); }
        Runtime.getRuntime().addShutdownHook(new Thread(() -> System.out.println(FrameEncoder.stats()), "rustnet-stats"));
    }
}
