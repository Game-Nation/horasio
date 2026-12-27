import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Paths;

/** Construct and invoke Forge's actual ASM wrapper around a synthetic listener. */
public final class EventBusDispatchOracle {
    public static void main(String[] args) throws Exception {
        if (args.length != 2) throw new IllegalArgumentException("fixture dir and mode required");
        ClassLoader loader = new EventBusNameOracle.RestrictingLoader(Paths.get(args[0]));
        Thread.currentThread().setContextClassLoader(loader);
        Class<?> listener = loader.loadClass("fixtures.ClientOuter$Handler");
        Object target = listener.getConstructor().newInstance();
        Class<?> eventType = Class.forName("net.minecraftforge.eventbus.api.Event");
        Method eventMethod = listener.getDeclaredMethod("onEvent", eventType);
        Class<?> wrapper = Class.forName("net.minecraftforge.eventbus.ASMEventHandler");
        try {
            Object handler = wrapper.getConstructor(Object.class, Method.class, boolean.class).newInstance(target, eventMethod, false);
            if (!args[1].equals("pass")) throw new AssertionError("expected constructor to fail");
            wrapper.getMethod("invoke", eventType).invoke(handler, eventType.getConstructor().newInstance());
            if (listener.getField("count").getInt(target) != 1) throw new AssertionError("listener was not invoked");
            System.out.println("SYNTHETIC_EVENT_WRAPPER_INVOKED_ONCE");
        } catch (InvocationTargetException error) {
            if (!args[1].equals("blocked") || !(error.getCause() instanceof NoClassDefFoundError)) throw error;
            System.out.println("SYNTHETIC_EVENT_WRAPPER_BLOCKED_AS_EXPECTED");
        }
    }
}
