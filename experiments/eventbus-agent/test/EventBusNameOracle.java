import java.lang.reflect.Field;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;

/** Synthetic blocked enclosing class, actual separately supplied EventBus method. */
public final class EventBusNameOracle {
    public static class PlainHandler { public void onEvent(String event) {} }
    static final class RestrictingLoader extends ClassLoader {
        private final Path root;
        RestrictingLoader(Path root) { super(EventBusNameOracle.class.getClassLoader()); this.root = root; }
        @Override protected synchronized Class<?> loadClass(String name, boolean resolve) throws ClassNotFoundException {
            if (name.equals("fixtures.ClientOuter")) throw new ClassNotFoundException("synthetic client-only outer blocked");
            if (name.equals("fixtures.ClientOuter$Handler")) {
                Class<?> result = findLoadedClass(name);
                if (result == null) {
                    try {
                        byte[] bytes = Files.readAllBytes(root.resolve("fixtures/ClientOuter$Handler.class"));
                        result = defineClass(name, bytes, 0, bytes.length);
                    } catch (java.io.IOException error) { throw new ClassNotFoundException(name, error); }
                }
                if (resolve) resolveClass(result);
                return result;
            }
            return super.loadClass(name, resolve);
        }
    }
    public static void main(String[] args) throws Exception {
        if (args.length != 2) throw new IllegalArgumentException("fixture dir and expected mode required");
        Class<?> handlerClass = Class.forName("net.minecraftforge.eventbus.ASMEventHandler");
        Class<?> unsafeClass = Class.forName("sun.misc.Unsafe");
        Field field = unsafeClass.getDeclaredField("theUnsafe"); field.setAccessible(true);
        Object receiver = unsafeClass.getMethod("allocateInstance", Class.class).invoke(field.get(null), handlerClass);
        Method unique = handlerClass.getDeclaredMethod("getUniqueName", Method.class); unique.setAccessible(true);
        if (args[1].equals("plain")) {
            Method event = PlainHandler.class.getDeclaredMethod("onEvent", String.class);
            String result = (String)unique.invoke(receiver, event);
            if (!result.contains("_PlainHandler_onEvent_String")) throw new AssertionError("unexpected ordinary name");
            System.out.println("ORDINARY:" + result);
            return;
        }
        Class<?> synthetic = new RestrictingLoader(Paths.get(args[0])).loadClass("fixtures.ClientOuter$Handler");
        Method event = synthetic.getDeclaredMethod("onEvent", Class.forName("net.minecraftforge.eventbus.api.Event"));
        try {
            String result = (String)unique.invoke(receiver, event);
            if (!args[1].equals("pass")) throw new AssertionError("expected baseline failure");
            if (!result.contains("_Handler_onEvent_Event")) throw new AssertionError("unexpected generated name: " + result);
            System.out.println("SYNTHETIC_NESTED_NAME_OK");
        } catch (InvocationTargetException error) {
            if (!args[1].equals("blocked") || !(error.getCause() instanceof NoClassDefFoundError)) throw error;
            System.out.println("SYNTHETIC_OUTER_BLOCKED_AS_EXPECTED");
        }
    }
}
