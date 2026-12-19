package ro.oxihybrid.core.mixin;

import net.minecraft.network.NettyCompressionEncoder;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import java.util.zip.Deflater;

import ro.oxihybrid.core.hook.CompressLevelHook;

/**
 * The Deflater every outgoing packet goes through, built at compression level 1.
 *
 * <p><b>The measurement this comes from.</b> PacketFixer (CurseForge, server
 * side, 1.21) does exactly this: "Compression tuning: forces the Deflater to
 * level 1 via reflection (faster, slightly larger packets)". Velocity ships the
 * same knob as {@code compression-level}. The trade is known and one-directional:
 * zlib level 1 is several times cheaper in CPU than the default level 6, and the
 * packet gets a few percent bigger. On a server whose bottleneck is one tick
 * thread, that is CPU bought at the price of bandwidth.
 *
 * <p><b>Why this and not the Rust kernel, yet.</b> {@code packet_zlib} is the
 * faster compressor and it is proved byte-identical, but wiring it needs the JDK
 * Deflater object itself, which means a mixin that hands a pooled native buffer
 * INTO the Netty pipeline instead of a new byte[]. That is a change to a class
 * that already has a header and a length prefix written around its output, and
 * getting it wrong corrupts the stream. Level 1 is the same win taken with one
 * constructor argument and no byte ever leaving Java's own Deflater -- it cannot
 * produce a packet the vanilla client cannot read, because the JDK produced it.
 *
 * <p><b>What this file must NOT do.</b> It must not return a different Deflater
 * than the one it replaced unless it is deliberately configured. An earlier
 * version of this file redirected the constructor to a fresh {@code new
 * Deflater()} with the same defaults, which is a no-op dressed as an
 * optimisation; it was deleted before it shipped. This one changes exactly one
 * argument and says so.
 */
// OUT OF THE CONFIG since run 50409369368 (2026-12-18), because the argument
// that put it back was falsified by measurement.
// ---------------------------------------------------------------
// It was re-added on 2026-12-15 with the reasoning recorded below: with
// PacketDeflateMixin out of the transformer, this file would be alone on
// NettyCompressionEncoder, and the class-level breakage that kept it out
// (MethodProbe: "could not read the class (MixinTransformerError)") was
// PacketDeflate's failed injection, not this file's.
//
// Run 50409369368 tested exactly that: PacketDeflateMixin removed from
// mixins.json, this file alone on the class, same Forge stack, 48 bots.
// The result: joined 0 of 48, peak_held 0, and the SAME
// MixinTransformerError on NettyCompressionEncoder in the hook line.
// "Alone on the class" did not make the transform succeed, so the
// argument is dead. What is left open is which injection misses:
// `func_179299_a` with `@At(NEW Deflater)` was argued from the mappings
// (line 7246 names the method and says it reallocates the compressor),
// but mappings name methods, not instructions -- no probe in this tree
// has printed the bytecode of `func_179299_a` and shown a
// `new Deflater` in it. The earlier `<init>(I)V` target was measured and
// missed ("@Redirect ctor invocation was not found"); this one was
// reasoned. Reasoned is the weaker claim, and run 50409369368 is what
// the weaker claim cost: a valid A/B arm that could not log in.
//
// WHAT PUTS IT BACK, ASKED AND ANSWERED (run 50417438319, 2026-12-18):
// javap on the jar the server actually launches. The register asked for a
// `new Deflater` visible inside `func_179299_a(I)V`; the bytecode says the
// opposite -- that method is `aload_0; iload_1; putfield; return`, a
// threshold setter, and the class's ONE `new Deflater` sits in
// `NettyCompressionEncoder(int)`. The register's literal condition failed,
// which is exactly why the mixin's redirect failed: 0 targets, and run
// 50409369368 joined 0/48 with the class poisoned. The measurement the
// condition was a proxy for -- find the real site, stop guessing -- now has
// an answer, so the injection moves to the constructor's RETURN and sets
// the level on the object vanilla built (see onEncoderBuilt). The second
// half of the register still applies and is checked in the very next run:
// a non-zero "packet compression level: N Deflater(s) at level 1" at
// shutdown is the round-trip that keeps this file in the config.
//
// PROVEN IN THE VERY NEXT RUN (50419470652): joined 48/48 with the class
// readable and `handler$zcn000$oxi$levelOneTail` visible in the probe's
// method list, and the shutdown line reads "48 Deflater(s) at level 1,
// 0 left at the requested level" -- one per connection, none missed.
// The same javap dump also settled the old handler's fate: vanilla calls
// `new Deflater()` with NO arguments, so the previous (int, boolean)
// redirect could never have matched this jar in any method.
//
//
// WHAT IT CLAIMS, AND WHAT WOULD PROVE IT WRONG.
// It changes one constructor argument: level 6 -> level 1. The stream the JDK
// then produces is a level-1 zlib stream, which is what PacketFixer (CurseForge,
// server side) and Velocity's `compression-level` both do, and which every
// vanilla client reads because the JDK wrote it -- no byte here is Rust's.
// The failure mode to watch is not corruption, it is the counter:
//
//   packet compression level: 0 Deflater(s) at level 1, 0 left at ...
//
// A zero on BOTH numbers means neither branch ran and the redirect did not
// apply. `passthrough` is incremented by the same body, so that reading cannot
// be explained away -- it was added exactly because a previous version of this
// file said "the redirect IS applied" over a zero.
@Mixin(NettyCompressionEncoder.class)
public abstract class NetworkCompressMixin {

