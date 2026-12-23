package ro.oxihybrid.core.agent;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;

/**
 * The project's OWN class gate: plain ASM, no Mixin service, no refmap, no
 * Mohist mixin 0.8.4.
 *
 * <p><b>Why this exists (measured, 2026-12-22).</b> Every Mixin door tried on
 * Mohist cost tens of players: NetworkCompressMixin alone = 50/100,
 * VoxelShapeSweepMixin (applied) = 43/100, mixins off = 91/100 and 100/100.
 * The rewrite -- or the service performing it -- breaks Mohist's patched
 * classes, so the door itself has to change, not the mixin list.
 *
 * <p><b>What it does.</b> One narrow swap in one method: every
 * {@code Deflater.deflate([B)I} inside {@code NettyCompressionEncoder#encode}
 * (matched by descriptor, so an SRG-renamed method still matches) becomes a
 * call to {@code PacketCompressHook.redirectFromAgent} with an identical
 * stack shape -- no frame changes, no max-stack changes, one instruction.
 *
 * <p><b>The contract that makes it safe.</b> Any failure returns {@code null}
 * and the class loads exactly as vanilla would: the gate can decline, never
 * break. The hook itself falls back to {@code self.deflate(dst)} on every
 * negative or thrown outcome, which is the JDK producing the bytes as if the
 * gate were not there.
 */
public final class OxiAgent {
    private OxiAgent() {
    }

    public static void premain(String args, Instrumentation inst) {
        try {
            inst.addTransformer(new EncodeGate(), false);
            System.out.println("OxiAgent: poarta ASM proprie inregistrata (encode gate)");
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
                // 0 = no frame computation: the swap keeps stack in/out identical
                // (Deflater, byte[] -> int both ways), so frames cannot change.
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
}
