package ro.oxihybrid.bench;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.util.concurrent.Phaser;
import java.util.concurrent.atomic.AtomicLong;
import java.util.concurrent.locks.LockSupport;

/** Experimental compatibility bridge. Not safe for production worlds. */
public final class McmtBridge {
    private static volatile Method drainMethod;
    private static final AtomicLong calls = new AtomicLong();
    private McmtBridge() {}

    // Must run only on the server thread, replacing MCMT's blocking barrier.
    public static int arriveAndPump(Phaser phaser, Object server) {
        Method drain = drainMethod;
        if (drain == null) {
            try { drain = server.getClass().getMethod("bridge$drainQueuedTasks"); }
            catch (ReflectiveOperationException e) { throw new IllegalStateException("MCMT_PUMP missing Arclight queue bridge", e); }
            drainMethod = drain;
        }
        int phase = phaser.arrive();
        if (calls.incrementAndGet() == 1) System.out.println("MCMT_PUMP first barrier");
        while (phaser.getPhase() == phase && !phaser.isTerminated()) {
            try { drain.invoke(server); }
            catch (IllegalAccessException | InvocationTargetException e) { throw new IllegalStateException("MCMT_PUMP queue failed", e); }
            if (phaser.getPhase() == phase) LockSupport.parkNanos(100_000L);
        }
        return phaser.getPhase();
    }
}
