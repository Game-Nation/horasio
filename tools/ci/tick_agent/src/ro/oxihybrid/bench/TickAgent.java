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
                if ("net/minecraft/world/chunk/storage/RegionFileVersion".equals(name)) {
                    if (Boolean.getBoolean("oxibench.scanRegion")) scanRegion(bytes);
                    return null;
                }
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

    // One-time diagnostic of the actual transformed 1.16.5 class: do not guess
    // which wrapper corresponds to zlib. Does not modify any game code.
    private static void scanRegion(byte[] bytes) {
        try {
            System.out.println("REGION_SCAN class encountered");
            new ClassReader(bytes).accept(new ClassVisitor(Opcodes.ASM6) {
                public MethodVisitor visitMethod(int access, String name, String desc, String signature, String[] exceptions) {
                    return new MethodVisitor(Opcodes.ASM6) {
                        public void visitInvokeDynamicInsn(String invokedName, String invokedDesc, jdk.internal.org.objectweb.asm.Handle bootstrap, Object... args) {
                            for (Object arg : args) {
                                if (arg instanceof jdk.internal.org.objectweb.asm.Handle && ((jdk.internal.org.objectweb.asm.Handle) arg).getOwner().startsWith("java/util/zip/"))
                                    System.out.println("REGION_SCAN method=" + name + desc + " access=" + access + " indy=" + arg);
                            }
                        }
                        public void visitTypeInsn(int opcode, String type) {
                            if (opcode == Opcodes.NEW && type.startsWith("java/util/zip/"))
                                System.out.println("REGION_SCAN method=" + name + desc + " access=" + access + " NEW=" + type);
                        }
                        public void visitMethodInsn(int opcode, String owner, String method, String descriptor, boolean itf) {
                            if (owner.startsWith("java/util/zip/"))
                                System.out.println("REGION_SCAN method=" + name + desc + " access=" + access + " invoke=" + owner + "." + method + descriptor);
                        }
                    };
                }
            }, ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
        } catch (Throwable error) {
            System.err.println("REGION_SCAN failed: " + error);
        }
    }

}
