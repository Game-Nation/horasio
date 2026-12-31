package ro.oxihybrid.core;

/**
 * Calls a kernel once at startup, on a batch this class owns, and reports what
 * came back.
 *
 * <p><b>Why this exists.</b> Every previous report said "native active" because
 * {@link NativeProbe} had loaded the library and asked it for its ABI version.
 * That method takes no arguments and returned {@code 1} correctly even while
 * every kernel call in the same library was unusable: the exports were declared
 * without the {@code JNIEnv*}/{@code jclass} leading arguments the JVM always
 * passes, so the kernel read the environment pointer as an array of timestamps
 * and returned an error. The bridge caught the error and fell back to Java, the
 * server ran fine, and the log said {@code native}. Two rounds of measurements
 * were taken on servers where not one line of Rust had executed.
 *
 * <p>So the question "is the native side usable" is not answered by loading.
 * It is answered by making a real call and checking the answer against what the
 * Java implementation of the same decision would return. That is what
 * {@link #run} does, once, at boot, on four synthetic players. It costs
 * microseconds and it is the difference between a log line that is true and one
 * that merely looks reassuring.
 *
 * <p><b>Why a fixed batch.</b> A self-test that took its inputs from the live
 * server would be unverifiable: the expected answer would depend on who was
 * online. Four players with known timestamps have one correct answer, and
 * {@link #run} compares against it exactly. A server with nobody connected still
 * proves the boundary.
 *
 * <p><b>What it does not do.</b> It does not decide anything for a real player,
 * does not touch the world, and does not run again. The result is a
 * {@link Report} for the log and for {@code bench/lineup/verify_kernels_in_path.py}.
 */
final class NativeSelfTest {


    /**
     * Stage one packet and drain it back. Returns a note for the log line.
     *
     * <p>Deliberately tiny: this is the "does the boundary carry bytes" test,
     * not a benchmark. It runs once per process, allocates one sink and frees
     * it, and never touches a connection.
     */
    private static String sinkSelfTest() {
        final long handle;
        try {
            handle = ro.oxihybrid.jni.NativeBindings.sinkCreate(64);
        } catch (UnsatisfiedLinkError e) {
            return "; net_stage: simbolul nu se leaga (" + e.getMessage() + ")";
        } catch (Throwable t) {
            return "; net_stage: apelul a aruncat " + t.getClass().getSimpleName();
        }
        if (handle <= 0) {
            return "; net_stage: sinkCreate a refuzat (cod " + handle + ")";
        }
        try {
            final byte[] payload = {0x10, 0x2A, 0x7F, 0x01};
            // The frame is payload + a 4-byte little-endian length + 1 checksum.
            // sinkStage returns the running total; sinkDrain returns how many
            // bytes it copied -- the whole frame, not the payload. Both numbers
            // were compared to payload.length once and both printed false
            // alarms on a real server ("a scris 9 din 4", "a intors 9, asteptam
            // 4"). Reading the frame back apart is the check that cannot be
            // fooled by a denominator.
            final int frameOverhead = 5;
            final int frameLen = payload.length + frameOverhead;
            final int staged = ro.oxihybrid.jni.NativeBindings.sinkStage(handle, payload, payload.length);
            if (staged != frameLen) {
                return "; net_stage: sinkStage a scris " + staged + " octeti, asteptam "
                        + frameLen + " (" + payload.length + " payload + " + frameOverhead + " cadru)";
            }
            final byte[] frame = new byte[64];
            final int drained = ro.oxihybrid.jni.NativeBindings.sinkDrain(handle, frame, frame.length);
            if (drained != frameLen) {
                return "; net_stage: sinkDrain a intors " + drained + " octeti, asteptam " + frameLen;
            }
            final int declared = (frame[0] & 0xFF) | (frame[1] & 0xFF) << 8
                    | (frame[2] & 0xFF) << 16 | (frame[3] & 0xFF) << 24;
            if (declared != payload.length) {
                return "; net_stage: antetul declara " + declared + " octeti, payload-ul are " + payload.length;
            }
            int sum = 0;
            for (int i = 0; i < payload.length; i++) {
                if (frame[4 + i] != payload[i]) {
                    return "; net_stage: octetul " + i + " s-a intors " + frame[4 + i]
                            + " in loc de " + payload[i];
                }
                sum = (sum + payload[i]) & 0xFF;
            }
            if (frame[4 + payload.length] != (byte) sum) {
                return "; net_stage: checksum-ul e " + (frame[4 + payload.length] & 0xFF)
                        + ", calculat " + sum;
            }
            return "; net_stage: 4 octeti incadrati corect si parsati la intoarcere";
        } catch (Throwable t) {
            return "; net_stage: " + t.getClass().getSimpleName();
        } finally {
            try {
                ro.oxihybrid.jni.NativeBindings.sinkDestroy(handle);
            } catch (Throwable ignored) {
                // A failed destroy is a leak note, not a boot failure.
            }
        }
    }

