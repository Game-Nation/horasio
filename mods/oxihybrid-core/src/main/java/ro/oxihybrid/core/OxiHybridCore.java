package ro.oxihybrid.core;

import net.minecraftforge.fml.common.Mod;
import ro.oxihybrid.core.backend.BackendSelector;
import ro.oxihybrid.core.hook.CallEconomy;
import ro.oxihybrid.core.hook.EntityBoxHook;

import java.util.logging.Logger;

/**
 * The mod's entry point, deliberately the smallest class in the project.
 *
 * <p><b>Why it is this small.</b> Forge needs a class carrying {@code @Mod} or it
 * reports "constructed 0 mods" and refuses to start -- which is exactly what
 * happened when this file was excluded from the jar to avoid needing a Minecraft
 * toolchain. The fix is not a bigger entry point; it is an entry point that
 * imports one Forge annotation and nothing else, so it can be compiled against
 * any jar that contains FML.
 *
 * <p><b>All the decisions live elsewhere.</b> {@link BackendSelector} and
 * {@link NativeProbe} are plain Java with no Minecraft or Forge imports, which
 * is why they can be built with a bare JDK and tested without a server. They
 * answer one question: can the native side be used, and if not, why.
 *
 * <p><b>What the log line means.</b> {@code OxiHybrid backend: ...} is read by a
 * human, not by code. "native" means the Rust library loaded and answered with
 * the ABI this build expects; anything else means Java runs, and the message
 * says which of the failure modes happened -- no library in the jar, a library
 * that would not load, or a version mismatch. There is no third state and no
 * silent fallback: the decision is taken once and printed.
 *
 * <p><b>Client untouched.</b> Nothing here registers packets, handlers or
 * rendering. A vanilla Forge client connects to this server exactly as it would
 * to any other.
 */
@Mod(OxiHybridCore.MODID)
public final class OxiHybridCore {

    public static final String MODID = "oxihybridcore";

    /** java.util.logging, not log4j: one less thing the build has to find. */
    private static final Logger LOG = Logger.getLogger("OxiHybrid/Core");

