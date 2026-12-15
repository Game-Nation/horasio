package ro.oxihybrid.bench;

import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.HashSet;
import java.util.Set;
import jdk.internal.org.objectweb.asm.ClassReader;
import jdk.internal.org.objectweb.asm.ClassVisitor;
import jdk.internal.org.objectweb.asm.MethodVisitor;
import jdk.internal.org.objectweb.asm.Opcodes;

/** Inspect a Mixin-exported class without loading or distributing game code. */
public final class TrackerMarker {
    private static final String TARGET = "net/minecraft/world/server/ChunkManager$EntityTracker";
    private static final String SET = "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet";

    static boolean applied(byte[] bytes) {
        ClassReader reader = new ClassReader(bytes);
        if (!TARGET.equals(reader.getClassName())) return false;
        Set<String> calledByConstructor = new HashSet<>();
        Set<String> replacingSet = new HashSet<>();
        reader.accept(new ClassVisitor(Opcodes.ASM6) {
            public MethodVisitor visitMethod(int access, String name, String desc, String signature, String[] exceptions) {
                String id = name + desc;
                return new MethodVisitor(Opcodes.ASM6) {
                    boolean createsSet;
                    boolean writesField;
                    public void visitTypeInsn(int opcode, String type) {
                        if (opcode == Opcodes.NEW && SET.equals(type)) createsSet = true;
                    }
                    public void visitFieldInsn(int opcode, String owner, String field, String fieldDesc) {
                        if (opcode == Opcodes.PUTFIELD && TARGET.equals(owner) && "Ljava/util/Set;".equals(fieldDesc)) writesField = true;
                    }
                    public void visitMethodInsn(int opcode, String owner, String method, String methodDesc, boolean itf) {
                        if ("<init>".equals(name) && TARGET.equals(owner) && method.contains("reinit")) calledByConstructor.add(method + methodDesc);
                    }
                    public void visitEnd() {
                        if (name.contains("reinit") && createsSet && writesField) replacingSet.add(id);
                    }
                };
            }
        }, ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
        calledByConstructor.retainAll(replacingSet);
        return !calledByConstructor.isEmpty();
    }

    public static void main(String[] args) throws Exception {
        if (args.length != 1) throw new IllegalArgumentException("expected one exported class path");
        boolean found = applied(Files.readAllBytes(Paths.get(args[0])));
        System.out.println("TRACKER_MARKER " + (found ? "MATCH" : "ABSENT"));
        if (!found) System.exit(1);
    }
}
