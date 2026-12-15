package ro.oxihybrid.bench;
import java.util.concurrent.*;
import net.minecraft.server.MinecraftServer;
import org.jmt.mcmt.asmdest.ASMHookTerminator;
public final class McmtBridgeTest {
    public static void main(String[] args) throws Exception {
        MinecraftServer server = new MinecraftServer();
        java.util.concurrent.atomic.AtomicReference<Throwable> failure = new java.util.concurrent.atomic.AtomicReference<>();
        io.izzel.arclight.common.mod.server.ArclightServer.server = server;
        org.bukkit.plugin.SimplePluginManager pluginManager = new org.bukkit.plugin.SimplePluginManager();
        Thread test = new Thread(() -> {
            try {
            for (int i = 0; i < 100; i++) {
                Phaser phaser = new Phaser(2);
                ASMHookTerminator.p = phaser;
                CompletableFuture<Integer> result = new CompletableFuture<>();
                Thread worker = new Thread(() -> {
                    pluginManager.callEvent(new org.bukkit.event.Event(false));
                    if (pluginManager.dispatchedOn == Thread.currentThread()) throw new AssertionError("sync event on worker");
                    server.queue.add(() -> result.complete(42));
                    try {
                        Object value = io.izzel.arclight.common.asm.AsyncCatcher.checkOp(result, 2000);
                        if (!Integer.valueOf(42).equals(value)) throw new AssertionError("wrong future value");
                    } catch (Exception e) { throw new AssertionError(e); }
                    phaser.arriveAndDeregister();
                });
                worker.setName("MCMT-Pool-Thread-test");
                worker.start();
                ASMHookTerminator.postTick(server);
                try { worker.join(); } catch (InterruptedException e) { throw new AssertionError(e); }
                if (!result.isDone() || pluginManager.dispatchedOn != Thread.currentThread()) throw new AssertionError("event not on server thread");
            }
            } catch (Throwable e) { failure.set(e); }
        });
        test.setDaemon(true); test.start(); test.join(10000);
        if (test.isAlive()) throw new AssertionError("barrier deadlock");
        if (failure.get() != null) throw new AssertionError(failure.get());
        System.out.println("MCMT_PUMP_TEST 100 worker events and async waits dispatched on server thread");
    }
}
