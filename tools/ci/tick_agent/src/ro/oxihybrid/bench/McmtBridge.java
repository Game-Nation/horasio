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
    private static final AtomicLong events = new AtomicLong();
    private static final AtomicLong waits = new AtomicLong();
    static {
        Runtime.getRuntime().addShutdownHook(new Thread(() -> System.out.println(
            "MCMT_BRIDGE barriers=" + calls.get() + " events=" + events.get() + " waits=" + waits.get())));
    }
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
    // Preserve Bukkit's synchronous event contract for MCMT workers: execute
    // the original call on Arclight's server thread and propagate errors back.
    // Do not change asynchronous events or calls from any other thread.
    public static boolean dispatchEvent(Object manager, Object event) {
        if (!Thread.currentThread().getName().startsWith("MCMT-Pool-Thread-")) return false;
        try {
            if ((Boolean) event.getClass().getMethod("isAsynchronous").invoke(event)) return false;
            ClassLoader loader = manager.getClass().getClassLoader();
            Class<?> arclight = Class.forName("io.izzel.arclight.common.mod.server.ArclightServer", true, loader);
            Object server = arclight.getMethod("getMinecraftServer").invoke(null);
            Method queue = server.getClass().getMethod("bridge$queuedProcess", Runnable.class);
            Method call = null;
            for (Method m : manager.getClass().getMethods()) {
                if (m.getName().equals("callEvent") && m.getParameterCount() == 1 && m.getParameterTypes()[0].isInstance(event)) {
                    call = m; break;
                }
            }
            if (call == null) throw new NoSuchMethodException("callEvent");
            final Method invoke = call;
            java.util.concurrent.CountDownLatch done = new java.util.concurrent.CountDownLatch(1);
            java.util.concurrent.atomic.AtomicReference<Throwable> failure = new java.util.concurrent.atomic.AtomicReference<>();
            events.incrementAndGet();
            queue.invoke(server, (Runnable) () -> {
                try { invoke.invoke(manager, event); }
                catch (InvocationTargetException e) { failure.set(e.getCause()); }
                catch (Throwable e) { failure.set(e); }
                finally { done.countDown(); }
            });
            // Unlike CompletableFuture.join on a ForkJoinPool, this AQS wait
            // does not request compensating workers, avoiding a thread storm.
            boolean interrupted = false;
            while (true) {
                try { done.await(); break; } catch (InterruptedException e) { interrupted = true; }
            }
            if (interrupted) Thread.currentThread().interrupt();
            Throwable problem = failure.get();
            if (problem instanceof RuntimeException) throw (RuntimeException) problem;
            if (problem instanceof Error) throw (Error) problem;
            if (problem != null) throw new IllegalStateException("MCMT event dispatch failed", problem);
            return true;
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("MCMT event bridge unavailable", e);
        }
    }

    // CompletableFuture.get uses ForkJoinPool.managedBlock and spawns
    // compensating MCMT workers for each blocked async-catcher operation.
    // Await the *same* future with a normal latch, preserving its timeout and
    // exceptions, without multiplying worker threads. Only invoked from the
    // transformed Arclight checkOp method in this isolated experiment.
    public static Object awaitFuture(java.util.concurrent.CompletableFuture<?> future, long timeout,
                                     java.util.concurrent.TimeUnit unit)
        throws java.lang.InterruptedException, java.util.concurrent.ExecutionException, java.util.concurrent.TimeoutException {
        if (!Thread.currentThread().getName().startsWith("MCMT-Pool-Thread-")) return future.get(timeout, unit);
        waits.incrementAndGet();
        java.util.concurrent.CountDownLatch done = new java.util.concurrent.CountDownLatch(1);
        future.whenComplete((value, error) -> done.countDown());
        if (!done.await(timeout, unit)) throw new java.util.concurrent.TimeoutException();
        return future.get();
    }

}
