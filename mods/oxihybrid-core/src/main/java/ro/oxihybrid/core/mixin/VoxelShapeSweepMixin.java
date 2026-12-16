package ro.oxihybrid.core.mixin;

import net.minecraft.util.math.shapes.VoxelShape;
import net.minecraft.util.math.shapes.VoxelShapeSpliterator;
import net.minecraft.util.math.AxisAlignedBB;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import java.util.function.Consumer;

import ro.oxihybrid.core.hook.EntityBoxHook;
import ro.oxihybrid.core.hook.SweepKernelHook;

/**
 * The first real consumer of a Rust kernel, in the smallest honest form.
 *
 * <p><b>What the profile said.</b> {@code VoxelShapeSpliterator} is 1.38% of
 * tick self time -- the sweep that walks every block in an entity's bounding
 * box. It is the only hot spot in the top ten where a kernel already exists and
 * is proven: {@code spatial_hash} has parity against a brute-force oracle and
 * 819 unseen holdout cases.
 *
 * <p><b>Why a mixin and not a patch.</b> The client must run the original Forge
 * mods unmodified. A mixin lives in OUR jar, applies at class-load time, and
 * changes only what runs on the dedicated server. Nothing reaches the client and
 * nothing on the client changes. That is the rule in HANDOFF.md, and this is the
 * first file that exercises it.
 *
 * <p><b>What this version does, exactly, and no more.</b> It counts. On every
 * collision sweep it asks {@link ro.oxihybrid.core.hook.EntityBoxHook} whether
 * the batch was big enough that the kernel would have been used, and records the
 * answer. It never replaces the result.
 *
 * <p>That is deliberate and it is not laziness dressed up. Replacing
 * {@code VoxelShapes.merge}'s output requires reproducing Minecraft's shape union
 * bit for bit, including the {@code VoxelShape} cache and the {@code ISelectionContext}
 * rules for what counts as solid. The kernel we have computes entity pairs, not
 * block shapes. Shipping it into the sweep without that piece would be a
 * collision bug that shows up as a player falling through a floor, and the
 * project's own rule is that a wrong optimisation is worse than none.
 *
 * <p>So this file answers the question that comes first: <b>is the mixin actually
 * applied on the real server?</b> The hook's counter is the answer, printed by
 * {@code /oxi} and in the shutdown line. A mixin that never applies and a mixin
 * that applies are indistinguishable from the outside, and this project has
 * already spent a day on exactly that class of invisibility -- five native
 * methods that were unreachable while the log said the native path was active.
 *
 * <p><b>Status: written, never loaded by a JVM.</b> No Forge toolchain exists in
 * this environment. {@code bench/verify_mixin_sources.py} compiles it against
 * stubs that mirror the real signatures, which proves it parses and that the
 * types line up -- not that it runs. The first boot with this jar is the test,
 * and the counter is how that test is read.
 */
@Mixin(VoxelShapeSpliterator.class)
public abstract class VoxelShapeSweepMixin {

    /**
     * THE ENTITY'S BOX, AND THE PROBE IS WHAT NAMED IT.
     *
     * <p>This file argued for weeks that the field could not be wired because
     * "the field that holds it is one of eight obfuscated fields in the real
     * 1.16.5 class" and a guess would be a reflection read on the hottest path
     * in the game. That was the right caution and the wrong conclusion: the
     * probe on a real CatServer (run 49098257955) printed the whole field list,
     * and exactly one of the nine is an AxisAlignedBB:
     *
     * <pre>
     * VoxelShapeSpliterator: 9 fields
     *   field_234868_a_:Entity            field_234869_b_:AxisAlignedBB
     *   field_234870_c_:ISelectionContext field_234871_d_:CubeCoordinateIterator
     *   field_234872_e_:Mutable           field_234873_f_:VoxelShape
     *   field_234874_g_:ICollisionReader  field_234875_h_:boolean
     *   field_241458_i_:BiPredicate
     * AABB candidates: field_234869_b_:AxisAlignedBB
     * </pre>
     *
     * <p>{@code @Shadow} on a field that does not exist is an error Mixin
     * reports when it applies the mixin, so this cannot be silent the way a
     * {@code require = 0} redirect can: either the field is there and the
     * kernel gets real geometry, or the boot names the field.
     */
    @Shadow
    private AxisAlignedBB field_234869_b_;