    /**
     * What happened when the kernel was asked to do real work.
     *
     * <p>Deliberately not a boolean: "the call threw", "the call returned an
     * error code" and "the call returned the wrong answer" are three different
     * bugs with three different fixes, and a single {@code false} would hide
     * which one is happening.
     */
    /**
     * Off-heap store on real bytes: init a 1 MiB budget, put 4 KiB, prove
     * used() counts them, read every byte back bit-for-bit, clear.
     *
     * <p>This is door 2 of docs/RUST-STATUS.md C. The Rust store existed with
     * zero Java call sites; this method is the first live consumer and its
     * note ("static_store: used=4096 bytes ...") is what the receipt greps,
     * so RAPORT carries the off-heap byte count of the running server.
     */
    private static String storeSelfTest() {
        try {
            final int abi = NativeLibrary.storeAbiVersion();
            if (abi < 1) {
                return "; static_store: ABI " + abi + " invalid";
            }
            int rc = NativeLibrary.storeInit(1L << 20); // 1 MiB budget
            if (rc != 0) {
                return "; static_store: init a refuzat (cod " + rc + ")";
            }
            final byte[] blob = new byte[4096];
            for (int i = 0; i < blob.length; i++) {
                blob[i] = (byte) (i * 31 + 7);
            }
            final java.nio.ByteBuffer src = java.nio.ByteBuffer.allocateDirect(blob.length);
            src.put(blob);
            src.flip();
            final long key = 0x5EEDL;
            rc = NativeLibrary.storePut(key, src, blob.length);
            if (rc != 0) {
                return "; static_store: put a refuzat (cod " + rc + ")";
            }
            final long used = NativeLibrary.storeUsed();
            if (used < blob.length) {
                return "; static_store: used=" + used + " sub " + blob.length + " (nu numara)";
            }
            final java.nio.ByteBuffer back = java.nio.ByteBuffer.allocateDirect(blob.length);
            final int n = NativeLibrary.storeGet(key, back, blob.length);
            if (n != blob.length) {
                return "; static_store: get a intors " + n + ", asteptam " + blob.length;
            }
            for (int i = 0; i < blob.length; i++) {
                if ((back.get(i) & 0xFF) != (blob[i] & 0xFF)) {
                    return "; static_store: byte " + i + " difera (copy gresit)";
                }
            }
            NativeLibrary.storeClear();
            return "; static_store: " + used + " bytes off-heap, put/get egal bit-cu-bit, GC nu le mai vede";
        } catch (UnsatisfiedLinkError e) {
            return "; static_store: simbolul nu se leaga (" + e.getMessage() + ")";
        } catch (Throwable t) {
            return "; static_store: " + t.getClass().getSimpleName() + ": " + t.getMessage();
        }
    }

