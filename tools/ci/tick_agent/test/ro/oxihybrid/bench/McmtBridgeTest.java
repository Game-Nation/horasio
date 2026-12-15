package ro.oxihybrid.bench;
import java.util.concurrent.*;
import net.minecraft.server.MinecraftServer;
import org.jmt.mcmt.asmdest.ASMHookTerminator;
public final class McmtBridgeTest {
    public static void main(String[] args) throws Exception {
        MinecraftServer server = new MinecraftServer();
        java.util.concurrent.atomic.AtomicReference<Throwable> failure = new java.util.concurrent.atomic.AtomicReference<>();
        Thread test = new Thread(() -> {
            try {
            for (int i = 0; i < 100; i++) {
                Phaser phaser = new Phaser(2);
                ASMHookTerminator.p = phaser;
                CompletableFuture<Integer> result = new CompletableFuture<>();
                Thread worker = new Thread(() -> {
                    server.queue.add(() -> result.complete(42));
                    if (result.join() != 42) throw new AssertionError();
                    phaser.arriveAndDeregister();
                });
                worker.start();
                ASMHookTerminator.postTick(server);
                try { worker.join(); } catch (InterruptedException e) { throw new AssertionError(e); }
            }
            } catch (Throwable e) { failure.set(e); }
        });
        test.setDaemon(true); test.start(); test.join(10000);
        if (test.isAlive()) throw new AssertionError("barrier deadlock");
        if (failure.get() != null) throw new AssertionError(failure.get());
        System.out.println("MCMT_PUMP_TEST 100 queued worker callbacks passed");
    }
}
