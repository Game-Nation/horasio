package ro.oxihybrid.bench;

import jdk.internal.org.objectweb.asm.ClassWriter;
import jdk.internal.org.objectweb.asm.MethodVisitor;
import jdk.internal.org.objectweb.asm.Opcodes;

/** Independent synthetic bytecode fixtures; no game or Lithium classes needed. */
public final class TrackerMarkerTest implements Opcodes {
    private static byte[] fixture(boolean call, boolean allocation, boolean field, boolean target) {
        String owner = target ? "net/minecraft/world/server/ChunkManager$EntityTracker" : "example/WrongClass";
        ClassWriter out = new ClassWriter(0);
        out.visit(V1_8, ACC_PUBLIC, owner, null, "java/lang/Object", null);
        MethodVisitor constructor = out.visitMethod(ACC_PUBLIC, "<init>", "()V", null, null);
        constructor.visitCode();
        if (call) constructor.visitMethodInsn(INVOKESPECIAL, owner, "handler$test$reinit", "()V", false);
        constructor.visitInsn(RETURN);
        constructor.visitMaxs(1, 1);
        constructor.visitEnd();
        MethodVisitor method = out.visitMethod(ACC_PRIVATE, "handler$test$reinit", "()V", null, null);
        method.visitCode();
        if (allocation) method.visitTypeInsn(NEW, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet");
        if (field) method.visitFieldInsn(PUTFIELD, owner, "players", "Ljava/util/Set;");
        method.visitInsn(RETURN);
        method.visitMaxs(2, 1);
        method.visitEnd();
        out.visitEnd();
        return out.toByteArray();
    }
    public static void main(String[] args) {
        if (!TrackerMarker.applied(fixture(true, true, true, true))) throw new AssertionError("expected match");
        if (TrackerMarker.applied(fixture(false, true, true, true))) throw new AssertionError("uncalled handler");
        if (TrackerMarker.applied(fixture(true, false, true, true))) throw new AssertionError("missing allocation");
        if (TrackerMarker.applied(fixture(true, true, false, true))) throw new AssertionError("missing field store");
        if (TrackerMarker.applied(fixture(true, true, true, false))) throw new AssertionError("wrong class");
        System.out.println("TRACKER_MARKER_TEST passed (one positive, four negative cases)");
    }
}