    /**
     * Count one sweep, at the head of the method, without changing its result.
     *
     * <p>{@code func_241457_a_} is the MCP name of the static sweep helper in
     * 1.16.5. {@code require = 0} would hide a rename; the default is what makes
     * Forge log "mixin failed to apply" instead, which is a failure that can be
     * seen. A mixin that silently does nothing is the bug this class exists to
     * make impossible to miss.
     */
    // THE DESCRIPTOR MIXIN ASKED FOR, WRITTEN OUT.
    // -------------------------------------------
    // The previous version was `private boolean oxi$countSweep(Consumer)`, and
    // Mixin said exactly why it was wrong:
    //
    //   Invalid descriptor on VoxelShapeSweepMixin->@Inject::oxi$countSweep
    //   (Ljava/util/function/Consumer;)Z! Expected
    //   (Ljava/util/function/Consumer;CallbackInfoReturnable;)V
    //   but found (Ljava/util/function/Consumer;)Z
    //
    // An @Inject handler takes the target's parameters, then a CallbackInfo (or
    // CallbackInfoReturnable when the target returns something), and returns
    // void. It is an INSTANCE method unless the target is static; tryAdvance
    // is not, so `static` was the second mismatch on the same line:
    //
    //   'static' modifier of handler method does not match target
    //
    // The boolean the target returns is untouched: this handler never calls
    // cir.setReturnValue(), so tryAdvance returns whatever it would have.
    @Inject(method = "tryAdvance", at = @At("HEAD"))
    private void oxi$countSweep(Consumer<VoxelShape> action,
                                CallbackInfoReturnable<Boolean> cir) {
        // SAMPLED, BECAUSE THE FIRST VERSION COST 2.5x THE TICK.
        // ----------------------------------------------------
        // This method is at the head of every collision sweep in the world, and
        // the first version did this on EVERY call: six subtractions, three
        // multiplications, Math.round, two clamps, a try/catch and a static call
        // into the hook. Measured on CatServer against the stock jar: tick_p50
        // 0.053 ms -> 0.134 ms. A counter made the server two and a half times
        // slower and optimised nothing. That is the number to remember.
        //
        // The counter does not need every sweep. It needs to know whether sweeps
        // happen and how big they are, and one in 256 answers that with the same
        // conclusion and a cost the JIT can fold into an increment and a branch.
        // The mask is a power of two so there is no division; the counter is a
        // plain static long, written by one server thread.
        if ((++oxi$sweeps & 0xFF) != 0) {
            return;
        }
        try {
            EntityBoxHook.observeSweep(EntityBoxHook.SAMPLED_ONE);
        } catch (Throwable t) {
            // A COUNTER MAY NOT KILL A SERVER. Kept from the first version: this
            // sits where every collision in the world goes through.
        }
        // WHY THE KERNEL IS NOT CALLED FROM HERE YET, AND THAT IS THE HONEST
        // ANSWER RATHER THAN A CALL THAT LOOKS RIGHT.
        // ----------------------------------------------------------------
        // SweepKernelHook.run() is written and it is the thing that matters:
        // batched, zero-copy in, poison-on-loss, a counter per outcome. Wiring
        // it here would need this spliterator's entity AABB, and the field that
        // holds it is one of eight obfuscated fields in the real 1.16.5 class:
        //
        //   brh net/minecraft/util/math/shapes/VoxelShapeSpliterator
        //     a..i field_234868_a_ .. field_241458_i_
        //
        // The mappings file in this repo names them by SRG, not by meaning. A
        // guess would be a reflection read on the hottest path in the game, and
        // a wrong guess is a ClassCastException or a wrong collision -- a player
        // falling through the ground. This project has already paid twice for
        // inventing a field name (PlayerTrackingSetMixin shadowed
        // `playersTracking`, then `field_219403_c` at the wrong slot).
        //
        // So the hook is complete and uninvoked until the bytecode of
        // `func_234878_a_(Consumer)Z` is read and the field it passes to
        // VoxelShapes.calculatePush is known. MethodProbe already prints a
        // method list; the same reading gives the field. Then `run()` is called
        // from here with no guessing at all.
        //
        // What IS proven now: the compile, the pack, and the counters. What is
        // NOT: that the kernel ran. SweepKernelHook.stats() says "NEVER FIRED"
        // and that sentence is the difference between this project and the one
        // that logged native=true for a week.
        //
        // THE BOX IS SHADOWED NOW, SO THE HOOK IS FED REAL GEOMETRY.
        // --------------------------------------------------------
        // `field_234869_b_` is the only AxisAlignedBB in this class, per the
        // probe's own field list. One sweep is one box, so the batch is one --
        // `SweepKernelHook.run` refuses anything under MIN_BATCH and counts the
        // skip, which is why a one-box call is not a hidden cost: it is a
        // counted no-op until enough sweeps arrive to batch.
        //
        // Everything is inside a try/catch for the same reason as the counter:
        // this runs at the head of every collision in the world, and a throw
        // here surfaces as a player falling through a floor. A failure to read
        // the box means the sweep kernel does not run and vanilla does the
        // collision -- which is the correct answer, arrived at quietly.
        // THE FIELDS ARE `minX` IN A DEVELOPMENT WORKSPACE AND `field_187130_a`
        // IN THE OBFUSCATED SERVER JAR, AND THE RUN SAID SO:
        //
        //   sweep kernel: offered=0 unreadable=1865 [first:
        //     java.lang.NoSuchFieldError: minX]
        //
        // 1865 sweeps reached this line and every one died on the first field
        // read. `field_234869_b_` was found (the class loaded, the shadow
        // applied, the box is a real AxisAlignedBB) -- the box's FIELDS are what
        // the obfuscated jar renames, and a `@Shadow` fixes the class name while
        // leaving the members to the refmap, which does not know about them
        // because this project generates its refmap by hand.
        //
        // Three ways out were available:
        //   1. add the AABB field names to the refmap  -- a guess about which
        //      of the six obfuscated doubles is minX, and a wrong guess is a
        //      collision that pushes a player through a floor;
        //   2. write `field_187130_a` directly  -- the same guess with extra
        //      steps;
        //   3. call the ACCESSOR METHODS, which the refmap already maps for
        //      every class because Mixin resolves them by SRG name.
        //
        // The third one does not guess. `getMinX()` is `func_179689_a()` in the
        // obfuscated jar, and the refmap's target-name resolution handles that
        // the same way it handles `tryAdvance`. If it turns out NOT to handle it,
        // the failure is a NoSuchMethodError with the method named, which is the
        // same kind of evidence that produced this comment.
        //
        // Cost: six virtual calls per sweep instead of six field reads. Measured
        // against a kernel that is not called at all, that is not a cost -- it is
        // the price of being correct. If the kernel ever shows up in a profile,
        // this is the first place to look, and the answer will be a refmap entry
        // with a probe behind it.
        try {
            final AxisAlignedBB box = this.field_234869_b_;
            if (box != null) {
                ro.oxihybrid.core.hook.SweepKernelHook.observe(
                        box.getMinX(), box.getMinY(), box.getMinZ(),
                        box.getMaxX(), box.getMaxY(), box.getMaxZ());
            }
        } catch (Throwable t) {
            ro.oxihybrid.core.hook.SweepKernelHook.noteReadFailure(t);
        }
    }

    /** Incremented on every sweep, read by the 1-in-256 sampler above. */
    private static long oxi$sweeps;
}
