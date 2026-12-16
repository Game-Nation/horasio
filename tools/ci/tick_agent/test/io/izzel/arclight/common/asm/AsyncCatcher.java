package io.izzel.arclight.common.asm;
import java.util.concurrent.*;
public class AsyncCatcher {
    public static Object checkOp(CompletableFuture<?> future, long millis) throws Exception {
        return future.get(millis, TimeUnit.MILLISECONDS);
    }
}
