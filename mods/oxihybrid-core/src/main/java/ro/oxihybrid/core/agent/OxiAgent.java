package ro.oxihybrid.core.agent;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;

/* / | The project's OWN class gate: plain ASM, no Mixin service, no refmap, no | Mohist mixin 0.8.4. | <p><b>Why this exists (measured, 2026-12-22).</b> Every Mixin door tried on | Mohist cost tens of players: NetworkCompressMixin alone = 50/100, | VoxelShapeSweepMixin (applied) = 43/100, mixins off = 91/100 and 100/100. | The rewrite -- or the service performing it -- breaks Mohist's patched | classes, so the door itself has to change, not the mixin list. | <p><b>What it does.</b> One narrow swap in one method: every | {@code Deflater.deflate([B)I} inside {@code NettyCompressionEncoder#encode} | (matched by descriptor, so an SRG-renamed method still matches) becomes a | call to {@code PacketCompressHook.redirectFromAgent} with an identical | stack shape -- no frame changes, no max-stack changes, one instruction. | <p><b>The contract that makes it safe.</b> Any failure returns {@code null} | and the class loads exactly as vanilla would: the gate can decline, never | break. The hook itself falls back to {@code self.deflate(dst)} on every | negative or thrown outcome, which is the JDK producing the bytes as if the | gate were not there. | / */
public final class OxiAgent {
    private OxiAgent() {
    }

    public static void premain(String args, Instrumentation inst) {
        try {
            inst.addTransformer(new EncodeGate(), false);
            inst.addTransformer(new XpGate(), false);
            inst.addTransformer(new TrackerGate(), false);
            inst.addTransformer(new RegionProbe(), false);
            System.out.println("OxiAgent: poarta ASM proprie inregistrata (encode + xp + tracker gates + region probe)");
        } catch (Throwable t) {
            System.out.println("OxiAgent: inregistrare esuata, se ruleaza vanilla: " + t);
        }
    }

    static final class EncodeGate implements ClassFileTransformer {
        private static final String TARGET = "net/minecraft/network/NettyCompressionEncoder";
        private static final String ENCODE_DESC =
                "(Lio/netty/channel/ChannelHandlerContext;Lio/netty/buffer/ByteBuf;Lio/netty/buffer/ByteBuf;)V";
        private static final String HOOK_OWNER = "ro/oxihybrid/core/net/PacketCompressHook";
        private static final String HOOK_NAME = "redirectFromAgent";
        private static final String HOOK_DESC = "(Ljava/util/zip/Deflater;[B)I";

