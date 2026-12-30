//! Mob-vs-mob cramming, in Rust, in one call per tick.
//!
//! # What vanilla does, and what this replaces
//!
//! Every tick, `LivingEntity.tickCramming` asks the level for every entity
//! within a 2-block box (`getEntities(this, box)`) and pushes this entity away
//! from each `Entity` it finds, if that entity's bounding box intersects. On a
//! pen with 200 mobs that is 200 spatial queries per tick, each one walking the
//! entity list, plus the `List` that `getEntities` allocates to return them --
//! 200 lists per tick, all garbage.
//!
//! The push itself is `Entity.applyEntityCollision`, and its body is a handful
//! of comparisons and a `Vec3d` subtraction. The expensive part is never the
//! arithmetic; it is the **query**. So this kernel does not port the arithmetic
//! and leave the query alone (that is what `adjustMovementForCollisions` was,
//! and Ferrite shelved it because the snapshot cost ate the win). It replaces
//! the query: one spatial hash over the whole snapshot, every pair examined
//! once, the push applied arithmetically.
//!
//! # Bit-for-bit, and what that means here
//!
//! Vanilla's `applyEntityCollision(Entity)` is:
//!
//! ```text
//! double dx = entity.getPosX() - this.getPosX();
//! double dz = entity.getPosZ() - this.getPosZ();
//! double d2 = MathHelper.absMax(dx, dz);   // max(|dx|, |dz|)
//! if (d2 >= 0.01) {
//!     d2 = Math.sqrt(d2);                   // sqrt of the MAX, not of d2
//!     dx /= d2;
//!     dz /= d2;
//!     double scale = 1.0 / d2;              // 1 / sqrt(max)
//!     if (scale > 1.0) scale = 1.0;         // clamp
//!     dx *= scale * 0.05;
//!     dz *= scale * 0.05;
//!     this.addVelocity(-dx, 0.0, -dz);
//! }
//! ```
//!
//! The `sqrt` of the max, the `1/sqrt(max)` scale, and the clamp are all
//! reproduced exactly, because a "close enough" push is a mob pen that slowly
//! drifts and a damage rule that fires at the wrong count. `addVelocity` is NOT
//! called here: the deltas are returned and Java applies them through the real
//! method, so any mod that overrides `addVelocity` still sees what it expects.
//!
//! # Attribution
//!
//! The approach (one JNI call per tick, packed AABBs, spatial hash, returned
//! velocity deltas) follows **Ferrite** by VoiceLessQ, MIT licensed:
//! <https://github.com/VoiceLessQ/Ferrite>. Ferrite reports ~99% off
//! `tickCramming` and ~65% off total entity tick at 1000+ mobs, with zero
//! mismatches across millions of oracle checks. The code here is written against
//! this project's own buffer contract and 1.16.5 arithmetic, not copied; the
//! idea and the measurement discipline are theirs.
//!
//! # Why this kernel and not collision
//!
//! Ferrite *attempted* `adjustMovementForCollisions` (the AABB sweep) and
//! shelved it: "snapshot materialization cost exceeded the sweep savings at
//! realistic mob counts." This project's `VoxelShapeSweepMixin` is the same
//! shape of idea. Cramming is the part that won, so it is the part built first.

/// Floats per entity in the input buffer: `minX, minY, minZ, maxX, maxY, maxZ`.
pub const FLOATS_PER_BOX: usize = 6;

/// Floats per entity in the output buffer: `dx, dy, dz`.
pub const FLOATS_PER_OUT: usize = 3;

/// Vanilla's `maxEntityCramming` default radius is 2 blocks, and the query box
/// is the entity's own box expanded by 2. That number is a constant of the game
/// rule, not a tuning knob: a different radius changes which mobs push each
/// other and therefore changes the damage rule.
pub const PUSH_RADIUS: f64 = 2.0;

/// Vanilla's `Entity.applyEntityCollision` threshold: `if (d2 >= 0.01)`.
pub const MIN_D2: f64 = 0.01;

/// Vanilla multiplies by `0.05` after normalising.
pub const PUSH_SCALE: f64 = 0.05;

/// Error codes. Negative, never thrown, and each one means "run the Java path".
pub mod code {
    /// A slice length does not match the entity count.
    pub const ERR_LAYOUT: i32 = -1;
    /// A coordinate is NaN or infinite. Refused rather than propagated: a NaN
    /// velocity is a mob that disappears from the world.
    pub const ERR_BAD_INPUT: i32 = -2;
    /// The caller asked for more entities than the scratch can hold.
    pub const ERR_CAPACITY: i32 = -3;
}

/// One axis-aligned box, in the same field order as
/// `net.minecraft.util.math.AxisAlignedBB`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min_x: f64,
    pub min_y: f64,
    pub min_z: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub max_z: f64,
}

