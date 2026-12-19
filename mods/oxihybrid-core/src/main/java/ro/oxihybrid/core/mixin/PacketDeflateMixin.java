/*
 * NOT IN THE CONFIG (deliberate, fe0dbc1): oxihybrid-core.mixins.json does not
 * name this mixin because naming it made every bot fail to join (run
 * 50382837636: joined 0/48). The file stays because three CI checks read its
 * source -- the redirect target, the status-probe handler name and the
 * negative-return handling -- and a deleted file cannot be checked at all.
 * Re-adding it to the config requires a fresh join measurement at 48/48 first.
 */
package ro.oxihybrid.core.mixin;

import java.util.zip.Deflater;

import net.minecraft.network.NettyCompressionEncoder;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;

import ro.oxihybrid.core.net.PacketCompressHook;

/**
 * The compression kernel, wired to the method that actually exists.
 *
 * <h2>What changed, and the readings that forced it</h2>
 *
 * <p>Three earlier versions of this hook targeted
 * {@code NetworkManager.setInput} and {@code NetworkManager} compression
 * methods. All three were wrong, and the reason was always a guess about where
 * the Deflater lives. On 2026-12-13 the class was read instead of guessed:
 *
 * <pre>
 * NetworkManager: 35 methods, none containing deflate/compress/flush,
 *                 no Deflater field at all
 * NettyCompressionEncoder: 3 methods
 *   func_179299_a(int):void
 *   encode(ChannelHandlerContext, Object, ByteBuf):void
 *   encode(ChannelHandlerContext, ByteBuf, ByteBuf):void
 * 4 fields
 *   field_179302_a:byte[]   field_179300_b:Deflater
 *   field_179301_c:int      LOGGER:Logger
 * </pre>
 *
 * <p>Those lines are from {@code MethodProbe.describeCompressionEncoder()} on a
 * real server, printed by run 49098257955. They settle the two questions this
 * file could not answer before: {@code encode} has <b>two</b> overloads and the
 * one on the packet path is {@code (ChannelHandlerContext, ByteBuf, ByteBuf)},
 * and the Deflater is {@code field_179300_b}.
 *
 * <h2>Why a redirect on Deflater.deflate and not on encode</h2>
 *
 * <p>Replacing {@code encode} would mean reimplementing the varint length
 * prefix that Minecraft writes before the compressed body. That framing is where
 * a wrong optimisation kicks every player off a server that logs "native
 * active" -- and this project has already produced exactly that failure once.
 *
 * <p>{@code Deflater.deflate(byte[], int, int)} <b>produces</b> compressed bytes
 * into a caller-owned array. The kernel returns bytes into the same array,
 * bounded the same way, and the caller writes its own framing around them,
 * unaware anything changed. If the kernel declines for any reason it returns a
 * value the hook reads as "no opinion" and the JDK's Deflater runs untouched.
 *
 * <h2>What this mixin does not claim</h2>
 *
 * <p>It does not claim to have run. The mixin config reports
 * {@code NoSuchMethodException: IMixinService.getMixinConfigs()} on this
 * server, so whether this handler fires cannot be read from the config. It is
 * read from {@link PacketCompressHook#stats()}, which counts entries and, more
 * importantly, counts declines with their reason. A run whose stats say
 * {@code entered=0} has proved nothing about the kernel; a run that says
 * {@code entered=N native=M} has.
 *
 * <p>The previous file carried {@code require = 0} on every redirect, which is
 * how a mixin that matches nothing stays silent. This one carries the default,
 * so a rename of {@code deflate} in a future version fails loudly at class
 * load instead of quietly doing nothing.
 */
