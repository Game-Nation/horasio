import java.lang.reflect.InvocationTargetException;
import java.nio.file.Paths;

/** Register and post one synthetic event through the separately supplied EventBus. */
public final class EventBusRegisterOracle {
    public static void main(String[] args) throws Exception {
        if (args.length != 2) throw new IllegalArgumentException("fixture dir and mode required");
        ClassLoader loader = new EventBusNameOracle.RestrictingLoader(Paths.get(args[0]));
        Thread.currentThread().setContextClassLoader(loader);
        Class<?> listener = loader.loadClass("fixtures.ClientOuter$Handler");
        Object target = listener.getConstructor().newInstance();
        Class<?> builderClass = Class.forName("net.minecraftforge.eventbus.api.BusBuilder");
        Object builder = builderClass.getMethod("builder").invoke(null);
        Object bus = builderClass.getMethod("build").invoke(builder);
        Class<?> api = Class.forName("net.minecraftforge.eventbus.api.IEventBus");
        Class<?> event = Class.forName("net.minecraftforge.eventbus.api.Event");
        try {
            api.getMethod("register", Object.class).invoke(bus, target);
            if (!args[1].equals("pass")) throw new AssertionError("expected registration failure");
            Object second = listener.getConstructor().newInstance();
            api.getMethod("register", Object.class).invoke(bus, second);
            api.getMethod("post", event).invoke(bus, event.getConstructor().newInstance());
            if (listener.getField("count").getInt(target) != 1 || listener.getField("count").getInt(second) != 1)
                throw new AssertionError("both listeners must be dispatched once");
            api.getMethod("unregister", Object.class).invoke(bus, target);
            api.getMethod("post", event).invoke(bus, event.getConstructor().newInstance());
            if (listener.getField("count").getInt(target) != 1 || listener.getField("count").getInt(second) != 2)
                throw new AssertionError("unregister or repeat dispatch failed");
            System.out.println("SYNTHETIC_REGISTER_POST_UNREGISTER_OK");
        } catch (InvocationTargetException error) {
            if (!args[1].equals("blocked") || !(error.getCause() instanceof NoClassDefFoundError)) throw error;
            System.out.println("SYNTHETIC_EVENT_BUS_BLOCKED_AS_EXPECTED");
        }
    }
}
