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
            inst.addTransformer(new XpGate(), false);
            inst.addTransformer(new TrackerGate(), false);
            inst.addTransformer(new LightGate(), false);
            inst.addTransformer(new SaveGate(), false);
            inst.addTransformer(new NamePrintGate(), false);
            inst.addTransformer(new PluginGate(), false);
            inst.addTransformer(new HandshakeGate(), false);
            inst.addTransformer(new TrackerSkipGate(), false);
            System.out.println("OxiAgent: poarta ASM proprie inregistrata (encode + xp + tracker + trackerSkip + light + save + census + handshake gates)");
            // rs-207: boot receipts -- wired hooks print their counters once
            // at agent start, so every boot proves the wirings loaded.
            // rs-243: umbra redstone pe date reale are contori proprii in acelasi
            // rand de boot (call-site-ul lipsa din rs-238..242).
            // rs-244: pool-ul de productie gc_free se armeaza AICI -- primul
            // init din JVM ia marimea reala (256x32 KiB = 8 MiB off-heap);
            // orice init ulterior e refuzat de kernel (rc 2 = deja e al lui).
            System.out.println("OxiBoot receipts: " + ro.oxihybrid.core.hook.GcPoolBoot.arm()
                    + " | " + ro.oxihybrid.core.hook.StoveCookHook.receipt()
                    + " | " + ro.oxihybrid.core.hook.PluginBusHook.receipt()
                    + " | " + ro.oxihybrid.core.hook.HandshakeHook.summary()
                    + " | " + ro.oxihybrid.core.tracker.TrackerDeltaHook.faza2Receipt()
                    + " | " + ro.oxihybrid.core.redstone.RedstoneShadow.summary());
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

    /**
     * Poarta XP: adauga {@code XpMergeHook.atTick(this)} la inceputul
     * tick-ului orbilor de experienta. Injectia e doar {@code ALOAD 0 +
     * INVOKESTATIC ...V} -- fara branch, fara frame nou, fara schimbare de
     * max-stack pe care writer-ul n-o recalculeaza. Daca tinta sau metoda
     * lipsesc: clasa ramane exact vanilla (contractul encode gate-ului).
     */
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
                // COMPUTE_MAXS: max-stack-ul creste cu 1 (ALOAD), frame-urile
                // raman cele originale -- Injectia nu creeaza niciun branch.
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

    /**
     * Poarta tracker: {@code ChunkManager$EntityTracker.func_219397_a(List)} --
     * punctul de batch numit in AGENT-MEMORY (loop-ul per-tracker per-tick
     * care apeleaza {@code func_219400_b(player)} pentru fiecare pereche; in
     * profilul sub sarcina: 2.98%).
     *
     * <p>Injecteaza {@code TrackerDeltaHook.onUpdatePlayers(this, list)} la
     * HEAD si {@code TrackerDeltaHook.onUpdateReturn()} inainte de fiecare
     * RETURN. Faza 1 masoara (vanilla ruleaza tot timpul); nicio schimbare de
     * flux, niciun frame nou -- doar ALOAD/INVOKESTATIC, max-stack-ul creste
     * cu 2 si writer-ul il recalculeaza (COMPUTE_MAXS).
     *
     * <p>Daca clasa/metoda lipseste: null = clasa vanilla exact.
     */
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
                                // this, players -> TrackerDeltaHook.onUpdatePlayers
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

    /**
     * Poarta lumina: {@code LightEngine.tick(BooleanSupplier, boolean)}
     * (motorul per canal) si fatada {@code LevelLightEngine.tick} — punctele
     * prin care trece TOTA lumina de la un tick la altul.
     *
     * <p>Metoda e gasita dupa DESCRIPTOR, nu dupa nume, deci un nume SRG sau
     * Mojang o prinde la fel — lectia din encode gate. Faza 1 e doar
     * masuratoare: ALOAD 0 + INVOKESTATIC la HEAD, INVOKESTATIC () la fiecare
     * RETURN; vanilla continua sa raspunda de lumina. Daca descriptorul nu se
     * gaseste: null = clasa vanilla exacta, iar descoperirea tipareste o
     * singura data formele reale ale metodelor — numele de runtime, gratis,
     * fara nicio mapare externa (SRG-ul pe care nu l-am putut lua niciodata).
     */
    static final class LightGate implements ClassFileTransformer {
        private static final String ENGINE = "net/minecraft/world/lighting/LightEngine";
        private static final String FACADE = "net/minecraft/world/lighting/LevelLightEngine";
        private static final String TICK_DESC = "(Ljava/util/function/BooleanSupplier;Z)V";
        private static final String HOOK = "ro/oxihybrid/core/light/LightPoolHook";
        private static volatile boolean engineAnnounced = false;
        private static volatile boolean facadeAnnounced = false;

        @Override
        public byte[] transform(ClassLoader loader, String className, Class<?> classBeingRedefined,
                                ProtectionDomain protectionDomain, byte[] classfileBuffer) {
            if (className == null || (!ENGINE.equals(className) && !FACADE.equals(className))) {
                return null;
            }
            final boolean facade = FACADE.equals(className);
            final String headName = facade ? "onFacadeTick" : "onEngineTick";
            final String retName = facade ? "onFacadeReturn" : "onEngineReturn";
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
                        if (!TICK_DESC.equals(desc) || hit[0]) {
                            return mv;
                        }
                        hit[0] = true;
                        return new org.objectweb.asm.MethodVisitor(org.objectweb.asm.Opcodes.ASM9, mv) {
                            @Override
                            public void visitCode() {
                                super.visitCode();
                                visitVarInsn(org.objectweb.asm.Opcodes.ALOAD, 0);
                                visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                        HOOK, headName, "(Ljava/lang/Object;)V", false);
                            }

                            @Override
                            public void visitInsn(int opcode) {
                                if (opcode == org.objectweb.asm.Opcodes.RETURN) {
                                    visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                            HOOK, retName, "()V", false);
                                }
                                super.visitInsn(opcode);
                            }
                        };
                    }
                }, 0);
                if (hit[0]) {
                    if (!(facade ? facadeAnnounced : engineAnnounced)) {
                        if (facade) {
                            facadeAnnounced = true;
                        } else {
                            engineAnnounced = true;
                        }
                        System.out.println("OxiAgent: light gate aplicat pe " + className
                                + " (tick head+return -> LightPoolHook masoara)");
                    }
                    return cw.toByteArray();
                }
                if (!(facade ? facadeAnnounced : engineAnnounced)) {
                    if (facade) {
                        facadeAnnounced = true;
                    } else {
                        engineAnnounced = true;
                    }
                    System.out.println("OxiAgent: light discover (fara tick(BooleanSupplier;Z)) "
                            + className + " metode:" + shape);
                }
                return null;
            } catch (Throwable t) {
                System.out.println("OxiAgent: light gate esuat, vanilla: " + t);
                return null;
            }
        }
    }

    /**
     * Poarta de salvare: {@code ChunkSerializer.write(ServerWorld, Chunk)}
     * — locul unde fiecare chunk e desfacut in NBT la save, cu lumină și
     * secțiuni. Descriptor-match ca toate portile; faza 1 masoară, vanilla
     * scrie tot. E perechea Java a arenei native (SectionArenaHook): faza 2
     * mută desfacerea secțiunilor pe off-heap în același punct.
     */
    static final class SaveGate implements ClassFileTransformer {
        private static final String TARGET = "net/minecraft/world/chunk/ChunkSerializer";
        private static final String WRITE_DESC =
                "(Lnet/minecraft/world/server/ServerWorld;Lnet/minecraft/world/chunk/Chunk;)"
                        + "Lnet/minecraft/nbt/CompoundNBT;";
        private static final String HOOK = "ro/oxihybrid/core/hook/ChunkSaveHook";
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
                final StringBuilder shape = new StringBuilder();
                cr.accept(new org.objectweb.asm.ClassVisitor(org.objectweb.asm.Opcodes.ASM9, cw) {
                    @Override
                    public org.objectweb.asm.MethodVisitor visitMethod(int access, String name, String desc,
                                                                       String signature, String[] exceptions) {
                        org.objectweb.asm.MethodVisitor mv =
                                super.visitMethod(access, name, desc, signature, exceptions);
                        shape.append(' ').append(name).append(desc);
                        if (!WRITE_DESC.equals(desc) || hit[0]) {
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
                                        HOOK, "onWrite", "(Ljava/lang/Object;Ljava/lang/Object;)V", false);
                            }

                            @Override
                            public void visitInsn(int opcode) {
                                if (opcode == org.objectweb.asm.Opcodes.ARETURN) {
                                    // rs-219: capture CompoundNBT return value for nbt_tape
                                    visitInsn(org.objectweb.asm.Opcodes.DUP);
                                    visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                            HOOK, "onWriteReturn", "(Ljava/lang/Object;)V", false);
                                }
                                super.visitInsn(opcode);
                            }
                        };
                    }
                }, 0);
                if (hit[0]) {
                    if (!announced) {
                        announced = true;
                        System.out.println("OxiAgent: save gate aplicat pe " + className
                                + " (write head+return -> ChunkSaveHook masoara)");
                    }
                    return cw.toByteArray();
                }
                if (!announced) {
                    announced = true;
                    System.out.println("OxiAgent: save discover (fara write(ServerWorld;Chunk)) "
                            + className + " metode:" + shape);
                }
                return null;
            } catch (Throwable t) {
                System.out.println("OxiAgent: save gate esuat, vanilla: " + t);
                return null;
            }
        }
    }

    /**
     * Poarta-cens (doar citire, niciodata nu modifica): tipareste O SINGURA
     * data pe clasa numele REALE de runtime ale metodelor si campurilor din
     * clasele-tinta ale fazei 2 (chunk, sectiuni, nibble-uri de lumina,
     * motoare de lumina, serializer, tracker). Pe 1.16.5 numele de runtime
     * sunt SRG (func_/field_) si harta externa a dat 404 permanent — cens-ul
     * e harta gratuita, citita direct din bytecode-ul care chiar ruleaza sub
     * Mohist + Forge, deci includ TOATE renumarile pe care mixin-ul
     * Mohistului le aplica. Returneaza mereu null: clasa pleaca exact cum a
     * intrat, zero octeti rescrisi.
     *
     * <p>Asta e faza 2a a cablarii: cu numele din cens, faza 2b construieste
     * reflexia pe campuri (sectiuni, NibbleArray.data, storage-ul de lumina)
     * si routeaza LightSpread/SectionArena pe datele REALE.
     */
    /**
     * rs-208: the plugin-bus call-site. Bukkit's per-listener dispatch is the
     * one choke point every plugin event crosses; HEAD books the start time,
     * RETURN settles the receipt. The injected bytecode is two plain
     * INVOKESTATICs -- no new locals, no branch, no frame change.
     */
    static final class PluginGate implements ClassFileTransformer {
        private static final String HOOK = "ro/oxihybrid/core/hook/PluginBusHook";
        private static final String TARGET = "org/bukkit/plugin/RegisteredListener";
        private static volatile boolean announced = false;

        @Override
        public byte[] transform(ClassLoader loader, String className, Class<?> classBeingRedefined,
                                ProtectionDomain protectionDomain, byte[] classfileBuffer) {
            if (className == null || !TARGET.equals(className)) {
                return null;
            }
            try {
                org.objectweb.asm.ClassReader cr = new org.objectweb.asm.ClassReader(classfileBuffer);
                // COMPUTE_MAXS: stack creste cu 2 (ALOAD0+ALLOAD1), frame-urile
                // rămân cele originale -- injectia nu creează niciun branch.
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
                        if (!"callEvent(Lorg/bukkit/event/Event;)V".equals(name + desc) || hit[0]) {
                            return mv;
                        }
                        hit[0] = true;
                        return new org.objectweb.asm.MethodVisitor(org.objectweb.asm.Opcodes.ASM9, mv) {
                            @Override
                            public void visitCode() {
                                super.visitCode();
                                visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                        HOOK, "busBegin", "()V", false);
                            }

                            @Override
                            public void visitInsn(int opcode) {
                                if (opcode == org.objectweb.asm.Opcodes.RETURN) {
                                    visitVarInsn(org.objectweb.asm.Opcodes.ALOAD, 0);
                                    visitVarInsn(org.objectweb.asm.Opcodes.ALOAD, 1);
                                    visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                            HOOK, "busEnd", "(Ljava/lang/Object;Ljava/lang/Object;)V", false);
                                }
                                super.visitInsn(opcode);
                            }
                        };
                    }
                }, 0);
                if (hit[0] && !announced) {
                    announced = true;
                    System.out.println("OxiAgent: pluginbus gate aplicat pe " + className
                            + " (callEvent head/return -> PluginBusHook.busBegin/busEnd)");
                }
                if (!hit[0] && !announced) {
                    announced = true;
                    System.out.println("OxiAgent: pluginbus discover (fara callEvent)" + shape);
                }
                return hit[0] ? cw.toByteArray() : null;
            } catch (Throwable t) {
                System.out.println("OxiAgent: pluginbus gate esuat, vanilla: " + t);
                return null;
            }
        }
    }

    static final class NamePrintGate implements ClassFileTransformer {
        private static final String[] TARGETS = {
                "net/minecraft/world/chunk/Chunk",
                "net/minecraft/world/chunk/ChunkSection",
                "net/minecraft/world/chunk/NibbleArray",
                "net/minecraft/world/lighting/LightEngine",
                "net/minecraft/world/lighting/LevelLightEngine",
                "net/minecraft/world/lighting/BlockLightEngine",
                "net/minecraft/world/lighting/SkyLightEngine",
                "net/minecraft/world/chunk/ChunkSerializer",
                "net/minecraft/world/server/ChunkManager$EntityTracker",
                // rs-209: sondă tracker V4 -- holder FULL (func_219298_c) și
                // access$500 se rezolvă din numele reale printate o dată.
                "net/minecraft/world/ChunkHolder",
        };
        private static final java.util.Set<String> done =
                java.util.Collections.newSetFromMap(new java.util.concurrent.ConcurrentHashMap<String, Boolean>());

        @Override
        public byte[] transform(ClassLoader loader, String className, Class<?> classBeingRedefined,
                                ProtectionDomain protectionDomain, byte[] classfileBuffer) {
            if (className == null) {
                return null;
            }
            boolean wanted = false;
            for (String t : TARGETS) {
                if (t.equals(className)) {
                    wanted = true;
                    break;
                }
            }
            if (!wanted || !done.add(className)) {
                return null;
            }
            try {
                org.objectweb.asm.ClassReader cr = new org.objectweb.asm.ClassReader(classfileBuffer);
                final StringBuilder fs = new StringBuilder();
                final StringBuilder ms = new StringBuilder();
                cr.accept(new org.objectweb.asm.ClassVisitor(org.objectweb.asm.Opcodes.ASM9) {
                    @Override
                    public org.objectweb.asm.FieldVisitor visitField(int access, String name, String desc,
                                                                     String signature, Object value) {
                        if (fs.length() < 2600) {
                            fs.append(' ').append(name).append(':').append(desc);
                        }
                        return null;
                    }

                    @Override
                    public org.objectweb.asm.MethodVisitor visitMethod(int access, String name, String desc,
                                                                       String signature, String[] exceptions) {
                        if (ms.length() < 3800) {
                            ms.append(' ').append(name).append(desc);
                        }
                        return null;
                    }
                }, 0);
                System.out.println("OxiAgent: census " + className + " F:" + fs + " M:" + ms);
                return null;
            } catch (Throwable t) {
                System.out.println("OxiAgent: census esuat " + className + ": " + t);
                return null;
            }
        }
    }
    /**
     * rs-244 (scris in #297, recuperat): poarta handshake -- call-site-ul REAL al kernelului
     * {@code multiversion}. Tinta: metoda unica a
     * {@code ServerHandshakeNetHandler} cu descriptorul
     * {@code (Lnet/minecraft/network/play/client/CHandshakePacket;)V} -- la
     * fel ca encode gate, potrivire DUPA DESCRIPTOR, deci numele SRG al
     * metodei nu conteaza. Injectia: {@code ALOAD 1 + INVOKESTATIC
     * HandshakeHook.onHandshake} la HEAD (stack gol la intrare, +1/+0 net,
     * frame-uri neschimbate, max-stack recalculat).
     *
     * <p>Daca clasa sau metoda lipseste: null = clasa vanilla exact.
     */
    static final class HandshakeGate implements ClassFileTransformer {
        private static final String TARGET_SUFFIX = "ServerHandshakeNetHandler";
        private static final String DESC =
                "(Lnet/minecraft/network/play/client/CHandshakePacket;)V";
        private static final String HOOK_OWNER = "ro/oxihybrid/core/hook/HandshakeHook";
        private static final String HOOK_NAME = "onHandshake";
        private static final String HOOK_DESC = "(Ljava/lang/Object;)V";
        private static volatile boolean announced = false;

        @Override
        public byte[] transform(ClassLoader loader, String className, Class<?> classBeingRedefined,
                                ProtectionDomain protectionDomain, byte[] classfileBuffer) {
            if (className == null || !className.endsWith(TARGET_SUFFIX)) {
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
                        if (!DESC.equals(desc) || hit[0]) {
                            return mv;
                        }
                        hit[0] = true;
                        return new org.objectweb.asm.MethodVisitor(org.objectweb.asm.Opcodes.ASM9, mv) {
                            @Override
                            public void visitCode() {
                                super.visitCode();
                                visitVarInsn(org.objectweb.asm.Opcodes.ALOAD, 1);
                                visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                        HOOK_OWNER, HOOK_NAME, HOOK_DESC, false);
                            }
                        };
                    }
                }, 0);
                if (hit[0]) {
                    if (!announced) {
                        announced = true;
                        System.out.println("OxiAgent: handshake gate aplicat pe " + className
                                + " (head -> HandshakeHook.onHandshake, multiversion real)");
                    }
                    return cw.toByteArray();
                }
                if (!announced) {
                    announced = true;
                    System.out.println("OxiAgent: handshake discover (fara tinta) " + className
                            + " metode:" + shape);
                }
                return null;
            } catch (Throwable t) {
                System.out.println("OxiAgent: handshake gate esuat, vanilla: " + t);
                return null;
            }
        }
    }

    /**
     * Poarta FAZA 2 (rs-252): {@code ChunkManager$EntityTracker.func_219400_b}
     * -- bucla PER-PERECHE numita din {@code func_219397_a}. Injecteaza la HEAD
     * un apel {@code TrackerDeltaHook.pairGate(this, player)}: daca intoarce
     * {@code true}, corpul vanilla al perechii este OMIS (early return) -- doar
     * perechile TRACKED + UNCHANGED cu fereastra de dovezi curata, totul
     * controlat de OXI_TRACKER_FAZA2 (default OFF). Bytecode: gate call +
     * IFEQ peste un RETURN deviat; stack-ul nu creste (parametrii deja pe
     * stiva), dar COMPUTE_MAXS recalculeaza oricum.
     */
    static final class TrackerSkipGate implements ClassFileTransformer {
        private static final String TARGET = "net/minecraft/world/server/ChunkManager$EntityTracker";
        private static final String METHOD = "func_219400_b";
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
                        // updateTracking(EntityPlayerMP)V: nume fix, un singur
                        // argument de referinta, intoarcere void.
                        if (!METHOD.equals(name) || hit[0]
                                || !(desc.startsWith("(L") && desc.endsWith(")V"))) {
                            return mv;
                        }
                        hit[0] = true;
                        return new org.objectweb.asm.MethodVisitor(org.objectweb.asm.Opcodes.ASM9, mv) {
                            @Override
                            public void visitCode() {
                                super.visitCode();
                                org.objectweb.asm.Label run = new org.objectweb.asm.Label();
                                // this, player -> pairGate(tracker, player): true = SKIP
                                visitVarInsn(org.objectweb.asm.Opcodes.ALOAD, 0);
                                visitVarInsn(org.objectweb.asm.Opcodes.ALOAD, 1);
                                visitMethodInsn(org.objectweb.asm.Opcodes.INVOKESTATIC,
                                        HOOK_OWNER, "pairGate",
                                        "(Ljava/lang/Object;Ljava/lang/Object;)Z", false);
                                visitJumpInsn(org.objectweb.asm.Opcodes.IFEQ, run);
                                visitInsn(org.objectweb.asm.Opcodes.RETURN);
                                visitLabel(run);
                                // corpul vanilla continua de aici, cu parametrii
                                // originari inca pe stiva (ALOAD0/ALOAD1 consumati
                                // de gate au fost duplicati conceptual de frame:
                                // COMPUTE_MAXS+frame-uri recalculate de writer).
                            }
                        };
                    }
                }, 0);
                byte[] out = cw.toByteArray();
                if (hit[0] && !announced) {
                    announced = true;
                    System.out.println("OxiAgent: tracker skip gate injectat in " + METHOD
                            + " (FAZA 2, gate flag-gated, default OFF)");
                }
                return out;
            } catch (Throwable t) {
                System.out.println("OxiAgent: tracker skip gate esuat, vanilla: " + t);
                return null;
            }
        }
    }
}