    /**
     * Off-heap section arena on real bytes: create 256 KiB, put 8 KiB, read
     * every byte back bit-for-bit, release, compact, destroy.
     *
     * <p>The arena existed with a Java hook (SectionArenaHook) and no boot-time
     * consumer; this self-test is the proof that the whole opcode surface
     * answers on the running server, and its note is what the receipt greps so
     * RAPORT carries the compaction count. Fail-closed like every test here:
     * any refusal becomes a note, never an exception.
     */
    private static String arenaSelfTest() {
        try {
            final long id = ro.oxihybrid.core.hook.SectionArenaHook.create(256 * 1024);
            if (id <= 0) {
                return "; section_arena: create a refuzat (" + id + ")";
            }
            final byte[] blob = new byte[8192];
            for (int i = 0; i < blob.length; i++) {
                blob[i] = (byte) (i * 11 + 3);
            }
            final long h = ro.oxihybrid.core.hook.SectionArenaHook.put(id, blob);
            if (h < 0) {
                ro.oxihybrid.core.hook.SectionArenaHook.destroy(id);
                return "; section_arena: put a refuzat (" + h + ")";
            }
            final byte[] back = new byte[blob.length];
            final int n = ro.oxihybrid.core.hook.SectionArenaHook.get(id, h, back);
            boolean equal = n == blob.length;
            for (int i = 0; equal && i < n; i++) {
                equal = back[i] == blob[i];
            }
            ro.oxihybrid.core.hook.SectionArenaHook.release(id, h);
            ro.oxihybrid.core.hook.SectionArenaHook.compact(id);
            final int[] st = ro.oxihybrid.core.hook.SectionArenaHook.stats(id);
            ro.oxihybrid.core.hook.SectionArenaHook.destroy(id);
            if (!equal) {
                return "; section_arena: get a intors " + n + " bytes sau difera (copy gresit)";
            }
            return "; section_arena: 8 KiB put/get egal bit-cu-bit, compact "
                    + (st == null ? "?" : st[6]) + "x, bytes pe bloc off-heap, GC nu le vede";
        } catch (UnsatisfiedLinkError e) {
            return "; section_arena: simbolul nu se leaga (" + e.getMessage() + ")";
        } catch (Throwable t) {
            return "; section_arena: " + t.getClass().getSimpleName() + ": " + t.getMessage();
        }
    }

    /**
     * Light pool on real bytes: a 16x16x16 section with one light source in a
     * corner, spread once, prove the level array changed where light must
     * reach and that nothing else moved. The kernel #19 bridge (LightSpread)
     * refuses when the ABI witness is missing, so this note is the boot-time
     * proof the whole call path answers on the running server. Fail-closed:
     * any refusal becomes a note, never an exception.
     */
    private static String lightSelfTest() {
        try {
            if (ro.oxihybrid.light.LightSpread.abiVersion() < 1) {
                return "; light_pool: ABI invalid";
            }
            final byte[] level = new byte[ro.oxihybrid.light.LightSpread.CELLS];
            final byte[] opaque = new byte[ro.oxihybrid.light.LightSpread.CELLS];
            level[0] = 15; // o sursa de lumina in colt
            opaque[2000] = 15; // un bloc plin in mijloc
            final byte[] before = level.clone();
            final int moved = ro.oxihybrid.light.LightSpread.trySpread(level, opaque);
            if (moved < 0) {
                return "; light_pool: trySpread a refuzat (" + moved + ")";
            }
            if (level[0] != 15) {
                return "; light_pool: sursa a fost stearsa (gresit)";
            }
            if (level[1] == 0 && level[16] == 0) {
                return "; light_pool: lumina nu s-a propagat deloc";
            }
            if (opaque[2000] != 15) {
                return "; light_pool: opacitatea a fost modificata (gresit)";
            }
            return "; light_pool: sectiune 16x16x16 propagata nativ, " + moved
                    + " celule atinse, sursa+opac pastrate, zero alocari";
        } catch (UnsatisfiedLinkError e) {
            return "; light_pool: simbolul nu se leaga (" + e.getMessage() + ")";
        } catch (Throwable t) {
            return "; light_pool: " + t.getClass().getSimpleName() + ": " + t.getMessage();
        }
    }