    public OxiHybridCore() {
        // No event registration, no extension points: this class exists so Forge
        // can find the mod at all. The selector is built once from the real
        // system state, its decision is forced immediately (so the answer cannot
        // depend on who asks first), and the verdict is logged at INFO so a
        // server operator sees it in the console without enabling anything.
        //
        // The probe looks for the native library beside the jar and then inside
        // it, and asks it for its ABI version. It never throws and never stops
        // the server: a mod whose optional half is missing must still boot.
        // CRITERIUL NUMARUL UNU, SCRIS IN COD SI NU IN DOC: clientul e normal.
        // Un mod de pe server apare in handshake-ul FML, iar Forge 1.16.5 refuza
        // clientul care nu-l are, cu „missing mod(s)“, daca modul nu declara el
        // insusi ca e server-side. Docul de mai sus afirma ca „a vanilla Forge
        // client connects“ fara nici un test facut cu un client real (vezi si
        // docs/AGENT-MEMORY.md: „no real Forge client“). Acum declaratia exista,
        // cu dovada printata la boot, iar tools/ci/verify_client_compat.py o
        // pazeste sa nu dispara intr-un merge.
        ServerSideOnly.declare(LOG);

        final BackendSelector selector =
                BackendSelector.forCurrentProcess(NativeProbe.probe());
        selector.decide();
        LOG.info("OxiHybrid backend: " + selector.describe());
        // Printed at BOOT, not only at shutdown: a server killed with SIGKILL
        // never runs a shutdown hook, and the run that finally put Rust on a
        // real server was exactly that -- the backend line was there, the
        // hook line was not, and the difference between "the kernel loaded"
        // and "the kernel compressed a packet" had to be reconstructed by
        // hand. This line says what WILL be attempted; the hook line says what
        // actually happened, and the pair is what a receipt can be trusted on.
        // WHAT IS WIRED, SAID AT BOOT AND NOT ONLY AT SHUTDOWN.
        //
        // A SIGKILLed server never runs a shutdown hook, and the run that first
        // put Rust on a real server was exactly that: the backend line was in
        // the log, the hook summary was not, and "the kernel loaded" had to be
        // told apart from "the kernel compressed a packet" by hand.
        LOG.info("OxiHybrid hook: " + describeWiring());

        // "Loaded" and "usable" are not the same claim, and confusing them cost
        // two rounds of measurements. One real kernel call, once, on four
        // synthetic players, checked against the answer the Java implementation
        // would give. Only this line means Rust actually ran.
        if (selector.decide().usesNative()) {
            final NativeSelfTest.Report report = NativeSelfTest.run();
            LOG.info("OxiHybrid kernel: " + report.detail);
            if (!report.ran) {
                // Louder on purpose. A server that fell back is not broken --
                // it is running Java, which is correct -- but the opposite must
                // never be written into a log quietly.
                LOG.warning("OxiHybrid kernel NU ruleaza; serverul foloseste Java pura."
                        + " Orice randare 'rust' fara linia de mai sus nu e o masuratoare Rust.");
            }
        } else {
            LOG.info("OxiHybrid kernel: nemasurat (partea nativa nu e activa)");
        }

        // GRANITA, MASURATA PE MASINA ASTA, LA PORNIRE.
        // ------------------------------------------
        // Fiecare kernel nativ are acelasi compromis: un drum Java->Rust costa
        // zeci de nanosecunde, iar munca pe care o face poate fi mai mica decat
        // atat. Masuratorile din repo arata ambele directii: `spatial_hash` e
        // de 3x mai LENT la 64 de entitati si de 5,36x mai rapid la 4096.
        // Pragul dintre ele difera de la masina la masina si de la kernel la
        // kernel, iar pana acum fiecare prag din cod era o constanta aleasa de
        // cineva (`MIN_BATCH = 64`, `NATIVE_MIN = 256`) cu un comentariu care
        // rationa despre nanosecunde -- rationament bun, numar ghicit.
        //
        // Linia asta inlocuieste ghicitul cu o masuratoare facuta chiar aici,
        // pe procesorul care ruleaza serverul, cu JIT-ul asta, acum. Pleaca de
        // la o metoda nativa care nu face nimic: timpul ei ESTE traversarea.
        //
        // Nu promite un castig. Spune unde incepe sa merite si, cand nu merita
        // deloc, spune exact asta -- ca nimeni sa nu poata citea in log un
        // "nativ activ" si sa creada ca s-a optimizat ceva.
        //
        // Se face dupa self-test si inainte de orice altceva, pentru ca e
        // singurul numar din tot raportul care nu poate fi dedus din altceva.
        try {
            final boolean nativeOn = selector.decide().usesNative();
            final CallEconomy.Profile economy = CallEconomy.measure(nativeOn);
            LOG.info("OxiHybrid granita: " + economy.summary());
        } catch (Throwable t) {
            // O masuratoare care arunca la pornire nu are voie sa impiedice
            // pornirea. Se spune in log si atat.
            LOG.warning("OxiHybrid granita: nemasurata: " + t);
        }

        // REGISTER THE SHUTDOWN VERDICTS, AND SAY WHETHER IT WORKED.
        // ------------------------------------------------------
        // `registerShutdownVerdicts` was written as a separate method during a
        // refactor and then never called -- so the hook that produces every
        // verdict in this file was registered by nobody, and a run would have
        // ended with zero OxiHybrid lines and no error anywhere. The comment
        // below was already in the file for a different hook with exactly the
        // same defect ("EntityBoxHook.summary() existed for a week with no
        // caller"). A method with no caller is the most common bug in this
        // project, so the call is now explicit and its failure is loud.
        try {
            registerShutdownVerdicts();
        } catch (Throwable t) {
            LOG.severe("OxiHybrid: could not register the shutdown verdicts, "
                    + "so no verdict will be printed: " + t);
        }

        // THE COUNTER THAT PROVES THE MIXIN APPLIED, READ ONCE AT SHUTDOWN.
        //
        // EntityBoxHook.summary() existed for a week with no caller, which is
        // the same defect as a native method with no caller: a number nobody
        // prints is a number nobody has. A shutdown hook needs no Forge event
        // and no new import -- Runtime.addShutdownHook is JDK -- and the line
        // it prints answers the one question the mixin cannot answer about
        // itself: did the injector actually apply on this server?
        //
        // If the mixin did not apply, the counters stay at zero and the line
        // says "0 sweeps", which is the honest reading of "we do not know".
        // A mixin that fails to apply looks exactly like one that works until
        // something counts.
        // THE LINE THAT SAYS WHICH SIDE OF THE BOUNDARY IS LIVE.
        //
        // The four counters below are the only ones a receipt can be built
        // from, and each answers a different question:
        //
        //   backends   the library mapped. Not a win, a precondition.
        //   compress   the kernel answered at least once, and how many bytes.
        //   level 1    the Deflater redirect applied (a JDK-only win).
        //   sweeps     the collision mixin applied. It counts; it does not
        //              replace anything, and the line says so rather than
        //              letting a count imply an optimisation.
        //
        // `PacketCompressHook.proven()` is the one that decides whether any
        // Rust claim in a report is true, so it is printed FIRST, and the word
        // UNPROVEN is printed when it is false. A run that ends before the
        // shutdown hook fires prints none of this, and absence is also a
        // truthful answer: the receipt then says the module wrote no verdict.
    }

