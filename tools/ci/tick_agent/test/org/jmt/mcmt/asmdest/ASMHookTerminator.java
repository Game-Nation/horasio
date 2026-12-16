package org.jmt.mcmt.asmdest;
import java.util.concurrent.Phaser;
import net.minecraft.server.MinecraftServer;
public final class ASMHookTerminator {
    public static Phaser p;
    public static void postTick(MinecraftServer server) { p.arriveAndAwaitAdvance(); }
}