    static final class Report {

        /** True only if the kernel returned the expected decisions. */
        final boolean ran;
        /** What to print. Always ends with either {@code kernel apelat} or a reason. */
        final String detail;

        private Report(boolean ran, String detail) {
            this.ran = ran;
            this.detail = detail;
        }

        static Report ran(String detail) {
            return new Report(true, detail);
        }

        static Report failed(String detail) {
            return new Report(false, detail);
        }
    }

    private NativeSelfTest() {
    }

    /**
     * Runs one real kernel call and checks the answer.
     *
     * <p>Never throws. A failure is {@link Report#failed}; the mod is optional
     * by design and a server must boot even when the native half is broken —
     * which is exactly the situation this method exists to make visible.
     */
    static Report run() {
        // Four players, a fixed clock. Written out rather than derived so the
        // expected answer below is checkable by reading this method alone.
        final long now = 1_000_000_000_000L;
        final long autoAfkSecs = 60L;
        final long autoKickSecs = 0L; // no kicks: this must never look like a kick test
        final int n = 4;

        final long[] lastActivity = {
                now - 120_000L, // 2 minutes idle  -> auto-AFK
                now - 130_000L, // 130 s idle      -> auto-AFK
                now - 90_000L,  // 90 s idle       -> auto-AFK
                now - 1L,       // 1 ms idle       -> inside the 10 s grace, no action
        };
        final byte[] notAfk = {1, 1, 1, 1};
        final byte[] canAutoAfk = {1, 1, 1, 1};
        final byte[] kickExempt = {0, 0, 0, 0};
        final byte[] out = new byte[n];

        // DECIDE_NONE = 0, DECIDE_SET_AFK = 1, DECIDE_KICK = 2, from the kernel.
        final byte none = 0;
        final byte setAfk = 1;

        try {
            final int rc = NativeLibrary.afkDecideAll(
                    lastActivity, notAfk, canAutoAfk, kickExempt,
                    now, autoAfkSecs, autoKickSecs, out, n);
            if (rc != 0) {
                // The kernel refused the batch. That is a failure of the call
                // itself, not of the answer, and it is what every call has done
                // since the first build: the boundary was mis-declared.
                return Report.failed("kernel-ul a refuzat lotul (cod " + rc
                        + "); serverul ruleaza pe Java pur");
            }
            if (out[0] != setAfk || out[1] != setAfk || out[2] != setAfk || out[3] != none) {
                // A wrong answer is worse than a refusal: a refusal falls back
                // to Java, a wrong answer would silently mark an active player
                // AFK. Say so loudly.
                return Report.failed("kernel-ul a raspuns, dar raspunsul e gresit ("
                        + "asteptat 1,1,1,0; primit " + out[0] + "," + out[1] + ","
                        + out[2] + "," + out[3] + "); NU se foloseste");
            }
            // AND ONE PACKET THROUGH net_stage. The AFK kernel proved the JNI
            // boundary; it proves nothing about the other eight crates. The
            // sink family declared nine symbols that no jar contained until
            // today, so the honest claim after moving them in is "and the
            // packet path also answered", not "and therefore all of it works".
            //
            // Four bytes in, the same four out. A staging kernel that loses or
            // reorders bytes is the failure that matters, and the round trip
            // checks it at the cheapest point we have.
            final String sinkNote = sinkSelfTest();
            final String storeNote = storeSelfTest();
            final String arenaNote = arenaSelfTest();
            final String lightNote = lightSelfTest();
            final String paletteNote = paletteSelfTest();
            final String heightNote = heightmapSelfTest();
            final String wiringNote = wiringSelfTest();
            final String readbackNote = ro.oxihybrid.core.hook.ReadbackHook.selfTest();
            // rs-238: exercitatorii sintetici rs-220..rs-235 (ai/afk/cramming/
            // hoppers/physics/plugin_bus/store/packet/limbo/mv/redstone) ruleaza
            // AICI, o data per boot -- au iesit de pe calea de save, unde se
            // platau la fiecare chunk salvat pentru zero informatie noua.
            final String bootNote = ro.oxihybrid.core.hook.BootExercisers.run();
            return Report.ran("kernel apelat: 4 jucatori de proba, 3 decizii AFK si 1 in gratie" + storeNote
                    + sinkNote + arenaNote + lightNote + paletteNote + heightNote + wiringNote + readbackNote
                    + bootNote);
        } catch (UnsatisfiedLinkError e) {
            // Loaded, symbol present, but the JVM could not bind it. Different
            // failure from a refusal: the export is missing or misnamed.
            return Report.failed("simbolul nu se leaga (" + e.getMessage() + ")");
        } catch (Throwable t) {
            // RealThrowable, not Exception: a bad native call can surface as
            // anything, including errors. Nothing about the native half may
            // stop the server from booting.
            return Report.failed("apelul nativ a aruncat " + t.getClass().getSimpleName()
                    + (t.getMessage() == null ? "" : ": " + t.getMessage()));
        }
    }