    /**
     * @param level the argument the vanilla code passed (6, the zlib default)
     * @return a Deflater at level 1 when this is a server-side compression
     *         stream; otherwise whatever the caller asked for
     */
    /**
     * TARGETS EVERY METHOD, BECAUSE THE ONE IT NAMED DOES NOT EXIST HERE.
     *
     * <p>The previous target was {@code func_244584_a_}, which a 1.16.5 mapping
     * file calls the packet cipher setup. CatServer ships its own patched
     * classes and that name is not among them: the redirect matched nothing, and
     * with {@code defaultRequire: 0} it matched nothing in silence. Meanwhile
     * {@code VoxelShapeSweepMixin} -- which names a method that does exist --
     * has been counting collisions on this same server all along.
     *
     * <p>{@code method = "*"} keeps the same redirect but applies it in every
     * method of the class, so whichever method constructs the Deflater is
     * covered. That is not a broad change to behaviour: the hook returns the
     * level the caller asked for unless it is a server-side compression stream,
     * and it catches every Throwable so a failure here can only ever reproduce
     * vanilla.
     */
    // THE CLASS WAS WRONG, AND `require` WAS ABSENT, SO IT FAILED LOUDLY.
    // -------------------------------------------------------------------
    // This redirected `new Deflater(...)` inside NetworkManager. NetworkManager
    // does not construct a Deflater: it holds the channel and installs
    // pipelines. The Deflater lives in NettyCompressionEncoder -- mappings
    // 7242, `nc net/minecraft/network/NettyCompressionEncoder`, methods
    // `a (I)V func_179299_a` (setThreshold, which builds it) and `encode`.
    //
    // So the redirect scanned 40 methods of the wrong class and found zero
    // `NEW Deflater` instructions, and `defaultRequire: 1` from the config
    // turned that into a hard injection failure on every boot:
    //
    //   Redirector oxi$levelOne(IZ)Ljava/util/zip/Deflater; in
    //   NetworkCompressMixin failed injection check, (0/1) succeeded.
    //   Scanned 40 target(s). Using refmap oxihybrid-core.refmap.json
    //
    // `require = 0` would have hidden it, and that is the opposite of what this
    // project wants: a hook that does not apply must be visible. So the fix is
    // the right class, and the card that reports `Deflater(s) at level 1` is
    // how a future move of this constructor shows up as a number.
    // THE CONSTRUCTOR DOES NOT BUILD THE DEFLATER. `setThreshold` DOES.
    // ---------------------------------------------------------------
    // With `method = "*"` Mixin reported:
    //
    //   @Redirect ctor invocation was not found in
    //   net/minecraft/network/NettyCompressionEncoder::<init>(I)V
    //
    // It had found the class and the constructor -- and no `new Deflater` in
    // it. The Deflater is built in `func_179299_a(I)V` (mappings line 7246),
    // the only method on the class that takes an argument -- a threshold
    // change reallocates the compressor, so that is where the redirect belongs.
    //
    // THE NAME HERE IS THE SRG ONE, `func_179299_a`, AND THAT IS DELIBERATE.
    // The mappings file maps obfuscated `a` to SRG `func_179299_a`; it does not
    // carry the readable name `setThreshold`, which lives in the MCP names file
    // that is not in this repository. Writing `setThreshold` here was a guess,
    // and the boot named it:
    //
    //   @Redirect annotation on oxi$levelOne could not find any targets
    //   matching 'setThreshold' in NettyCompressionEncoder
    //
    // When only one side of a mapping is in the tree, use that side.
    //
    // `require = 0` STAYS OFF ON PURPOSE. A target that moves must fail the
    // boot and name itself, which is exactly what happened twice today and is
    // the only reason either mistake was found.
    //
    // THE BYTECODE, NOT THE MAPPINGS, SETTLED IT (run 50417438319).
    // ------------------------------------------------------------
    // javap -c -p on forge-1.16.5-36.2.42-server.jar -- the exact jar RUNJAR
    // launches -- prints two facts this file's header had backwards:
    //
    //   new Deflater sites=1 in: public NettyCompressionEncoder(int);
    //   func_179299_a: aload_0; iload_1; putfield field_179301_c; return
    //
    // The constructor builds the only Deflater in the class; `func_179299_a`
    // is a four-instruction threshold setter that never reallocates anything.
    // That is why the redirect above poisoned the class with 0/48 joins
    // (run 50409369368): defaultRequire 1, zero targets, InjectionError.
    //
    // So the injection is now the constructor's RETURN, and the level is set
    // on the object vanilla already built. It needs no constructor-argument
    // descriptor -- the thing every previous version of this file guessed --
    // only the field the probe has verified twice. The counter in
    // CompressLevelHook still decides, at shutdown, whether this ran.
    @Shadow
    private Deflater field_179300_b;

    @Inject(method = "<init>(I)V", at = @At("RETURN"))
    private void oxi$levelOneTail(CallbackInfo ci) {
        try {
            CompressLevelHook.onEncoderBuilt(field_179300_b);
        } catch (Throwable t) {
            // The constructor already ran; vanilla's level is always correct.
        }
    }
}