    private void registerShutdownVerdicts() {
        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
            // WHY THESE LINES GO TO System.out AND NOT THROUGH THE LOGGER.
            // ---------------------------------------------------------
            // Every verdict below was written with LOG.info and wrapped in a
            // catch that wrote LOG.warning. A run ended cleanly ("oprit curat"),
            // the shutdown hook ran, and the published log contained exactly TWO
            // OxiHybrid lines -- none of the verdicts. The reason is that at
            // shutdown the logger has already been torn down by the server, so
            // LOG.info and the LOG.warning that reports its failure BOTH go
            // nowhere. A diagnostic whose failure path is also a diagnostic is
            // not a diagnostic.
            //
            // System.out is the one stream that is still connected when the
            // shutdown hook runs, and it is also the stream the server's own
            // redirect sends to the log file. Same file, no logger, cannot be
            // swallowed.
            emit("OxiHybrid hook: packet compress: " + describeCompress());
            try {
                emit("OxiHybrid hook: packet compress: " + (ro.oxihybrid.core.net.PacketCompressHook.proven()
                            ? "PROVEN" : "UNPROVEN")
                        + " -- " + ro.oxihybrid.core.net.PacketCompressHook.stats());
            } catch (Throwable t) {
                emit("OxiHybrid hook: compress counters unavailable: " + t);
            }
            try {
                emit("OxiHybrid hook: " + ro.oxihybrid.core.hook.CompressLevelHook.summary());
            } catch (Throwable t) {
                emit("OxiHybrid hook: compress level unavailable: " + t);
            }
            try {
                emit("OxiHybrid hook: " + EntityBoxHook.summary());
            } catch (Throwable t) {
                emit("OxiHybrid hook: sweep counter unavailable: " + t);
            }
            // THE CULL KERNEL, CHECKED BEFORE IT IS TRUSTED.
            // -------------------------------------------
            // The self-test runs here, at shutdown, against a hand-counted
            // nine-box frustum: four inside, four outside (one per plane), one
            // straddling the near plane. If the kernel disagrees with the Java
            // oracle on data whose answer is known, that is printed as an error
            // and the kernel is poisoned for the rest of the processes' life.
            //
            // A kernel that only ever reports "calls=0" has proved nothing, so
            // the self-test result is the one line that says whether the code
            // path is even correct -- separately from whether anything called it.
            try {
                final String cullSelf = ro.oxihybrid.entity.NativeCull.selfTest();
                if (cullSelf == null) {
                    emit("OxiHybrid hook: cull kernel self-test OK (5 of 9 visible," + " hand-counted)");
                } else {
                    emit("OxiHybrid hook: CULL KERNEL WRONG -- " + cullSelf);
                    ro.oxihybrid.entity.NativeCull.poison("self-test: " + cullSelf);
                }
            } catch (Throwable t) {
                emit("OxiHybrid hook: cull self-test unavailable: " + t);
            }
            try {
                emit("OxiHybrid hook: " + ro.oxihybrid.entity.CullHook.stats());
            } catch (Throwable t) {
                emit("OxiHybrid hook: cull counters unavailable: " + t);
            }
            // WHICH FIELD IS THE BOX. Read from the class, not from memory.
            // SweepKernelHook has been written and uninvoked for a week because
            // the AABB it needs is one of eight obfuscated fields, and guessing
            // one has already cost this project twice. This line answers it.
            try {
                emit("OxiHybrid probe: " + ro.oxihybrid.core.net.MethodProbe.describeSpliterator());
            } catch (Throwable t) {
                emit("OxiHybrid probe: spliterator unavailable: " + t);
            }
        }, "oxihybrid-hook-summary"));
    }

    /**
     * Which parts of this jar are actually on a path, in one line.
     *
     * <p>Written because every claim in this project's reports was assembled by
     * reading boot logs, and a boot log cannot say "this mixin is in the config
     * but not in the jar" or "this class is in the jar and nothing calls it".
     * The constants below are compiled into the same jar as the code they
     * describe, so a build that drops one cannot leave this line unchanged.
     */
    /**
     * Print a verdict at shutdown, in a way that cannot be swallowed.
     *
     * <p>At shutdown the server's logger is already closed, so LOG.* writes
     * vanish -- and so does the LOG.warning that reports the write failing.
     * System.out is still connected and is what the server's own redirect sends
     * to the log file.
     *
     * <p>Never throws. A diagnostic that can take down the shutdown of a server
     * is worse than no diagnostic.
     */
    private static void emit(String line) {
        try {
            System.out.println(line);
            System.out.flush();
        } catch (Throwable ignored) {
            // Nothing left to do, and nothing to report it to.
        }
    }

    /** The compression counters, or the reason they could not be read. */
    private static String describeCompress() {
        try {
            return (ro.oxihybrid.core.net.PacketCompressHook.proven()
                    ? "PROVEN" : "UNPROVEN")
                    + " -- " + ro.oxihybrid.core.net.PacketCompressHook.stats();
        } catch (Throwable t) {
            return "counters threw: " + t;
        }
    }

    /**
     * Whether the mixin can see a packet's bytes on this JVM.
     *
     * <p>Reflection is used because the JDK keeps a Deflater's input in a
     * private field and offers no accessor. A JDK that forbids the read is not
     * a failure: the hook then refuses every packet and the JDK compresses, so
     * the server behaves exactly as it did before this mod was installed. The
     * line exists so that the difference is in the log rather than inferred.
     */
    /**
     * DID THE MIXIN CONFIG EVEN GET LOADED?
     *
     * <p>Six rounds of "the kernel is loaded but never called" had one cause and
     * it was never a bug in the kernel: the mixin was not being applied, and
     * nothing said so. {@code mixins.json} had {@code required: false}, so a
     * config that failed to load -- or a mixin that failed to match its target
     * because the method is SRG-named and this build has {@code refmap: false}
     * -- failed <b>silently</b>. The mod booted, logged "nativ activ", and ran
     * pure Java.
     *
     * <p>This asks Mixin whether our config is in the service's list, from the
     * one place that can: the running Mixin subsystem. It is reflective on
     * purpose -- naming a Mixin class from here would fail the first compile
     * pass, which is the same trap as the mixin itself.
     *
     * @return "loaded" when our config is registered with Mixin, "NOT LOADED"
     *         when it is not, or the exception that stopped the question
     */
    private static String mixinConfigState() {
        try {
            final Class<?> services = Class.forName("org.spongepowered.asm.service.MixinService");
            final Object service = services.getMethod("getService").invoke(null);
            if (service == null) {
                return "unknown (no Mixin service)";
            }
            // WHERE THIS WENT WRONG ONCE, AND WHAT THE SERVER SAID.
            // ------------------------------------------------
            // This asked `service.getClass().getMethod("getMixinConfigs")` and
            // the server answered, every boot:
            //
            //   mixin config: unknown (NoSuchMethodException:
            //     org.spongepowered.asm.service.modlauncher.MixinServiceModLauncher
            //     .getMixinConfigs())
            //
            // `getMethod` searches public methods of the class and its
            // superclasses. `MixinServiceModLauncher` extends
            // `MixinServiceModLauncherCommon`, which is not public, and declares
            // `getMixinConfigs` by implementing `IMixinService`. A reflective
            // lookup through a non-public superclass is rejected -- so the
            // method exists, is public on the interface, and is unreachable from
            // the concrete class.
            //
            // The fix is to ask the INTERFACE. That is the type Mixin's own code
            // calls through, and it is the type whose contract we are reading.
            // THE QUESTION ABOVE NEVER WORKED, AND THAT IS THE POINT.
            // ------------------------------------------------
            // `IMixinService` in Mixin 0.8 has no `getMixinConfigs()` at all --
            // not on the interface, not on the concrete service. So this branch
            // has thrown NoSuchMethodException on EVERY boot of EVERY run and
            // printed `mixin config: unknown`, and `unknown` was read as "the
            // config is probably fine, the counters are just zero for some
            // reason". A diagnostic that always fails is worse than none: it
            // fills the line where the real answer should be.
            //
            // So the answer comes from the CLASS FILE, not from Mixin's list.
            // Mixin renames an injected handler into the target class. If
            // `NettyCompressionEncoder` has no method whose name contains
            // `oxi$deflateNative`, then `PacketDeflateMixin` did not apply --
            // whatever any config list says. This cannot be true by accident:
            // the name is in no vanilla class.
            //
            // Per-target, because "the config loaded" and "the mixin applied"
            // are different claims and only the second one matters.
            final String[][] probes = {
                // {target class, handler name fragment, what it enables}
                {"net.minecraft.network.NettyCompressionEncoder", "oxi$deflateNative",
                 "compression"},
                {"net.minecraft.util.math.shapes.VoxelShapeSpliterator", "oxi$countSweep",
                 "collision counter"},
                {"net.minecraft.world.server.ServerChunkProvider", "oxihybrid$clearBetweenTicks",
                 "chunk list reuse"},
            };
            final StringBuilder sb = new StringBuilder();
            for (final String[] pr : probes) {
                String verdict;
                try {
                    final Class<?> target = Class.forName(pr[0]);
                    boolean found = false;
                    for (final java.lang.reflect.Method tm : target.getDeclaredMethods()) {
                        if (tm.getName().contains(pr[1])) { found = true; break; }
                    }
                    verdict = (pr[2] + "=" + (found ? "APPLIED" : "NOT APPLIED"));
                } catch (Throwable t) {
                    // The target class is not on this classpath -- not a mixin
                    // failure, and it must not read like one.
                    verdict = (pr[2] + "=no such class");
                }
                if (sb.length() > 0) { sb.append(' '); }
                sb.append(verdict);
            }
            // AND THE QUESTION MIXIN'S ERROR ACTUALLY ASKS.
            // -----------------------------------------
            // Mixin says, for all three:
            //
            //   InvalidMixinException: The specified mixin
            //   'ro.oxihybrid.core.mixin.VoxelShapeSweepMixin' was not found
            //
            // The classes ARE in the jar (the build lists them). So either the
            // class is not loadable from the loader Mixin searches, or it is
            // loadable and Mixin is looking somewhere else. Those are different
            // bugs with different fixes, and until now nothing in the log could
            // tell them apart.
            //
            // Three separate questions, because one answer cannot cover all:
            //   1. can THIS class (the mod) load it, by name?
            //   2. does the RESOURCE exist at the path Mixin reads
            //      (`getResourceAsStream("<package>/<Name>.class")`)?
            //   3. what does the resource's URL look like -- jar:file:... tells
            //      us which jar and which loader actually served it.
            String mixinProbe;
            try {
                final String fqcn = "ro.oxihybrid.core.mixin.VoxelShapeSweepMixin";
                final String path = "ro/oxihybrid/core/mixin/VoxelShapeSweepMixin.class";
                // The target's loader, obtained WITHOUT naming a Minecraft type:
                // the decision layer compiles without stubs, so a `Foo.class`
                // literal here would put this file in the mixin layer and break
                // the build (check 27 exists because that happened).
                ClassLoader tl = null;
                try {
                    tl = Class.forName("net.minecraft.util.math.shapes.VoxelShapeSpliterator")
                            .getClassLoader();
                } catch (Throwable ignored) {
                    // Not loadable from here; `target[class=...]` below reports it.
                }
                final ClassLoader targetLoader = tl;
                final ClassLoader[] loaders = {
                    OxiHybridCore.class.getClassLoader(),
                    targetLoader,
                    Thread.currentThread().getContextClassLoader(),
                };
                final String[] names = {"mod", "target", "thread"};
                final StringBuilder mp = new StringBuilder();
                for (int i = 0; i < loaders.length; i++) {
                    final ClassLoader cl = loaders[i];
                    String canClass, canRes;
                    try {
                        canClass = (cl == null) ? "bootloader"
                                : (Class.forName(fqcn, false, cl) != null ? "yes" : "?");
                    } catch (Throwable t) {
                        // The class NAME in the message is the whole point:
                        // "NoClassDefFoundError" alone hides which type the
                        // loader refused (root-cause hunt, 2026-12-22).
                        String msg = t.getMessage();
                        if (msg == null) { msg = ""; }
                        msg = msg.replace('\n', ' ').replace('\r', ' ');
                        if (msg.length() > 90) { msg = msg.substring(0, 90); }
                        canClass = t.getClass().getSimpleName()
                                 + (msg.isEmpty() ? "" : ":" + msg);
                    }
                    try {
                        canRes = (cl != null && cl.getResource(path) != null) ? "yes" : "no";
                    } catch (Throwable t) {
                        canRes = t.getClass().getSimpleName();
                    }
                    if (mp.length() > 0) { mp.append(' '); }
                    mp.append(names[i]).append("[class=").append(canClass)
                      .append(" res=").append(canRes).append(']');
                }
                // The URL itself, from the loader Mixin would use. This is the
                // difference between "the file is in our jar" and "the class is
                // on the classpath Mixin reads".
                String url = "none";
                try {
                    final java.net.URL u = OxiHybridCore.class.getClassLoader() != null
                            ? OxiHybridCore.class.getClassLoader().getResource(path) : null;
                    if (u != null) {
                        final String full = u.toString();
                        // Truncated to the interesting part: which archive.
                        url = full.length() > 90 ? full.substring(0, 90) + "..." : full;
                    }
                } catch (Throwable t) {
                    url = t.getClass().getSimpleName();
                }
                mixinProbe = "mixin class seen by " + mp + " url=" + url;
            } catch (Throwable t) {
                mixinProbe = "mixin class probe failed: " + t.getClass().getSimpleName();
            }
            return sb.toString() + " || " + mixinProbe;
        } catch (Throwable t) {
            // ClassNotFound here means Mixin is not on this classpath at all,
            // which is itself the answer: nothing can have been applied.
            return "unknown (" + t.getClass().getSimpleName()
                    + (t.getMessage() == null ? "" : ": " + t.getMessage()) + ")";
        }
    }

    private static String packetVisibility() {
        try {
            return ro.oxihybrid.core.net.DeflaterInput.describe();
        } catch (Throwable t) {
            return "unavailable (" + t.getClass().getSimpleName() + ")";
        }
    }

    private static String describeWiring() {
        // NOT a class literal: the mixin compiles in a second javac pass, against
        // Minecraft stubs, so naming the class here would fail the first pass.
        // The one line a receipt can be read from: whether a packet CAN cross
        // into Rust, decided by reflection on this JDK at boot, not by a
        // config flag that might describe a different machine.
        //
        // "readable" means the kernel will see packets; "NOT readable" means
        // every packet stays in the JDK and the server is exactly vanilla with
        // a journal. Both are correct outcomes; only one is a measurement.
        // THE SOURCE IS THE CALL SITE, NOT A REFLECTION PROBE.
        // ------------------------------------------------
        // This used to report only whether Deflater's private field could be
        // read, and on JDK 17 it cannot -- so the line said "packet input NOT
        // readable" on a server where the mixin was capturing every packet at
        // NetworkManager's own setInput call and the kernel could see all of
        // them. A diagnostic that describes the fallback is worse than none:
        // it invites a conclusion about the path that is actually running.
        return "mixin config: " + mixinConfigState()
                + " | collision counter=VoxelShapeSweepMixin"
                + " | deflater-level-1=on (NetworkCompressMixin back on javap"
                + " evidence run 50417438319: NEW in <init>, func_179299_a is"
                + " a setter; shutdown counter decides; a JDK-only win, no Rust)"
                + " | packet-source: NetworkManager.setInput (captured at the call site,"
                + " no module flags); reflection fallback: " + packetVisibility()
                // THE SERVER NAMES ITS OWN METHODS.
                // Every attempt to target NetworkManager's packet compressor has
                // been a guess at a mapping name, and CatServer is not vanilla:
                // it ships its own patched classes. These two fields cost one
                // reflection walk at boot and turn the next run from a guess into
                // a lookup -- which is the difference between five dispatches and
                // one.
                + " || " + ro.oxihybrid.core.net.MethodProbe.describe()
                + " || " + ro.oxihybrid.core.net.MethodProbe.deflaterFields()
                // AND THE CLASS THE COMPRESSION MIXIN ACTUALLY TARGETS.
                // Its own line, because the line above is already at the limit
                // of what a person reads in a log.
                + " || " + ro.oxihybrid.core.net.MethodProbe.describeCompressionEncoder();
    }
}
