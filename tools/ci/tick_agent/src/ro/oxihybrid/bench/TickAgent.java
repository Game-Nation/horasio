package ro.oxihybrid.bench;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;
import jdk.internal.org.objectweb.asm.ClassReader;
import jdk.internal.org.objectweb.asm.ClassVisitor;
import jdk.internal.org.objectweb.asm.ClassWriter;
import jdk.internal.org.objectweb.asm.MethodVisitor;
import jdk.internal.org.objectweb.asm.Opcodes;

/** Diagnostic-only JDK 11 agent, not a production mod or performance patch. */
public final class TickAgent {
    public static void premain(String args, Instrumentation instrumentation) {
        if (args == null || args.isEmpty()) throw new IllegalArgumentException("tick output path required");
        TickRecorder.init(args);
        instrumentation.addTransformer(new ClassFileTransformer() {
            public byte[] transform(ClassLoader loader, String name, Class<?> redef,
                                    ProtectionDomain domain, byte[] bytes) {
                if ("net/minecraft/network/NettyCompressionEncoder".equals(name)) return transformEncoder(bytes);
                if (!"net/minecraft/server/MinecraftServer".equals(name)) return null;
                try {
                    ClassReader reader = new ClassReader(bytes);
                    ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
                    final int[] hits = {0};
                    reader.accept(new ClassVisitor(Opcodes.ASM6, writer) {
                        public MethodVisitor visitMethod(int access, String method, String descriptor,
                                                         String signature, String[] exceptions) {
                            MethodVisitor next = super.visitMethod(access, method, descriptor, signature, exceptions);
                            if (!"func_71217_p".equals(method) ||
                                !"(Ljava/util/function/BooleanSupplier;)V".equals(descriptor)) return next;
                            hits[0]++;
                            return new MethodVisitor(Opcodes.ASM6, next) {
                                public void visitCode() {
                                    super.visitCode();
                                    super.visitMethodInsn(Opcodes.INVOKESTATIC, "ro/oxihybrid/bench/TickRecorder", "start", "()V", false);
                                }
                                public void visitInsn(int opcode) {
                                    if (opcode == Opcodes.RETURN)
                                        super.visitMethodInsn(Opcodes.INVOKESTATIC, "ro/oxihybrid/bench/TickRecorder", "end", "()V", false);
                                    super.visitInsn(opcode);
                                }
                            };
                        }
                    }, 0);
                    System.out.println("TICK_AGENT matched=" + hits[0] + " method=func_71217_p(BooleanSupplier)");
                    return hits[0] == 1 ? writer.toByteArray() : null;
                } catch (Throwable failure) {
                    System.err.println("TICK_AGENT transform failed: " + failure);
                    return null;
                }
            }
        });
    }
    private static byte[] transformEncoder(byte[] bytes) {
        try {
            ClassReader reader = new ClassReader(bytes);
            ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
            final int[] hits = {0};
            reader.accept(new ClassVisitor(Opcodes.ASM6, writer) {
                public MethodVisitor visitMethod(int access, String name, String desc, String signature, String[] exceptions) {
                    MethodVisitor next = super.visitMethod(access, name, desc, signature, exceptions);
                    if (!"encode".equals(name) || !"(Lio/netty/channel/ChannelHandlerContext;Lio/netty/buffer/ByteBuf;Lio/netty/buffer/ByteBuf;)V".equals(desc)) return next;
                    hits[0]++;
                    return new MethodVisitor(Opcodes.ASM6, next) {
                        public void visitCode() {
                            super.visitCode();
                            super.visitMethodInsn(Opcodes.INVOKESTATIC, "ro/oxihybrid/bench/NetworkRecorder", "start", "()V", false);
                        }
                        public void visitInsn(int opcode) {
                            if (opcode == Opcodes.RETURN)
                                super.visitMethodInsn(Opcodes.INVOKESTATIC, "ro/oxihybrid/bench/NetworkRecorder", "end", "()V", false);
                            super.visitInsn(opcode);
                        }
                    };
                }
            }, 0);
            System.out.println("NET_AGENT matched=" + hits[0]);
            return hits[0] == 1 ? writer.toByteArray() : null;
        } catch (Throwable failure) {
            System.err.println("NET_AGENT transform failed: " + failure);
            return null;
        }
    }

}
