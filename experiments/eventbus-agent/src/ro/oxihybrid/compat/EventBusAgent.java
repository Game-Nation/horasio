package ro.oxihybrid.compat;

import java.io.File;
import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.lang.instrument.IllegalClassFormatException;
import java.security.MessageDigest;
import java.security.ProtectionDomain;
import java.util.jar.JarFile;
import jdk.internal.org.objectweb.asm.ClassReader;
import jdk.internal.org.objectweb.asm.ClassVisitor;
import jdk.internal.org.objectweb.asm.ClassWriter;
import jdk.internal.org.objectweb.asm.MethodVisitor;
import jdk.internal.org.objectweb.asm.Opcodes;

/** Experimental and opt-in; no game/Forge code is bundled. */
public final class EventBusAgent {
    private static final String TARGET = "net/minecraftforge/eventbus/ASMEventHandler";
    private static final String HELPER = "ro/oxihybrid/compat/SafeName";
    // Kept open because the JVM may load the helper long after premain returns.
    private static JarFile bootstrapJar;
    private EventBusAgent() {}

    public static void premain(String arguments, Instrumentation instrumentation) throws Exception {
        if (!Boolean.getBoolean("oxi.eventbus.fix")) {
            System.err.println("OXI_EVENTBUS: disabled");
            return;
        }
        String expected = System.getProperty("oxi.eventbus.classSha256", "");
        if (!expected.matches("[0-9a-f]{64}"))
            throw new IllegalArgumentException("Explicit lowercase SHA-256 of target class required");
        for (Class<?> loaded : instrumentation.getAllLoadedClasses())
            if (loaded.getName().equals(TARGET.replace('/', '.')))
                throw new IllegalStateException("EventBus target already loaded");
        File jar = new File(EventBusAgent.class.getProtectionDomain().getCodeSource().getLocation().toURI());
        if (!jar.isFile()) throw new IllegalStateException("Agent must run from a JAR");
        // Only the naming helper goes on the bootstrap path. Putting this
        // agent's own nested transformer classes there would split one
        // package across classloaders and abort the JVM during premain.
        File helper = new File(jar.getPath() + ".bootstrap.jar");
        if (!helper.isFile() || java.nio.file.Files.isSymbolicLink(helper.toPath()))
            throw new IllegalStateException("Missing regular bootstrap helper JAR");
        bootstrapJar = new JarFile(helper);
        instrumentation.appendToBootstrapClassLoaderSearch(bootstrapJar);
        instrumentation.addTransformer(new Transformer(expected));
        System.err.println("OXI_EVENTBUS: armed, awaiting matching class");
    }

    static final class Transformer implements ClassFileTransformer {
        private final String expected;
        Transformer(String expected) { this.expected = expected; }
        @Override
        public byte[] transform(ClassLoader loader, String className, Class<?> redefining,
                ProtectionDomain domain, byte[] bytes) throws IllegalClassFormatException {
            if (!TARGET.equals(className) || redefining != null) return null;
            try {
                if (!hex(MessageDigest.getInstance("SHA-256").digest(bytes)).equals(expected)) {
                    System.err.println("OXI_EVENTBUS: NOT APPLIED target SHA-256 differs");
                    return null;
                }
                ClassReader reader = new ClassReader(bytes);
                ClassWriter writer = new ClassWriter(reader, 0);
                int[] count = {0};
                reader.accept(new ClassVisitor(Opcodes.ASM6, writer) {
                    @Override public MethodVisitor visitMethod(int access, String name, String desc, String signature, String[] exceptions) {
                        MethodVisitor mv = super.visitMethod(access, name, desc, signature, exceptions);
                        if (!name.equals("getUniqueName") || !desc.equals("(Ljava/lang/reflect/Method;)Ljava/lang/String;")) return mv;
                        return new MethodVisitor(Opcodes.ASM6, mv) {
                            @Override public void visitMethodInsn(int opcode, String owner, String name, String desc, boolean itf) {
                                if (opcode == Opcodes.INVOKEVIRTUAL && owner.equals("java/lang/Class") && name.equals("getSimpleName") && desc.equals("()Ljava/lang/String;") && !itf) {
                                    count[0]++;
                                    super.visitMethodInsn(Opcodes.INVOKESTATIC, HELPER, "fragment", "(Ljava/lang/Class;)Ljava/lang/String;", false);
                                } else super.visitMethodInsn(opcode, owner, name, desc, itf);
                            }
                        };
                    }
                }, 0);
                if (count[0] != 2) {
                    System.err.println("OXI_EVENTBUS: NOT APPLIED unexpected callsite count=" + count[0]);
                    return null;
                }
                byte[] result = writer.toByteArray();
                System.err.println("OXI_EVENTBUS: applied to matching target; naming-only experiment");
                return result;
            } catch (Exception error) {
                System.err.println("OXI_EVENTBUS: NOT APPLIED " + error.getClass().getSimpleName());
                return null; // Instrumentation does not guarantee an exception prevents class loading.
            }
        }
    }
    private static String hex(byte[] data) {
        char[] alphabet = "0123456789abcdef".toCharArray(), result = new char[data.length * 2];
        for (int i = 0; i < data.length; i++) {
            result[i * 2] = alphabet[(data[i] & 255) >>> 4]; result[i * 2 + 1] = alphabet[data[i] & 15];
        }
        return new String(result);
    }
}
