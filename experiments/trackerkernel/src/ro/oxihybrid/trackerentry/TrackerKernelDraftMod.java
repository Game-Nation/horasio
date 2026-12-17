package ro.oxihybrid.trackerentry;

import java.lang.reflect.Method;

/**
 * DRAFT bench-only Forge entry point. Does nothing to the server except print whether the
 * draft mixin's injected methods are present on the transformed EntityTracker class.
 */
@net.minecraftforge.fml.common.Mod("trackerkerneldraft")
public final class TrackerKernelDraftMod {
    public TrackerKernelDraftMod() {
        try {
            org.spongepowered.asm.mixin.Mixins.addConfiguration("trackerkernel.mixins.json");
            System.out.println("TRACKERKERNEL-DRAFT addConfiguration ok");
        } catch (Throwable t) {
            System.out.println("TRACKERKERNEL-DRAFT addConfiguration failed " + t);
        }
        try {
            Class<?> c = Class.forName("net.minecraft.world.server.ChunkManager$EntityTracker");
            int injected = 0;
            for (Method m : c.getDeclaredMethods()) {
                if (m.getName().contains("afterPair") || m.getName().contains("afterUntrack")) {
                    injected++;
                }
            }
            System.out.println("TRACKERKERNEL-DRAFT mixin injected_methods=" + injected);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> System.out.println("TRACKERKERNEL-PARITY final pairs=" + ro.oxihybrid.trackerkernel.TrackerKernelState.pairs + " agree=" + ro.oxihybrid.trackerkernel.TrackerKernelState.agree + " mismatch=" + ro.oxihybrid.trackerkernel.TrackerKernelState.mismatch + " self=" + ro.oxihybrid.trackerkernel.TrackerKernelState.selfSkips + " probe_err=" + ro.oxihybrid.trackerkernel.TrackerKernelState.probeErr)));
        } catch (Throwable t) {
            System.out.println("TRACKERKERNEL-DRAFT check failed " + t);
        }
    }
}