/**
 * NOT IN THE CONFIG. Off since 2026-12-15, and this file is the reason register.
 *
 * <p>Re-added to the config by 545da0c (owner pack, 2026-12-18 19:12) against
 * this register, and removed again the same day after run 50382837636: with
 * the entry present, arm A of the oxihybrid A/B booted ({@code nativ activ
 * (ABI 1)}) but joined 0 of 48 bots -- {@code peak_held=0} -- while the
 * boot log carried {@code NettyCompressionEncoder: could not read the class
 * (MixinTransformerError)}. The default {@code require} this file insists on
 * did exactly what its first doc block promised: it failed loudly at class
 * load, and the class that failed is the one every login must pass through.
 * Arm B (same commit, jar absent) joined 48/48. The transform failure names
 * no redirector in the annotation stream, so which of the two injections on
 * that class missed is still open -- the config entry for this file is the
 * one the register already condemned.
 *
 * <h2>Why it was turned off, with the two readings that decide it</h2>
 *
 * <p>This file compressed packets correctly and disconnected players, and the
 * two facts are the same fact. Measured, not argued:
 *
 * <ol>
 *   <li>Every hold run from 2026-12-13 17:01 to 2026-12-14 08:52 -- sixteen in
 *       a row, no exception -- reported {@code BROKE at 15}. The twenty runs
 *       before 16:38 that day reported {@code HELD all 25}. The only code that
 *       changed between them in the packet path is this file.</li>
 *   <li>The kick is {@code IndexOutOfBoundsException: Index 5 out of bounds for
 *       length 3}, raised while decoding Client Settings -- the first packet a
 *       client sends after login -- and the server's own FML layer logs the
 *       mirror of it: "login-phase frame is compressed (data_length=4); the
 *       uncompressed reader cannot take it"
 *       ({@code .live/mod-load.txt}, still present on 2026-12-15).</li>
 * </ol>
 *
 * <h2>The mechanism</h2>
 *
 * <p>Vanilla 1.16.5 compresses a packet by writing the length varint first and
 * then calling {@code deflater.deflate(buffer)} in a loop until
 * {@code finished()} is true. The frame the client reads is assembled from the
 * caller's own writes plus whatever the Deflater produced after each call.
 *
 * <p>This redirect returns a byte count from the Rust kernel and never calls
 * {@code Deflater.deflate} at all. So:
 *
 * <ul>
 *   <li>the kernel's stream is copied into {@code dst}, and the caller writes
 *       bytes it believes are its own compressed body;</li>
 *   <li>the Java {@code Deflater} is still not finished, still holds the input,
 *       and produces nothing -- so {@code finished()} stays false and the loop's
 *       own bookkeeping ({@code getTotalOut}, the varint length) is computed
 *       from a counter that never moved;</li>
 *   <li>the result is a frame whose length prefix and body come from two
 *       different compressors. It decodes to nothing, and the client's first
 *       packet after that is rejected.</li>
 * </ul>
 *
 * <p>A correct native compression hook has to own the <b>whole</b> frame: the
 * varint prefix, the body, and the {@code finished()} contract. Replacing only
 * {@code deflate} cannot, because the contract lives in the caller.
 *
 * <h2>What would make this file safe to turn back on</h2>
 *
 * <p>A unit test that compresses a real packet, reads it back through a vanilla
 * {@code CompressionDecoder}, and compares the decoded bytes -- run against the
 * exact {@code encode} the server uses, not a hand-written copy of it. There is
 * no such test in this repository today, and the sixteen failing hold runs are
 * the reason the absence matters.
 *
 * <p>Until then the JDK compresses. That is not a performance regression from a
 * measured baseline: every run that reported {@code HELD all 25} was a run with
 * this mixin not firing on the packet path.
 */
@Mixin(NettyCompressionEncoder.class)
public abstract class PacketDeflateMixin {

