package net.minecraft.server;
import java.util.function.BooleanSupplier;
public final class MinecraftServer {
    public final java.util.Queue<Runnable> queue = new java.util.concurrent.ConcurrentLinkedQueue<>();
    public void bridge$queuedProcess(Runnable r) { queue.add(r); }
    public void bridge$drainQueuedTasks() { Runnable r; while ((r = queue.poll()) != null) r.run(); }
    public void func_71217_p(BooleanSupplier b) {
        long until = System.nanoTime() + 2_000_000L;
        while (b.getAsBoolean() && System.nanoTime() < until) Thread.yield();
    }
    public static void main(String[] args) {
        MinecraftServer s = new MinecraftServer();
        for (int i = 0; i < 12; i++) s.func_71217_p(() -> true);
        net.minecraft.network.NettyCompressionEncoder encoder = new net.minecraft.network.NettyCompressionEncoder();
        for (int i = 0; i < 128; i++) encoder.encode(null, null, null);
    }
}