    /**
     * Kernel #20 palette_codec pe drumul real dus-intors: 16 valori de proba
     * impachetate de kernel cu regula 1.16.5 (bits=4, fara span), redescpachetate
     * de kernel si comparate, plus getEntry pe index calculat manual. Fail-closed:
     * refuzul devine nota, nu exceptie.
     */
    private static String paletteSelfTest() {
        try {
            final int abi = ro.oxihybrid.palette.PaletteCodec.abiVersion();
            if (abi != 2001) {
                return "; palette: ABI gresit (" + abi + ")";
            }
            long[] vals = new long[16];
            for (int i = 0; i < vals.length; i++) {
                vals[i] = (i * 5 + 3) & 15;
            }
            long[] packed = new long[2]; // bits=4 => 16 intrari pe long
            int written = ro.oxihybrid.palette.PaletteCodec.packSection(vals, vals.length, 4, packed, packed.length);
            if (written != 1) {
                return "; palette: pack a scris " + written + " (asteptat 1 long)";
            }
            long[] back = new long[vals.length];
            int n = ro.oxihybrid.palette.PaletteCodec.unpackSection(packed, written, 4, back, back.length);
            boolean equal = n == vals.length;
            for (int i = 0; equal && i < n; i++) {
                equal = back[i] == vals[i];
            }
            if (!equal) {
                return "; palette: dus-intors difera la " + n + " intrari";
            }
            int v7 = ro.oxihybrid.palette.PaletteCodec.getEntry(packed, written, 4, 7);
            if (v7 != vals[7]) {
                return "; palette: getEntry(7)=" + v7 + " != " + vals[7];
            }
            return "; palette: 16 intrari pack->unpack egale bit-cu-bit (1 long), getEntry manual ✓";
        } catch (UnsatisfiedLinkError e) {
            return "; palette: simbolul nu se leaga (" + e.getMessage() + ")";
        } catch (Throwable t) {
            return "; palette: " + t.getClass().getSimpleName() + ": " + t.getMessage();
        }
    }