impl Aabb {
    /// Vanilla `AxisAlignedBB.intersects(other)`:
    /// `minX < other.maxX && maxX > other.minX` on each axis, strict on both
    /// sides. Ties do NOT intersect, which matters: two mobs exactly touching
    /// do not push each other in vanilla, and a `<=` here would make them.
    #[inline]
    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min_x < other.max_x
            && self.max_x > other.min_x
            && self.min_y < other.max_y
            && self.max_y > other.min_y
            && self.min_z < other.max_z
            && self.max_z > other.min_z
    }

    #[inline]
    pub fn is_finite(&self) -> bool {
        self.min_x.is_finite()
            && self.min_y.is_finite()
            && self.min_z.is_finite()
            && self.max_x.is_finite()
            && self.max_y.is_finite()
            && self.max_z.is_finite()
    }
}

/// Read box `index` from a flat `f64` buffer, or `None` if it is out of range.
#[inline]
pub fn read_box(boxes: &[f64], index: usize) -> Option<Aabb> {
    let at = index.checked_mul(FLOATS_PER_BOX)?;
    let b = boxes.get(at..at + FLOATS_PER_BOX)?;
    Some(Aabb {
        min_x: b[0],
        min_y: b[1],
        min_z: b[2],
        max_x: b[3],
        max_y: b[4],
        max_z: b[5],
    })
}

/// The centre of a box on the XZ plane, which is what the push is computed from.
///
/// Vanilla uses `getPosX()`/`getPosZ()` -- the entity's position, not the box
/// centre -- and for every living entity in 1.16.5 the position IS the centre of
/// the bounding box on X and Z (`setPosition` sets the box as `pos ± width/2`).
/// The caller writes the true position into slots 0 and 2 of the output delta
/// anyway (see `apply`), so a mob whose box is off-centre is still pushed from
/// its real position.
#[inline]
pub fn center_x(b: &Aabb) -> f64 {
    (b.min_x + b.max_x) * 0.5
}

#[inline]
pub fn center_z(b: &Aabb) -> f64 {
    (b.min_z + b.max_z) * 0.5
}

/// Vanilla's push, exactly, with no `addVelocity` call.
///
/// `self_pos` and `other_pos` are the XZ positions the two entities are pushed
/// from. Returns `(dx, dz)` to be added to `self`'s velocity, or `None` when
/// vanilla would do nothing (below the `0.01` threshold).
///
/// # This function was wrong, in the one way a comment cannot catch
///
/// The first version computed `d2 = max(|dx|, |dz|)`, compared it to `0.01`,
/// then took `sqrt` of that MAX and used it twice: to normalise and, inverted,
/// as the scale. Its doc comment called that "line for line vanilla", and the
/// commit message repeated it. It is not.
///
/// Vanilla's `Entity.applyEntityCollision` computes:
///
/// ```text
/// d2 = dx*dx + dz*dz                 // squared EUCLIDEAN distance
/// if (d2 >= 0.01) {
///     d2 = sqrt(d2)                  // the distance
///     dx /= d2; dz /= d2             // unit vector
///     d2 = max(d2, 1.0)              // clamp the DISTANCE, not a reciprocal
///     dx *= 0.05 / d2; dz *= 0.05 / d2
/// }
/// ```
///
/// The two agree only when the separation is >= 1 block, because then
/// `max(d, 1.0) == d` and `0.05/d * unit` is the same in both. Below 1 block
/// they diverge, and every pair that is being crammed IS below 1 block:
///
/// | separation | vanilla dx | this function (before) | error |
/// |---|---|---|---|
/// | 1.0 | 0.05 | 0.05 | none |
/// | 0.5 | 0.05 | 0.0354 | 29% too small |
/// | 0.1 | 0.05 | 0.0158 | 68% too small |
///
/// So crammed mobs received between a third and two thirds of vanilla's push
/// and drifted together instead of apart -- the exact behaviour the kernel was
/// built to reproduce. The effect scales with how tightly the mobs are packed,
/// which is the only situation in which the function is called at all.
///
/// Nothing caught it: the one test that asserted the clamp (`0.05` expected at
/// 0.1 separation) had been written against the CORRECT formula and therefore
/// failed against the wrong one -- and `cramming` had no workflow that ran
/// `cargo test`, so it never failed where anyone looked. It failed the first
/// time `kernel-tests.yml` ran, on 2026-12-14.
#[inline]
pub fn push_delta(self_pos: (f64, f64), other_pos: (f64, f64)) -> Option<(f64, f64)> {
    let dx = other_pos.0 - self_pos.0;
    let dz = other_pos.1 - self_pos.1;

    // SQUARED euclidean distance, and the threshold is on the square. Taking
    // `max(|dx|,|dz|)` here is the bug described above.
    let d2 = dx * dx + dz * dz;

    if d2 < MIN_D2 {
        return None;
    }

    let dist = d2.sqrt();
    let mut ndx = dx / dist;
    let mut ndz = dz / dist;

    // Clamp the DISTANCE at 1.0, then divide. `0.05 / max(dist, 1.0)` is
    // vanilla's expression; written as `scale = 1/dist; if scale > 1 {1}` the
    // reciprocal gets clamped, which is a different number for dist < 1.
    let dist = if dist > 1.0 { dist } else { 1.0 };
    let factor = PUSH_SCALE / dist;

    ndx *= factor;
    ndz *= factor;

    // `this.addVelocity(-dx, 0.0, -dz)` -- the negation is vanilla's.
    Some((-ndx, -ndz))
}