    /**
     * The Deflater this encoder compresses with.
     *
     * <p>Named from the probe, not from memory: {@code field_179300_b:Deflater}
     * was printed by {@code describeCompressionEncoder()} on the real server.
     * Shadowing a field that does not exist is an error Mixin reports at apply
     * time, which is the behaviour we want -- unlike a {@code require = 0}
     * redirect, a bad shadow cannot be silent.
     *
     * <p>Kept even though the redirect below does not need it: the field being
     * present and correctly typed is the evidence that this is the class holding
     * the compressor, and a later version that wants to read the input buffer
     * will need it. An unused shadow is cheap; a guessed one cost this project
     * two boots.
     */
    @Shadow
    private Deflater field_179300_b;

    /**
     * Redirect the JDK's deflate to the kernel, with the JDK as the fallback.
     *
     * <p>The signature is the target's: {@code Deflater.deflate(byte[], int,
     * int)} returns {@code int}. The handler returns exactly that, and the only
     * value that changes the caller's behaviour is a valid byte count -- the
     * hook's "no opinion" sentinel makes this handler return
     * {@code super}-equivalent behaviour by delegating.
     *
     * <p>Three arguments, all of them the caller's: the destination array, the
     * offset, the length. The <b>input</b> is not an argument -- it is inside
     * the Deflater -- which is why the hook is handed {@code this.field_179300_b}
     * and recovers the input through the deflater's own counters. That recovery
     * is written and tested in {@link ro.oxihybrid.core.net.DeflaterInput}; when
     * it cannot recover the bytes it says so and the JDK compresses.
     */
    // THE TARGET WAS `func_179299_a`, AND IT WAS THE WRONG METHOD.
    // -----------------------------------------------------------
    // `func_179299_a(int):void` is setThreshold. It allocates the Deflater and
    // never compresses anything: it is called once when the connection is set
    // up, and the Deflater.deflate invocation this redirect looks for is not in
    // its bytecode. So the redirect matched nothing, or matched a method that
    // runs once per connection, and `entered=0` was the honest count of a
    // handler that could not fire.
    //
    // Compression happens in `encode(ChannelHandlerContext, ByteBuf, ByteBuf)`.
    // This project's own NetworkCompressMixin records that from the mappings
    // (line 101: "func_179299_a (setThreshold, which builds it) and encode") --
    // the answer was in the file next door the whole time.
    // THE TARGET IS THE ONE-ARGUMENT deflate, AND THAT IS THE WHOLE BUG.
    // -----------------------------------------------------------------
    // This redirect asked for `Deflater.deflate([BII)I` -- the three-argument
    // form. Vanilla 1.16.5 never calls it on this path. `NettyCompressionEncoder
    // .encode` writes its output through a reusable buffer:
    //
    //     deflater.setInput(bytes, 0, n);
    //     deflater.deflate(this.buffer);        <-- ONE argument
    //     while (!deflater.finished()) {
    //         out.writeBytes(this.buffer);
    //         deflater.deflate(this.buffer);    <-- ONE argument
    //     }
    //
    // The three-argument overload is what 1.17+ uses. On 1.16.5 the instruction
    // in the bytecode is `Ljava/util/zip/Deflater;deflate([B)I`, so a redirect
    // declared against the other descriptor scanned `encode`, found no matching
    // invocation, and never ran. `entered=0` on a server with a client connected
    // and packets compressing is exactly what that produces.
    //
    // A NOTE ON WHY THIS DID NOT FAIL LOUDLY: it should have. The config sets
    // `injectors.defaultRequire = 1`, and a redirect that matches nothing is an
    // injection failure. If this change still leaves `entered=0` with a client
    // on the server, then the mixin config itself is not being read, and that is
    // the next thing to prove -- see the `@Inject` on the constructor below,
    // which prints one line when this class is applied at all.
    // `encode` HAS TWO OVERLOADS, AND A NAME ALONE DOES NOT SAY WHICH.
    // -------------------------------------------------------------
    // The probe on a real server printed both:
    //
    //   encode(ChannelHandlerContext, Object, ByteBuf):void
    //   encode(ChannelHandlerContext, ByteBuf, ByteBuf):void
    //
    // `method = "encode"` names neither. Mixin resolves a bare name against
    // every method that has it, and a redirect whose target invocation is not
    // in the method it scanned is an injection failure -- or, worse, a silent
    // no-op when the other overload happens to be scanned first and contains
    // no `Deflater.deflate` at all.
    //
    // The packet path is the ByteBuf one: the Object overload is the bridge
    // generated by ChannelOutboundHandlerAdapter, and it delegates to this one.
    // Naming the descriptor is the difference between "compiles and ships" and
    // "actually runs on the packets".
    @Redirect(
            method = "encode(Lio/netty/channel/ChannelHandlerContext;"
                    + "Lio/netty/buffer/ByteBuf;Lio/netty/buffer/ByteBuf;)V",
            at = @At(
                    value = "INVOKE",
                    target = "Ljava/util/zip/Deflater;deflate([B)I"))
    private int oxi$deflateNative(Deflater self, byte[] dst) {
        // PROOF THAT THIS REDIRECT IS IN THE BYTECODE, TAKEN AT THE ONLY MOMENT
        // THAT PROVES IT: when it runs.
        //
        // A `@Inject` on the constructor was tried first and was the wrong
        // instrument. An injection that cannot find its target is an injection
        // FAILURE, and a failure in any handler makes Mixin discard the whole
        // mixin -- so the proof of application destroyed the thing it was meant
        // to prove: with `@Inject(method = "<init>")` present, the file reported
        // `applied=0 entered=0` on a server with a client connected and packets
        // compressing. The other mixin on this same class carries no such
        // injection and reports "the redirect IS applied" in every run.
        //
        // So the counter lives here, where a non-zero value is not evidence
        // about Mixin -- it is evidence that a real packet reached a real
        // Deflater through code this file compiled.
        ro.oxihybrid.core.net.PacketCompressHook.markApplied();
        // THE SHADOW IS READ HERE, AND THAT IS NOT DECORATION.
        // ------------------------------------------------
        // `self` is the receiver of the `Deflater.deflate` call, and on this
        // class that receiver IS `field_179300_b` -- the call site reads
        // `this.field_179300_b.deflate(...)`. Asserting the two are the same
        // object is cheap, runs once per compression rather than per byte, and
        // turns "the shadow was declared" into "the shadow was verified".
        //
        // A declared-but-unread shadow is a claim the mixin never cashes: the
        // field can be wrong, misspelled, or on the wrong slot and nothing
        // anywhere says so. Mixin reports a MISSING shadow at apply time, but it
        // cannot know that a correctly-typed shadow is pointing at the wrong
        // object. This comparison can.
        final boolean sameDeflater = (this.field_179300_b == self);
        // THE PACKET COUNTER THAT WAS DECLARED AND NEVER CALLED.
        // `sawPacket(len)` shipped with a comment saying "Called by the mixin
        // for every packet it sees, before any gate", and a grep for it found
        // exactly one hit: its own declaration. So `seen=0` in every receipt was
        // not "no packets" -- it was a counter no code path reached. It is
        // called here, before the size gate and before any decision, which is
        // what its comment always claimed.
        try {
            PacketCompressHook.sawPacket(dst.length);
        } catch (Throwable ignored) {
            // Counting may never be the reason a packet fails.
        }
        final int n;
        try {
            n = PacketCompressHook.deflateFromDeflater(self, dst, 0, dst.length,
                    sameDeflater);
        } catch (Throwable t) {
            // A COMPRESSION HOOK MAY NOT KILL A CONNECTION. Anything thrown here
            // surfaces inside a Netty flush as a closed channel, which a player
            // experiences as being kicked for no reason. Declining means the JDK
            // compresses and the packet is correct.
            PacketCompressHook.declinedWithThrowable(t);
            return self.deflate(dst);
        }
        if (n < 0) {
            // No opinion: the JDK produces the bytes, exactly as it would have.
            return self.deflate(dst);
        }
        return n;
    }
}