        @Override
        public byte[] transform(ClassLoader loader, String className, Class<?> classBeingRedefined,
                                ProtectionDomain protectionDomain, byte[] classfileBuffer) {
            if (!TARGET.equals(className)) {
                return null;
            }
            try {
                org.objectweb.asm.ClassReader cr = new org.objectweb.asm.ClassReader(classfileBuffer);
                org.objectweb.asm.ClassWriter cw = new org.objectweb.asm.ClassWriter(cr, 0);
                final int[] hits = {0};
                cr.accept(new org.objectweb.asm.ClassVisitor(org.objectweb.asm.Opcodes.ASM9, cw) {
                    @Override
                    public org.objectweb.asm.MethodVisitor visitMethod(int access, String name, String desc,
                                                                       String signature, String[] exceptions) {
                        org.objectweb.asm.MethodVisitor mv =
                                super.visitMethod(access, name, desc, signature, exceptions);
                        if (!ENCODE_DESC.equals(desc)) {
                            return mv;
                        }
                        return new org.objectweb.asm.MethodVisitor(org.objectweb.asm.Opcodes.ASM9, mv) {
                            @Override
                            public void visitMethodInsn(int opcode, String owner, String mname,
                                                        String mdesc, boolean isInterface) {
                                if (opcode == org.objectweb.asm.Opcodes.INVOKEVIRTUAL
                                        && "java/util/zip/Deflater".equals(owner)
                                        && "deflate".equals(mname)
                                        && "([B)I".equals(mdesc)) {
                                    hits[0]++;
                                    super.visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                            HOOK_OWNER, HOOK_NAME, HOOK_DESC, false);
                                    return;
                                }
                                super.visitMethodInsn(opcode, owner, mname, mdesc, isInterface);
                            }
                        };
                    }
                }, 0);
                if (hits[0] > 0) {
                    System.out.println("OxiAgent: encode gate aplicat, "
                            + hits[0] + " apel(uri) Deflater.deflate([B)I redirectate");
                    return cw.toByteArray();
                }
                System.out.println("OxiAgent: tinta deflate([B)I negasita in encode -- clasa ramane vanilla");
                return null;
            } catch (Throwable t) {
                System.out.println("OxiAgent: transform esuat, vanilla: " + t);
                return null;
            }
        }
    }

    /* / | Poarta XP: adauga {@code XpMergeHook.atTick(this)} la inceputul | tick-ului orbilor de experienta. Injectia e doar {@code ALOAD 0 + | INVOKESTATIC ...V} -- fara branch, fara frame nou, fara schimbare de | max-stack pe care writer-ul n-o recalculeaza. Daca tinta sau metoda | lipsesc: clasa ramane exact vanilla (contractul encode gate-ului). | / */
    static final class XpGate implements ClassFileTransformer {
        private static final String HOOK_OWNER = "ro/oxihybrid/core/xp/XpMergeHook";
        private static final String HOOK_NAME = "atTick";
        private static final String HOOK_DESC = "(Ljava/lang/Object;)V";
        private static volatile boolean announced = false;

        @Override
        public byte[] transform(ClassLoader loader, String className, Class<?> classBeingRedefined,
                                ProtectionDomain protectionDomain, byte[] classfileBuffer) {
            if (className == null
                    || !(className.endsWith("ExperienceOrb") || className.endsWith("ExperienceOrbEntity"))) {
                return null;
            }
            try {
                org.objectweb.asm.ClassReader cr = new org.objectweb.asm.ClassReader(classfileBuffer);
                org.objectweb.asm.ClassWriter cw = new org.objectweb.asm.ClassWriter(
                        cr, org.objectweb.asm.ClassWriter.COMPUTE_MAXS);
                final boolean[] hit = {false};
                final StringBuilder shape = new StringBuilder();
                cr.accept(new org.objectweb.asm.ClassVisitor(org.objectweb.asm.Opcodes.ASM9, cw) {
                    @Override
                    public org.objectweb.asm.MethodVisitor visitMethod(int access, String name, String desc,
                                                                       String signature, String[] exceptions) {
                        org.objectweb.asm.MethodVisitor mv =
                                super.visitMethod(access, name, desc, signature, exceptions);
                        shape.append(' ').append(name).append(desc);
                        if (!"()V".equals(desc) || hit[0]) {
                            return mv;
                        }
                        if (!"tick".equals(name) && !"func_70071_h_".equals(name)) {
                            return mv;
                        }
                        hit[0] = true;
                        return new org.objectweb.asm.MethodVisitor(org.objectweb.asm.Opcodes.ASM9, mv) {
                            @Override
                            public void visitCode() {
                                super.visitCode();
                                visitVarInsn(org.objectweb.asm.Opcodes.ALOAD, 0);
                                visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                        HOOK_OWNER, HOOK_NAME, HOOK_DESC, false);
                            }
                        };
                    }
                }, 0);
                if (hit[0]) {
                    if (!announced) {
                        announced = true;
                        System.out.println("OxiAgent: xp gate aplicat pe " + className
                                + " (tick head -> XpMergeHook.atTick)");
                    }
                    return cw.toByteArray();
                }
                if (!announced) {
                    announced = true;
                    System.out.println("OxiAgent: xp discover (fara tick) " + className
                        + " metode:" + shape);
                }
                return null;
            } catch (Throwable t) {
                System.out.println("OxiAgent: xp gate esuat, vanilla: " + t);
                return null;
            }
        }
    }

    /* / | Poarta tracker: {@code ChunkManager$EntityTracker.func_219397_a(List)} -- | punctul de batch numit in AGENT-MEMORY (loop-ul per-tracker per-tick | care apeleaza {@code func_219400_b(player)} pentru fiecare pereche; in | profilul sub sarcina: 2.98%). | <p>Injecteaza {@code TrackerDeltaHook.onUpdatePlayers(this, list)} la | HEAD si {@code TrackerDeltaHook.onUpdateReturn()} inainte de fiecare | RETURN. Faza 1 masoara (vanilla ruleaza tot timpul); nicio schimbare de | flux, niciun frame nou -- doar ALOAD/INVOKESTATIC, max-stack-ul creste | cu 2 si writer-ul il recalculeaza (COMPUTE_MAXS). | <p>Daca clasa/metoda lipseste: null = clasa vanilla exact. | / */
    static final class TrackerGate implements ClassFileTransformer {
        private static final String TARGET = "net/minecraft/world/server/ChunkManager$EntityTracker";
        private static final String METHOD = "func_219397_a";
        private static final String DESC = "(Ljava/util/List;)V";
        private static final String HOOK_OWNER = "ro/oxihybrid/core/tracker/TrackerDeltaHook";
        private static volatile boolean announced = false;

        @Override
        public byte[] transform(ClassLoader loader, String className, Class<?> classBeingRedefined,
                                ProtectionDomain protectionDomain, byte[] classfileBuffer) {
            if (!TARGET.equals(className)) {
                return null;
            }
            try {
                org.objectweb.asm.ClassReader cr = new org.objectweb.asm.ClassReader(classfileBuffer);
                org.objectweb.asm.ClassWriter cw = new org.objectweb.asm.ClassWriter(
                        cr, org.objectweb.asm.ClassWriter.COMPUTE_MAXS);
                final boolean[] hit = {false};
                cr.accept(new org.objectweb.asm.ClassVisitor(org.objectweb.asm.Opcodes.ASM9, cw) {
                    @Override
                    public org.objectweb.asm.MethodVisitor visitMethod(int access, String name, String desc,
                                                                       String signature, String[] exceptions) {
                        org.objectweb.asm.MethodVisitor mv =
                                super.visitMethod(access, name, desc, signature, exceptions);
                        if (!METHOD.equals(name) || !DESC.equals(desc) || hit[0]) {
                            return mv;
                        }
                        hit[0] = true;
                        return new org.objectweb.asm.MethodVisitor(org.objectweb.asm.Opcodes.ASM9, mv) {
                            @Override
                            public void visitCode() {
                                super.visitCode();
                                visitVarInsn(org.objectweb.asm.Opcodes.ALOAD, 0);
                                visitVarInsn(org.objectweb.asm.Opcodes.ALOAD, 1);
                                visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                        HOOK_OWNER, "onUpdatePlayers",
                                        "(Ljava/lang/Object;Ljava/util/List;)V", false);
                            }

                            @Override
                            public void visitInsn(int opcode) {
                                if (opcode == org.objectweb.asm.Opcodes.RETURN) {
                                    visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                            HOOK_OWNER, "onUpdateReturn", "()V", false);
                                }
                                super.visitInsn(opcode);
                            }
                        };
                    }
                }, 0);
                if (hit[0]) {
                    if (!announced) {
                        announced = true;
                        System.out.println("OxiAgent: tracker gate aplicat pe " + className
                                + " (" + METHOD + " head+return -> TrackerDeltaHook)");
                    }
                    return cw.toByteArray();
                }
                if (!announced) {
                    announced = true;
                    System.out.println("OxiAgent: tracker discover (fara " + METHOD + ") " + className);
                }
                return null;
            } catch (Throwable t) {
                System.out.println("OxiAgent: tracker gate esuat, vanilla: " + t);
                return null;
            }
        }
    }

    /* Sondeaza IO-ul de regiuni: acelasi schimb de instructiune ca EncodeGate, dar
       pe Descriptorul cu ([BII)I, in clasele de chunk (RegionFile + inner ChunkBuffer).
       Nu schimba comportamentul: metoda noastra apeleaza inapoi aceeasi metoda JDK. */
    static final class RegionProbe implements ClassFileTransformer {
        private static final String TARGET_A = "net/minecraft/world/storage/RegionFile";
        private static final String TARGET_B = "net/minecraft/world/storage/RegionFile$ChunkBuffer";
        private static final String HOOK_OWNER = "ro/oxihybrid/core/storage/RegionZipProbe";

        @Override
        public byte[] transform(ClassLoader loader, String className, Class<?> classBeingRedefined,
                                ProtectionDomain protectionDomain, byte[] classfileBuffer) {
            if (!TARGET_A.equals(className) && !TARGET_B.equals(className)) {
                return null;
            }
            try {
                org.objectweb.asm.ClassReader cr = new org.objectweb.asm.ClassReader(classfileBuffer);
                org.objectweb.asm.ClassWriter cw = new org.objectweb.asm.ClassWriter(cr, 0);
                final int[] dz = {0};
                final int[] iz = {0};
                cr.accept(new org.objectweb.asm.ClassVisitor(org.objectweb.asm.Opcodes.ASM9, cw) {
                    @Override
                    public org.objectweb.asm.MethodVisitor visitMethod(int access, String name, String desc,
                                                                      String signature, String[] exceptions) {
                        org.objectweb.asm.MethodVisitor mv = super.visitMethod(access, name, desc, signature, exceptions);
                        return new org.objectweb.asm.MethodVisitor(org.objectweb.asm.Opcodes.ASM9, mv) {
                            @Override
                            public void visitMethodInsn(int opcode, String owner, String mname, String mdesc, boolean isInterface) {
                                if (opcode == org.objectweb.asm.Opcodes.INVOKEVIRTUAL
                                        && "([BII)I".equals(mdesc) && !isInterface) {
                                    if ("java/util/zip/Deflater".equals(owner) && "deflate".equals(mname)) {
                                        dz[0]++;
                                        super.visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC, HOOK_OWNER,
                                                "deflate", "(Ljava/util/zip/Deflater;[BII)I", false);
                                        return;
                                    }
                                    if ("java/util/zip/Inflater".equals(owner) && "inflate".equals(mname)) {
                                        iz[0]++;
                                        super.visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC, HOOK_OWNER,
                                                "inflate", "(Ljava/util/zip/Inflater;[BII)I", false);
                                        return;
                                    }
                                }
                                super.visitMethodInsn(opcode, owner, mname, mdesc, isInterface);
                            }
                        };
                    }
                }, 0);
                if (dz[0] + iz[0] > 0) {
                    System.out.println("OxiAgent: region probe aplicat pe " + className
                            + ", " + dz[0] + " deflate si " + iz[0] + " inflate blocate");
                    return cw.toByteArray();
                }
                System.out.println("OxiAgent: " + className + " nu are deflate/inflate ([BII)I vizibil");
                return null;
            } catch (Throwable t) {
                System.out.println("OxiAgent: region probe refuza clasa " + className + ": " + t);
                return null;
            }
        }
    }

}