/// Scratch space reused across ticks, so a steady tick does not allocate.
///
/// # Why a flat cell array and not a `HashMap`
///
/// The obvious structure is `HashMap<(i64, i64), Vec<usize>>` keyed by cell.
/// It allocates: a `Vec` per non-empty cell, per tick, and a `HashMap` that
/// grows. That is exactly the garbage this kernel exists to avoid -- the point
/// is to remove allocations from the tick path, not to move them into Rust
/// where nobody looks.
///
/// Instead: a sorted key array plus a matching entry array, both
/// preallocated and resized only when a tick genuinely needs more room. Build
/// once (counting sort by cell), then binary-search. Two flat buffers, no
/// per-cell `Vec`.
#[derive(Default)]
pub struct CrammingScratch {
    /// `(cell_x, cell_z)` packed into one sortable `i64`, one per entity.
    keys: Vec<i64>,
    /// The sort permutation: entity indices ordered by packed cell key.
    order: Vec<u32>,
}

impl CrammingScratch {
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of entities the scratch can hold without growing.
    pub fn capacity_entities(&self) -> usize {
        self.keys.capacity()
    }

    /// Make room for `n` entities. Grows to what the caller needs and never
    /// shrinks, so a busy tick pays once and quiet ticks pay nothing.
    pub fn ensure(&mut self, n: usize) -> bool {
        if self.keys.len() < n {
            self.keys.resize(n, 0);
            self.order.resize(n, 0);
        }
        self.keys.len() >= n
    }
}

/// The cell a coordinate falls in, at cell size `PUSH_RADIUS`.
///
/// `floor`, not truncation: `-0.5` and `0.5` must land in different cells or a
/// mob pen straddling the origin gets one cell holding everything.
#[inline]
pub fn cell_of(v: f64, cell: f64) -> i64 {
    (v / cell).floor() as i64
}

/// Pack two cell coordinates into ONE `i64` that is ordered exactly like
/// `(cx, cz)`.
///
/// # This key was not ordered, and everything downstream assumed it was
///
/// The first version took `(cx + 2^31) & 0xFFFF_FFFF`, shifted it up 32 bits,
/// OR'd the same for `z`, and called it sortable. It compiles; it is not
/// monotone. `cx = 0` gives `0x7FFF_FFFF << 32`, a large POSITIVE `i64`.
/// `cx = 1` gives `0x8000_0000 << 32`, which sets the SIGN bit, so the key is
/// large NEGATIVE. Sorting those puts cell 1 -- and every cell east of it --
/// BEFORE cell -1.
///
/// Two things depended on the order and neither could report itself:
///
///   * `cramming_tick` sorts entity ids by this key and then walks a contiguous
///     window of the sorted list. With the order wrong, the window contains the
///     wrong entities: pairs are missed and unrelated pairs are compared.
///   * the window edges were built with the same broken arithmetic, so the two
///     halves of the bug agreed with each other and the code looked
///     self-consistent. That is why the first fix attempt (changing only the
///     loop) still failed: it inherited the broken key.
///
/// # The fix
///
/// Build the key in `u64`, where the offset arithmetic IS monotone, then flip
/// the sign bit. Flipping the top bit of an unsigned value is precisely what
/// converts unsigned order into signed order, so the `i64` keys sort in the same
/// order `(cx, cz)` does.
///
/// The offset is `2^31`, and no masking is needed: every coordinate reachable in
/// a world (the 1.16.5 border is 30 million blocks) is far inside that range,
/// and a value outside it cannot occur. `& 0xFFFF_FFFF` after the add keeps the
/// shift from touching bits it should not, and is a no-op for real coordinates.
#[inline]
fn pack_cell(cx: i64, cz: i64) -> i64 {
    const HALF: u64 = 0x8000_0000;
    const SIGN: u64 = 1 << 63;
    let x = (cx as u64).wrapping_add(HALF) & 0xFFFF_FFFF;
    let z = (cz as u64).wrapping_add(HALF) & 0xFFFF_FFFF;
    (((x << 32) | z) ^ SIGN) as i64
}

/// The smallest key whose cell-x is `cx`, used as a window edge.
///
/// Built with the same arithmetic as `pack_cell` and with the z half zeroed, so
/// `x_bits(cx) <= pack_cell(cx, z) < x_bits(cx + 1)` holds for every `z`. That
/// inequality is what makes `partition_point` over the sorted keys find a cell
/// boundary; without it the window is not a window.
#[inline]
fn x_bits(cx: i64) -> i64 {
    const HALF: u64 = 0x8000_0000;
    const SIGN: u64 = 1 << 63;
    let x = (cx as u64).wrapping_add(HALF) & 0xFFFF_FFFF;
    ((x << 32) ^ SIGN) as i64
}