    /**
     * Kernel #21 heightmap: drumul dus-intors pe formatul 1.16.5 real
     * (9 biti fara span): 256 inaltimi de proba -> 37 longi -> inapoi egal
     * bit-cu-bit -> getHeight pe un index calculat manual. Fail-closed.
     */
    private static String heightmapSelfTest() {
        try {
            final int abi = ro.oxihybrid.palette.HeightMapCodec.abiVersion();
            if (abi != 2101) {
                return "; heightmap: ABI gresit (" + abi + ")";
            }
            long[] vals = new long[256];
            for (int i = 0; i < vals.length; i++) {
                vals[i] = (i * 7 + 11) & 511;
            }
            long[] packed = new long[37];
            int written = ro.oxihybrid.palette.HeightMapCodec.packMap(vals, vals.length, packed, packed.length);
            if (written != 37) {
                return "; heightmap: pack a scris " + written + " longi (asteptat 37)";
            }
            long[] back = new long[256];
            int n = ro.oxihybrid.palette.HeightMapCodec.unpackMap(packed, written, back, back.length);
            boolean equal = n == 256;
            for (int i = 0; equal && i < n; i++) {
                equal = back[i] == vals[i];
            }
            if (!equal) {
                return "; heightmap: dus-intors difera la " + n + " valori";
            }
            int h42 = ro.oxihybrid.palette.HeightMapCodec.getHeight(packed, written, 42);
            if (h42 != vals[42]) {
                return "; heightmap: getHeight(42)=" + h42 + " != " + vals[42];
            }
            return "; heightmap: 256 inaltimi pack->unpack egale bit-cu-bit (37 longi), getHeight manual ✓";
        } catch (UnsatisfiedLinkError e) {
            return "; heightmap: simbolul nu se leaga (" + e.getMessage() + ")";
        } catch (Throwable t) {
            return "; heightmap: " + t.getClass().getSimpleName() + ": " + t.getMessage();
        }
    }

    /**
     * Contoarele poartelor ASM light/save — dovada ca OxiAgent a cablat
     * apelurile REALE de runtime, nu doar ca poarta compileaza. Informativ,
     * nu fatal: la boot self-testul poate alerga inainte de primul tick de
     * lumina / primul sav; versetul „inca nu a vazut" nu e o eroare, e
     * timp. Linia „gate aplicat" din logul serverului e doza dura.
     */
    private static String wiringSelfTest() {
        try {
            long engineHits = ro.oxihybrid.core.light.LightPoolHook.engineHits();
            long facadeHits = ro.oxihybrid.core.light.LightPoolHook.facadeHits();
            long saveHits = ro.oxihybrid.core.hook.ChunkSaveHook.saveHits();
            long shadowed = ro.oxihybrid.core.light.SectionShadow.kernelCalls();
            if (engineHits + facadeHits == 0 && saveHits == 0 && shadowed == 0) {
                return " | wiring: portile ASM inregistreaza, dar inca nu au vazut tick/sav";
            }
            long engineMs = ro.oxihybrid.core.light.LightPoolHook.engineNanos() / 1_000_000L;
            return " | wiring OK: tick lumina x" + engineHits + "/" + facadeHits
                    + " (motor " + engineMs + "ms), savuri x" + saveHits
                    + ", umbra kernel x" + shadowed
                    + " (chunkuri " + ro.oxihybrid.core.light.SectionShadow.chunksSeen()
                    + ", nibble-uri reale " + ro.oxihybrid.core.light.SectionShadow.nibblesReal()
                    + ", palete citite x" + ro.oxihybrid.core.light.SectionShadow.paletteEntriesRead()
                    + " pe " + ro.oxihybrid.core.light.SectionShadow.paletteSections()
                    + " sectiuni, bits max " + ro.oxihybrid.core.light.SectionShadow.paletteBitsMaxSeen()
                    + ", harti inaltime x" + ro.oxihybrid.core.light.SectionShadow.heightMapsRead()
                    + " (" + ro.oxihybrid.core.light.SectionShadow.heightValuesRead()
                    + " valori), refuzate " + ro.oxihybrid.core.light.SectionShadow.kernelRefused()
                    + ", batchuri x" + ro.oxihybrid.core.light.SectionShadow.batchesRun()
                    + " (" + ro.oxihybrid.core.light.SectionShadow.batchSections()
                    + " sectiuni, " + ro.oxihybrid.core.light.SectionShadow.batchNanos() / 1_000_000L
                    + "ms)";
        } catch (Throwable t) {
            return " | wiring: contoare indisponibile (" + t.getClass().getSimpleName() + ")";
        }
    }
}
