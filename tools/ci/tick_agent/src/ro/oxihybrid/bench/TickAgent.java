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
        final String regionLib = System.getProperty("oxibench.regionRustLibrary");
        if (regionLib != null) {
            try { RegionRust.init(regionLib); }
            catch (Throwable failure) { throw new IllegalStateException("REGION_RUST load failed", failure); }
        }
        instrumentation.addTransformer(new ClassFileTransformer() {
            public byte[] transform(ClassLoader loader, String name, Class<?> redef,
                                    ProtectionDomain domain, byte[] bytes) {
                if ("net/minecraft/world/chunk/storage/RegionFileVersion".equals(name)) {
                    if (Boolean.getBoolean("oxibench.scanRegion")) scanRegion(bytes);
                    return regionLib == null ? null : transformRegion(bytes);
                }
                if ("io/izzel/arclight/common/asm/AsyncCatcher".equals(name) && Boolean.getBoolean("oxibench.mcmtPump")) return transformAsyncCatcher(bytes);
                if ("org/bukkit/plugin/SimplePluginManager".equals(name) && Boolean.getBoolean("oxibench.mcmtPump")) return transformPluginManager(bytes);
                if ("org/jmt/mcmt/asmdest/ASMHookTerminator".equals(name) && Boolean.getBoolean("oxibench.mcmtPump")) return transformMcmt(bytes);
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

    private static byte[] transformAsyncCatcher(byte[] bytes) {
        ClassReader reader = new ClassReader(bytes);
        ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
        final int[] hits = {0};
        reader.accept(new ClassVisitor(Opcodes.ASM6, writer) {
            public MethodVisitor visitMethod(int access, String name, String desc, String sig, String[] exceptions) {
                MethodVisitor next = super.visitMethod(access, name, desc, sig, exceptions);
                if (!"checkOp".equals(name)) return next;
                return new MethodVisitor(Opcodes.ASM6, next) {
                    public void visitMethodInsn(int op, String owner, String method, String descriptor, boolean itf) {
                        if (op == Opcodes.INVOKEVIRTUAL && "java/util/concurrent/CompletableFuture".equals(owner) &&
                            "get".equals(method) && "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;".equals(descriptor)) {
                            super.visitMethodInsn(Opcodes.INVOKESTATIC, "ro/oxihybrid/bench/McmtBridge", "awaitFuture",
                                "(Ljava/util/concurrent/CompletableFuture;JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", false);
                            hits[0]++;
                        } else super.visitMethodInsn(op, owner, method, descriptor, itf);
                    }
                };
            }
        }, 0);
        if (hits[0] != 1) throw new IllegalStateException("MCMT_ASYNC expected one future wait, got " + hits[0]);
        System.out.println("MCMT_ASYNC replaced=" + hits[0]);
        return writer.toByteArray();
    }

    private static byte[] transformPluginManager(byte[] bytes) {
        ClassReader reader = new ClassReader(bytes);
        ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
        final int[] hits = {0};
        reader.accept(new ClassVisitor(Opcodes.ASM6, writer) {
            public MethodVisitor visitMethod(int access, String name, String desc, String sig, String[] exceptions) {
                MethodVisitor next = super.visitMethod(access, name, desc, sig, exceptions);
                if (!"callEvent".equals(name) || !"(Lorg/bukkit/event/Event;)V".equals(desc)) return next;
                hits[0]++;
                return new MethodVisitor(Opcodes.ASM6, next) {
                    public void visitCode() {
                        super.visitCode();
                        super.visitVarInsn(Opcodes.ALOAD, 0);
                        super.visitVarInsn(Opcodes.ALOAD, 1);
                        super.visitMethodInsn(Opcodes.INVOKESTATIC, "ro/oxihybrid/bench/McmtBridge", "dispatchEvent", "(Ljava/lang/Object;Ljava/lang/Object;)Z", false);
                        jdk.internal.org.objectweb.asm.Label vanilla = new jdk.internal.org.objectweb.asm.Label();
                        super.visitJumpInsn(Opcodes.IFEQ, vanilla);
                        super.visitInsn(Opcodes.RETURN);
                        super.visitLabel(vanilla);
                        super.visitFrame(Opcodes.F_SAME, 0, null, 0, null);
                    }
                };
            }
        }, 0);
        if (hits[0] != 1) throw new IllegalStateException("MCMT_EVENT expected one callEvent, got " + hits[0]);
        System.out.println("MCMT_EVENT replaced=" + hits[0]);
        return writer.toByteArray();
    }

    // MCMT blocks the main thread on a Phaser, while Arclight workers can
    // synchronously queue work to that same thread. Drain the Arclight queue
    // during this one barrier; do not bypass async checks or alter other calls.
    private static byte[] transformMcmt(byte[] bytes) {
        ClassReader reader = new ClassReader(bytes);
        ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
        final int[] hits = {0};
        reader.accept(new ClassVisitor(Opcodes.ASM6, writer) {
            public MethodVisitor visitMethod(int access, String name, String desc, String sig, String[] exceptions) {
                MethodVisitor next = super.visitMethod(access, name, desc, sig, exceptions);
                if (!"postTick".equals(name) || !"(Lnet/minecraft/server/MinecraftServer;)V".equals(desc)) return next;
                return new MethodVisitor(Opcodes.ASM6, next) {
                    public void visitMethodInsn(int opcode, String owner, String method, String descriptor, boolean itf) {
                        if (opcode == Opcodes.INVOKEVIRTUAL && "java/util/concurrent/Phaser".equals(owner) &&
                            "arriveAndAwaitAdvance".equals(method) && "()I".equals(descriptor)) {
                            super.visitVarInsn(Opcodes.ALOAD, 0);
                            super.visitMethodInsn(Opcodes.INVOKESTATIC, "ro/oxihybrid/bench/McmtBridge", "arriveAndPump",
                                "(Ljava/util/concurrent/Phaser;Ljava/lang/Object;)I", false);
                            hits[0]++;
                        } else super.visitMethodInsn(opcode, owner, method, descriptor, itf);
                    }
                };
            }
        }, 0);
        if (hits[0] != 1) throw new IllegalStateException("MCMT_PUMP expected one barrier, got " + hits[0]);
        System.out.println("MCMT_PUMP replaced=" + hits[0]);
        return writer.toByteArray();
    }

    private static byte[] transformRegion(byte[] bytes) {
        ClassReader reader = new ClassReader(bytes);
        ClassWriter writer = new ClassWriter(reader, 0);
        final int[] hits = {0};
        reader.accept(new ClassVisitor(Opcodes.ASM6, writer) {
            public MethodVisitor visitMethod(int access, String method, String desc, String sig, String[] ex) {
                MethodVisitor next = super.visitMethod(access, method, desc, sig, ex);
                if (!"<clinit>".equals(method)) return next;
                return new MethodVisitor(Opcodes.ASM6, next) {
                    public void visitInvokeDynamicInsn(String name, String descriptor, jdk.internal.org.objectweb.asm.Handle bootstrap, Object... args) {
                        for (int i = 0; i < args.length; i++) {
                            if (!(args[i] instanceof jdk.internal.org.objectweb.asm.Handle)) continue;
                            jdk.internal.org.objectweb.asm.Handle h = (jdk.internal.org.objectweb.asm.Handle) args[i];
                            if (h.getTag() == Opcodes.H_NEWINVOKESPECIAL && "java/util/zip/DeflaterOutputStream".equals(h.getOwner()) && "(Ljava/io/OutputStream;)V".equals(h.getDesc())) {
                                args[i] = new jdk.internal.org.objectweb.asm.Handle(Opcodes.H_INVOKESTATIC,
                                    "ro/oxihybrid/bench/RegionRust", "wrap", "(Ljava/io/OutputStream;)Ljava/io/OutputStream;", false);
                                hits[0]++;
                            }
                        }
                        super.visitInvokeDynamicInsn(name, descriptor, bootstrap, args);
                    }
                };
            }
        }, 0);
        if (hits[0] != 1) throw new IllegalStateException("REGION_RUST unexpected constructor handles=" + hits[0]);
        System.out.println("REGION_RUST replaced=" + hits[0]);
        return writer.toByteArray();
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