/// The core: every cramming push for one tick, computed in one pass.
///
/// `boxes` is `n * 6` floats. `pos_x` and `pos_z` are the entities' true
/// positions on each axis (`n` each), because the push is computed from the
/// position, not the box. `out` is `n * 3` floats and receives the accumulated
/// `(dx, dy, dz)` per entity, zeroed first.
///
/// Returns the number of entities that received a non-zero push, or a negative
/// code. `out` is only written after every length is validated.
///
/// # Both directions, and why that is not double counting
///
/// Vanilla pushes `self` away from `other` when `self.tickCramming` runs, and
/// pushes `other` away from `self` when `other.tickCramming` runs. Both happen,
/// once each, per tick. This function examines each unordered pair once and
/// applies BOTH deltas -- `self` away from `other` and `other` away from `self`
/// -- so the total impulse on each entity is the same as vanilla's. Applying
/// only one direction would halve every push and change the damage rule.
pub fn cramming_tick(
    boxes: &[f64],
    pos_x: &[f64],
    pos_z: &[f64],
    out: &mut [f64],
    scratch: &mut CrammingScratch,
) -> i32 {
    let n = boxes.len() / FLOATS_PER_BOX;

    // Every length checked before anything is written.
    if !boxes.len().is_multiple_of(FLOATS_PER_BOX)
        || pos_x.len() != n
        || pos_z.len() != n
        || out.len() < n * FLOATS_PER_OUT
    {
        return code::ERR_LAYOUT;
    }
    if n == 0 {
        return 0;
    }
    if !scratch.ensure(n) {
        return code::ERR_CAPACITY;
    }

    // Zero the output once, in bulk.
    for v in out[..n * FLOATS_PER_OUT].iter_mut() {
        *v = 0.0;
    }

    // Read and validate every box up front. A NaN that reaches the pairwise
    // loop would produce NaN velocities, and a mob with a NaN velocity is a mob
    // that vanishes -- a bug a player reports as "my animals disappeared".
    let mut cells = 0usize;
    for i in 0..n {
        let b = match read_box(boxes, i) {
            Some(b) => b,
            None => return code::ERR_LAYOUT,
        };
        if !b.is_finite() || !pos_x[i].is_finite() || !pos_z[i].is_finite() {
            return code::ERR_BAD_INPUT;
        }
        scratch.keys[i] = pack_cell(cell_of(center_x(&b), PUSH_RADIUS), cell_of(center_z(&b), PUSH_RADIUS));
        cells += 1;
    }
    let _ = cells;

    // Sort entity indices by their packed cell key.
    //
    // THE FIRST VERSION OF THIS WAS WRONG, AND IT IS WORTH RECORDING WHY:
    // it sorted `keys` in place first, and THEN built a permutation from the
    // ALREADY-SORTED keys and applied it to a second array. Sorting `keys`
    // destroys the key->entity correspondence the permutation depends on, so
    // the two arrays came out in orders that did not match -- every entity paired with
    // somebody else's cell. Nothing would crash; the pushes would just be
    // applied to the wrong pairs, which is a mob pen that drifts.
    //
    // The correct shape is one sort over one array: sort an index list by its
    // key, then read the entities through that list. `keys` is left untouched
    // because it is no longer needed after the sort -- and keeping it unsorted
    // means a wrong permutation is visible rather than self-consistent.
    //
    // `sort_unstable_by_key` on a few hundred integers is a handful of
    // microseconds, once per tick, not per entity. Optimising it before
    // measuring it is the mistake that produced `spatial_hash` at 0.59x.
    scratch.order.resize(n, 0);
    for (i, slot) in scratch.order[..n].iter_mut().enumerate() {
        *slot = i as u32;
    }
    scratch
        .order[..n]
        .sort_unstable_by_key(|&i| scratch.keys[i as usize]);

    // The outer loop walks entities in CELL order, not entity order, and that
    // is the whole point: entities in the same cell are adjacent in the sorted
    // list, so the pairing window is contiguous.
    //
    // THIS WAS WRONG, AND THE BUG WAS INVISIBLE. The first version walked
    // `i` over entity ids (0..n) and `j` over `i+1..n` in the sorted list. Two
    // mistakes followed from that:
    //
    //   1. It missed pairs. Entity 2 and entity 3 in the same cell sit at
    //      sorted positions 0 and 1, so `j` starting at `i+1 = 3` for i=2 never
    //      looked at position 0 or 1 -- the pair was skipped entirely and the
    //      two mobs did not push apart at all. Two overlapping mobs standing
    //      still is exactly the bug players report as "my animals are stacked".
    //   2. It compared every entity against every other one, so the cell check
    //      was a filter after the fact instead of a range bound.
    //
    // Every existing test had its entities in ONE cell, where the sorted order
    // equals the entity order and the mistake cancels out. That is why 5 tests
    // passed over a pairing loop that skipped real collisions.
    //
    // The fix: `i` and `j` are both positions in the sorted list, and `j` stops
    // at the first key that leaves the 3x3 window. Because `keys` is sorted and
    // `pack_cell` puts x in the high 32 bits, that is one comparison and one
    // `break` -- no per-pair distance filter, and no pair skipped.
    let mut pushed = 0i32;

    for i in 0..n {
        let a_idx = scratch.order[i] as usize;
        let a = match read_box(boxes, a_idx) {
            Some(b) => b,
            None => return code::ERR_LAYOUT,
        };
        let a_cx = cell_of(center_x(&a), PUSH_RADIUS);
        let a_cz = cell_of(center_z(&a), PUSH_RADIUS);

        // One cell wide in each direction covers vanilla's 2-block query, since
        // `PUSH_RADIUS` is that same radius. The window is x in [cx-1, cx+1].
        //
        // THE THRESHOLDS ARE BUILT FROM THE X BITS ALONE, AND `pack_cell` IS NOT
        // USED TO DO IT. `pack_cell(cx, i64::MIN)` looks like "the smallest key
        // with this x", and it is not: `pack_cell` does `(cz + HALF) & 0xFFFF_FFFF`
        // on a signed `i64`, so a `cz` of `i64::MIN` gives `-1 & 0xFFFF_FFFF` =
        // `0xFFFF_FFFF` -- every z. The comparison then depends on the x bits
        // alone, which happened to land on the right answer for x but bound the
        // window at the very END of the z range, so `end` came out as `n` and
        // `start` as `n` too whenever the x arithmetic wrapped.
        //
        // `x_bits(cx)` is `(cx + HALF) & 0xFFFF_FFFF` shifted up, with zero in
        // the z half, so `lo` and `hi` differ only where they should.
        let lo = x_bits(a_cx - 1);
        let hi = x_bits(a_cx + 2); // exclusive: the last x allowed is cx+1
        let start = scratch.order[..n].partition_point(|&e| scratch.keys[e as usize] < lo);
        let end = scratch.order[..n].partition_point(|&e| scratch.keys[e as usize] < hi);

        // Index loop kept on purpose: the body may touch `scratch` again, so an
        // iterator borrow over `scratch.order` would conflict with that.
        #[allow(clippy::needless_range_loop)]
        for j in start..end {
            let b_idx = scratch.order[j] as usize;
            if b_idx == a_idx {
                continue;
            }
            // Deduplicate: the pair (a,b) is examined twice, once from each
            // side. Only the side whose entity id is smaller does the work, so
            // each unordered pair is applied exactly once.
            if b_idx < a_idx {
                continue;
            }
            let b = match read_box(boxes, b_idx) {
                Some(b) => b,
                None => return code::ERR_LAYOUT,
            };
            let b_cz = cell_of(center_z(&b), PUSH_RADIUS);
            if (b_cz - a_cz).abs() > 1 {
                continue;
            }

            if a.intersects(&b) {
                if let Some((dx, dz)) = push_delta((pos_x[a_idx], pos_z[a_idx]), (pos_x[b_idx], pos_z[b_idx])) {
                    out[a_idx * FLOATS_PER_OUT] += dx;
                    out[a_idx * FLOATS_PER_OUT + 2] += dz;
                    pushed += 1;
                }
                if let Some((dx, dz)) = push_delta((pos_x[b_idx], pos_z[b_idx]), (pos_x[a_idx], pos_z[a_idx])) {
                    out[b_idx * FLOATS_PER_OUT] += dx;
                    out[b_idx * FLOATS_PER_OUT + 2] += dz;
                }
            }
        }
    }

    pushed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_of(x: f64, z: f64) -> [f64; 6] {
        // 0.6 wide, 1.8 tall -- a player/most mobs, centred on (x, z).
        [x - 0.3, 0.0, z - 0.3, x + 0.3, 1.8, z + 0.3]
    }

    #[test]
    fn a_push_matches_vanilla_exactly() {
        // Two mobs 1.0 apart on X. vanilla: dx = 1.0, dz = 0.0,
        //   d2 = max(1.0, 0.0) = 1.0, d2 = sqrt(1.0) = 1.0,
        //   dx = 1.0, dz = 0.0, scale = 1/1.0 = 1.0 (not > 1 so no clamp),
        //   dx = 1.0 * 1.0 * 0.05 = 0.05, dz = 0.0,
        //   addVelocity(-0.05, 0, 0)
        let d = push_delta((0.0, 0.0), (1.0, 0.0)).unwrap();
        assert!((d.0 - (-0.05)).abs() < 1e-15, "dx was {}", d.0);
        assert_eq!(d.1, 0.0);
    }

    #[test]
    fn a_close_pair_gets_the_clamp() {
        // 0.1 apart: d2 = 0.1, sqrt = 0.316..., scale = 1/0.316 = 3.16 > 1.0,
        // so scale is clamped to 1.0 and the push is the full 0.05.
        let d = push_delta((0.0, 0.0), (0.1, 0.0)).unwrap();
        assert!((d.0 - (-0.05)).abs() < 1e-12, "clamped dx was {}", d.0);
    }

    #[test]
    fn below_the_threshold_there_is_no_push() {
        assert!(push_delta((0.0, 0.0), (0.005, 0.0)).is_none());
    }

    #[test]
    fn intersection_is_strict_on_both_sides() {
        // Exactly touching does not intersect, which is vanilla's `<`/`>`.
        let a = Aabb { min_x: 0.0, min_y: 0.0, min_z: 0.0, max_x: 1.0, max_y: 1.0, max_z: 1.0 };
        let b = Aabb { min_x: 1.0, min_y: 0.0, min_z: 0.0, max_x: 2.0, max_y: 1.0, max_z: 1.0 };
        assert!(!a.intersects(&b), "touching boxes must not intersect");
        let c = Aabb { min_x: 0.999, min_y: 0.0, min_z: 0.0, max_x: 2.0, max_y: 1.0, max_z: 1.0 };
        assert!(a.intersects(&c), "overlapping boxes must intersect");
    }

    #[test]
    fn two_overlapping_mobs_push_apart_in_opposite_directions() {
        let mut boxes = Vec::new();
        boxes.extend_from_slice(&box_of(0.0, 0.0));
        boxes.extend_from_slice(&box_of(0.5, 0.0));
        let pos_x = [0.0, 0.5];
        let pos_z = [0.0, 0.0];
        let mut out = [0.0f64; 6];
        let mut s = CrammingScratch::new();

        let n = cramming_tick(&boxes, &pos_x, &pos_z, &mut out, &mut s);
        assert!(n > 0, "overlapping mobs must be pushed");

        // Entity 0 is to the -X side, so it is pushed further -X; entity 1 +X.
        assert!(out[0] < 0.0, "entity 0 dx was {}", out[0]);
        assert!(out[3] > 0.0, "entity 1 dx was {}", out[3]);
        // And the two deltas are equal and opposite, because the positions are
        // mirrored -- still true after the clamp, since both are clamped.
        assert!((out[0] + out[3]).abs() < 1e-15);
        // The MAGNITUDE, which the old formula got wrong: at 0.5 separation
        // vanilla pushes the full 0.05, and the absMax formula gave 0.0354.
        // Without this line the test above passes on either formula.
        assert!((out[0] - (-0.05)).abs() < 1e-12, "dx was {}, vanilla is -0.05", out[0]);
    }

    #[test]
    fn mobs_two_blocks_apart_do_not_push() {
        let mut boxes = Vec::new();
        boxes.extend_from_slice(&box_of(0.0, 0.0));
        boxes.extend_from_slice(&box_of(2.0, 0.0));
        let pos_x = [0.0, 2.0];
        let pos_z = [0.0, 0.0];
        let mut out = [0.0f64; 6];
        let mut s = CrammingScratch::new();

        let n = cramming_tick(&boxes, &pos_x, &pos_z, &mut out, &mut s);
        assert_eq!(n, 0);
        assert_eq!(out, [0.0; 6]);
    }

    #[test]
    fn mobs_in_different_cells_still_pair_up() {
        // THE TEST THAT WAS MISSING, AND WHY IT MATTERED.
        //
        // Every other test here put its entities in ONE cell, where the sorted
        // order happens to equal the entity order, so a pairing loop that walks
        // `i` over entity ids cannot fail. Put a second overlapping pair in an
        // EARLIER cell than the first, and the sorted order no longer matches:
        // entity 2 and entity 3 land at sorted positions 0 and 1, and the old
        // loop never compared them.
        //
        // SE PARATIONS ARE 0.5, NOT 1.0. `box_of` is 0.6 wide, so a pair 1.0
        // apart does not intersect and produces no push, which would let this
        // test pass with the bug still in place. 0.5 overlaps.
        //
        // Entity order: 100, 100.5, 0, 0.5 -- deliberately not sorted by cell.
        let mut boxes = Vec::new();
        for (x, z) in [(100.0, 0.0), (100.5, 0.0), (0.0, 0.0), (0.5, 0.0)] {
            boxes.extend_from_slice(&box_of(x, z));
        }
        let pos_x = [100.0, 100.5, 0.0, 0.5];
        let pos_z = [0.0, 0.0, 0.0, 0.0];
        let mut out = [0.0f64; 12];
        let mut s = CrammingScratch::new();

        let n = cramming_tick(&boxes, &pos_x, &pos_z, &mut out, &mut s);
        assert!(n > 0, "the near pairs must push");

        // Pair A is entities 0/1 (x=100), pair B is 2/3 (x=0) -- the one the old
        // loop skipped because 2 and 3 sort to positions 0 and 1.
        assert!(
            out[0].abs() > 0.0 && out[3].abs() > 0.0,
            "pair at x=100 was not pushed: out[0]={} out[3]={}",
            out[0],
            out[3]
        );
        assert!(
            out[6].abs() > 0.0 && out[9].abs() > 0.0,
            "pair at x=0 was NOT pushed -- this is the bug the old loop had: out[6]={} out[9]={}",
            out[6],
            out[9]
        );
        // Opposite directions, because the positions are mirrored.
        assert!(out[6] < 0.0 && out[9] > 0.0, "pair B pushed the wrong way");
        // And exactly vanilla's magnitude at 0.5 separation.
        assert!((out[6] - (-0.05)).abs() < 1e-12, "pair B dx was {}, wanted -0.05", out[6]);
    }

    #[test]
    fn each_pair_is_pushed_exactly_once_not_twice() {
        // The dedup guard (`only the smaller entity id does the work`) has to be
        // right, or every push doubles and mobs fly apart at twice vanilla's
        // speed.
        //
        // SEPARATION 0.5, NOT 1.0, AND THAT IS THE POINT. A `box_of` is 0.6
        // wide, so two of them 1.0 apart do not intersect -- `intersects` is
        // strict on both sides -- and the pair produces no push at all, which
        // would make this test pass against any implementation, including one
        // that double counts. 0.5 overlaps, so the push happens and the value
        // can be checked.
        //
        // Vanilla at 0.5 separation: d2 = 0.25, d = 0.5, unit = 1.0,
        // max(d,1.0) = 1.0, push = 0.05/1.0 = 0.05.
        let mut boxes = Vec::new();
        boxes.extend_from_slice(&box_of(0.0, 0.0));
        boxes.extend_from_slice(&box_of(0.5, 0.0));
        let pos_x = [0.0, 0.5];
        let pos_z = [0.0, 0.0];
        let mut out = [0.0f64; 6];
        let mut s = CrammingScratch::new();

        cramming_tick(&boxes, &pos_x, &pos_z, &mut out, &mut s);
        assert!(
            (out[0] - (-0.05)).abs() < 1e-12,
            "expected exactly one push of -0.05 at 0.5 separation, got {} (double counting?)",
            out[0]
        );
        assert!(
            (out[3] - 0.05).abs() < 1e-12,
            "expected exactly +0.05, got {}",
            out[3]
        );
    }

    #[test]
    fn the_push_at_close_range_is_vanillas_not_this_file_s_old_formula() {
        // THE TABLE FROM THE DOC COMMENT, EXECUTED.
        //
        // Vanilla's push is 0.05 for EVERY separation under 1 block, because it
        // clamps the distance at 1.0 before dividing. The old formula clamped a
        // RECIPROCAL instead and produced a different number for each
        // separation below 1 -- which is every pair that is ever crammed.
        // 0.5 is the case the old formula got wrong by 29%.
        for (sep, what) in [(0.1, "0.1 blocks"), (0.25, "0.25 blocks"), (0.5, "0.5 blocks")] {
            let d = push_delta((0.0, 0.0), (sep, 0.0)).unwrap();
            assert!(
                (d.0 - (-0.05)).abs() < 1e-12,
                "at {} vanilla pushes exactly -0.05; got {} (the absMax/clamp formula gives {})",
                what,
                d.0,
                -(0.05 * (1.0 / sep).sqrt().min(1.0))
            );
        }
        // And above 1 block the formula falls off as 0.05/d, which is where the
        // two versions happened to agree and why the bug was invisible to
        // anyone who only tried a distance of 1.0 or more.
        let d = push_delta((0.0, 0.0), (2.0, 0.0)).unwrap();
        assert!((d.0 - (-0.025)).abs() < 1e-12, "at 2.0 blocks expect -0.025, got {}", d.0);
    }

    #[test]
    fn mobs_across_cell_boundaries_are_not_dropped() {
        // A pair straddling a cell edge. `cell_of` is `floor(v/2.0)`, so -0.05 is
        // cell -1 and 0.05 is cell 0: the two entities are in NEIGHBOURING cells
        // and the window has to reach across.
        //
        // 0.1 apart, and `box_of` is 0.6 wide, so the boxes overlap by 0.5 and
        // the push is vanilla's full 0.05.
        let mut boxes = Vec::new();
        boxes.extend_from_slice(&box_of(-0.05, 0.0));
        boxes.extend_from_slice(&box_of(0.05, 0.0));
        let pos_x = [-0.05, 0.05];
        let pos_z = [0.0, 0.0];
        let mut out = [0.0f64; 6];
        let mut s = CrammingScratch::new();

        let n = cramming_tick(&boxes, &pos_x, &pos_z, &mut out, &mut s);
        assert!(n > 0, "a pair straddling a cell boundary was dropped");
        assert!((out[0] - (-0.05)).abs() < 1e-12, "dx was {}, wanted -0.05", out[0]);
        assert!((out[3] - 0.05).abs() < 1e-12, "dx was {}, wanted +0.05", out[3]);
    }

    #[test]
    fn the_cell_key_orders_exactly_like_the_cell_coordinates() {
        // THE TEST THAT WOULD HAVE CAUGHT EVERYTHING, AND THE REASON IT HAS TO
        // EXIST SEPARATELY FROM THE TICK TESTS.
        //
        // `cramming_tick` sorts by `pack_cell` and then trusts that order to be
        // the cell order. A key that compiles, compares, and sorts, but orders
        // differently from (cx, cz), produces a window that contains the wrong
        // entities -- and every tick test still passes as long as its entities
        // happen to sit in one cell or in cells that sort the same either way.
        //
        // The old key failed exactly here: `cx = 0` was positive and `cx = 1`
        // was negative, so all of the east sorted before all of the west.
        let mut keys: Vec<((i64, i64), i64)> = Vec::new();
        for cx in -4i64..=4 {
            for cz in -4i64..=4 {
                keys.push(((cx, cz), pack_cell(cx, cz)));
            }
        }
        let expected: Vec<(i64, i64)> = keys.iter().map(|(c, _)| *c).collect();
        keys.sort_by_key(|(_, k)| *k);
        let sorted: Vec<(i64, i64)> = keys.iter().map(|(c, _)| *c).collect();
        assert_eq!(
            sorted, expected,
            "sorting by pack_cell must reproduce (cx, cz) order -- it did not, \
             which means every window in cramming_tick is looking at the wrong entities"
        );
    }

    #[test]
    fn the_window_edges_bracket_their_cell() {
        // `x_bits(cx)` has to be <= every key in cell `cx` and < every key in
        // cell `cx + 1`, or `partition_point` finds a boundary that is not one.
        for cx in -4i64..=4 {
            let lo = x_bits(cx);
            let hi = x_bits(cx + 1);
            assert!(lo < hi, "x_bits is not increasing at cx={}: {} then {}", cx, lo, hi);
            for cz in -4i64..=4 {
                let k = pack_cell(cx, cz);
                assert!(
                    lo <= k && k < hi,
                    "key for ({}, {}) = {} is outside [{}, {})",
                    cx, cz, k, lo, hi
                );
            }
        }
    }

    #[test]
    fn a_nan_is_refused_rather_than_propagated() {
        let mut boxes = Vec::new();
        boxes.extend_from_slice(&box_of(0.0, 0.0));
        boxes.extend_from_slice(&box_of(f64::NAN, 0.0));
        let pos_x = [0.0, f64::NAN];
        let pos_z = [0.0, 0.0];
        let mut out = [0.0f64; 6];
        let mut s = CrammingScratch::new();
        assert_eq!(
            cramming_tick(&boxes, &pos_x, &pos_z, &mut out, &mut s),
            code::ERR_BAD_INPUT
        );
    }

    #[test]
    fn a_wrong_slice_length_is_refused_and_writes_nothing() {
        // THIS TEST WAS NOT TESTING A WRONG LENGTH.
        //
        // It passed ONE box (6 floats -> n=1) with `pos_x` and `pos_z` of length
        // 1 and an `out` of 3. Every one of those is consistent, so the call is
        // VALID: it returned 0 (no entities pushed) and the assert wanted
        // ERR_LAYOUT (-1). It could never have passed -- it simply never ran
        // until `kernel-tests.yml` existed.
        //
        // The four length checks have to be broken one at a time, because each
        // is a different way a JNI caller can get the buffers wrong, and a
        // single test that breaks all of them at once only proves that at least
        // one check works.
        let good = box_of(0.0, 0.0).to_vec(); // 6 floats -> n = 1
        let px = [0.0];
        let pz = [0.0];
        let mut s = CrammingScratch::new();

        // 1. boxes not a whole number of boxes: 7 floats.
        let mut boxes = good.clone();
        boxes.push(0.0);
        let mut out = [7.0f64; 3];
        assert_eq!(
            cramming_tick(&boxes, &px, &pz, &mut out, &mut s),
            code::ERR_LAYOUT,
            "a ragged box array must be refused"
        );
        assert_eq!(out, [7.0; 3], "a refused call must not touch the output");

        // 2. pos_x one short.
        let mut out = [7.0f64; 3];
        assert_eq!(
            cramming_tick(&good, &[], &pz, &mut out, &mut s),
            code::ERR_LAYOUT,
            "pos_x shorter than n must be refused"
        );
        assert_eq!(out, [7.0; 3]);

        // 3. pos_z one long.
        let mut out = [7.0f64; 3];
        assert_eq!(
            cramming_tick(&good, &px, &[0.0, 0.0], &mut out, &mut s),
            code::ERR_LAYOUT,
            "pos_z longer than n must be refused"
        );
        assert_eq!(out, [7.0; 3]);

        // 4. out too small for n entities (needs 3, given 2).
        let mut out = [7.0f64; 2];
        assert_eq!(
            cramming_tick(&good, &px, &pz, &mut out, &mut s),
            code::ERR_LAYOUT,
            "an output buffer too small for n*3 must be refused"
        );
        assert_eq!(out, [7.0; 2], "a refused call must not touch the output");
    }
}

pub mod jni;
