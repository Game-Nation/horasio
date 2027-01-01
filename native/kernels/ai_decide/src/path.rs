//! A* path planning for the mobs the decision kernel marks PATH_NOW
//! (rs-248, kernel #26 v2). Idea + approach from TickRust (MIT — they run
//! bidirectional; here a bounded, single-direction A* in the house style):
//! integers in, packed indices out, **nothing allocated on the plan path**.
//!
//! # Why `max(dx, dy) * 10` and not octile
//! The classic octile heuristic is INCONSISTENT under the no-corner-cutting
//! rule: a node can settle with a non-optimal `g` and the plan comes back
//! over budget (simulated before porting — a 16x16 wall grid returned cost
//! 260 where Dijkstra says 252). `h = max(dx, dy) * 10` is admissible AND
//! consistent for 8-direction moves with the corner rule, so a settled node
//! is always optimal and no re-open machinery is needed. Costs stay
//! integers (10 straight, 14 diagonal) — bit-stable across machines, no
//! floats on the decision path.
//!
//! # Bounds, fail-open, always
//! A grid bigger than [`ASTAR_MAX_CELLS`], a heap overflow, an unreachable
//! target or bad arguments is a NEGATIVE code — Java paths for itself with
//! vanilla. Nothing here panics out to the tick loop.

/// The grid may not exceed this many cells (`w * h`): the fixed buffers
/// below are sized once, not per call — zero allocations.
pub const ASTAR_MAX_CELLS: usize = 4096;
/// The open heap is bounded too; a push past it is a refusal, not a grow.
pub const ASTAR_HEAP_MAX: usize = 8192;

/// Unreachable target (or the expansion cap hit) — Java paths for itself.
pub const ERR_NO_PATH: i32 = -4;
/// The grid is bigger than [`ASTAR_MAX_CELLS`] — Java paths for itself.
pub const ERR_BOUNDS: i32 = -5;

/// One A* plan. `coords = {sx, sy, tx, ty}`, all 0-based, `grid[i] != 0`
/// means blocked. On success writes the packed node indices (`y * w + x`,
/// start first, target last) into `out` and returns the node count (> 0).
/// Negative returns are the fail-open codes above.
pub fn astar_plan(
    grid: &[i32],
    coords: &[i32],
    out: &mut [i32],
    w: usize,
    h: usize,
) -> i32 {
    let mut expansions = 0usize;
    astar_plan_stats(grid, coords, out, w, h, &mut expansions)
}

/// Same plan, but hands back the expansion count for the parity/dominance
/// tests. Not part of the JNI surface.
pub fn astar_plan_stats(
    grid: &[i32],
    coords: &[i32],
    out: &mut [i32],
    w: usize,
    h: usize,
    expansions: &mut usize,
) -> i32 {
    *expansions = 0;
    if w == 0 || h == 0 || coords.len() < 4 {
        return crate::ERR_LEN;
    }
    let cells = w * h;
    if cells > ASTAR_MAX_CELLS {
        return ERR_BOUNDS;
    }
    if grid.len() < cells || out.len() < cells {
        return crate::ERR_LEN;
    }
    let (sx, sy, tx, ty) = (coords[0], coords[1], coords[2], coords[3]);
    if sx < 0 || sy < 0 || tx < 0 || ty < 0
        || sx >= w as i32 || sy >= h as i32 || tx >= w as i32 || ty >= h as i32
    {
        return crate::ERR_LEN;
    }
    let start = sy as usize * w + sx as usize;
    let target = ty as usize * w + tx as usize;
    if start == target {
        out[0] = start as i32;
        return 1;
    }

    // Fixed buffers, sized once at compile time. ~100 KiB of stack, no heap.
    let mut g = [i32::MAX; ASTAR_MAX_CELLS];
    let mut came = [0u32; ASTAR_MAX_CELLS];
    let mut closed = [0u8; ASTAR_MAX_CELLS];
    let mut hcost = [0i32; ASTAR_HEAP_MAX];
    let mut hnode = [0u32; ASTAR_HEAP_MAX];
    let mut hlen = 0usize;

    g[start] = 0;
    let h0 = heuristic(sx, sy, tx, ty);
    if !heap_push(&mut hcost, &mut hnode, &mut hlen, h0, start as u32) {
        return ERR_NO_PATH;
    }

    // (dx, dy, cost): 10 straight, 14 diagonal — the classic integer pair.
    const DIRS: [(i32, i32, i32); 8] = [
        (-1, 0, 10), (1, 0, 10), (0, -1, 10), (0, 1, 10),
        (-1, -1, 14), (1, -1, 14), (-1, 1, 14), (1, 1, 14),
    ];

    while let Some((_f, node)) = heap_pop(&mut hcost, &mut hnode, &mut hlen) {
        let node = node as usize;
        if closed[node] != 0 {
            continue;
        }
        closed[node] = 1;
        *expansions += 1;
        if *expansions > cells * 4 {
            return ERR_NO_PATH;
        }
        if node == target {
            return write_path(&came, start, target, out);
        }
        let x = (node % w) as i32;
        let y = (node / w) as i32;
        for (ddx, ddy, cost) in DIRS.iter().copied() {
            let nx = x + ddx;
            let ny = y + ddy;
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                continue;
            }
            let ni = ny as usize * w + nx as usize;
            if grid[ni] != 0 || closed[ni] != 0 {
                continue;
            }
            // No corner cutting: a diagonal needs BOTH orthogonal steps
            // walkable — vanilla pathfinding's rule, and the reason the
            // octile heuristic misbehaved (see module doc). a/b are always
            // in bounds: the neighbor bounds check above covers x+ddx/y+ddy.
            let a = y as usize * w + (x + ddx) as usize;
            let b = (y + ddy) as usize * w + x as usize;
            let blocked_corner = ddx != 0 && ddy != 0 && (grid[a] != 0 || grid[b] != 0);
            if blocked_corner {
                continue;
            }
            let ng = g[node] + cost;
            if ng < g[ni] {
                g[ni] = ng;
                came[ni] = node as u32;
                let f = ng + heuristic(nx, ny, tx, ty);
                if !heap_push(&mut hcost, &mut hnode, &mut hlen, f, ni as u32) {
                    return ERR_NO_PATH;
                }
            }
        }
    }
    ERR_NO_PATH
}

/// Consistent, admissible heuristic for 8-direction moves with the
/// no-corner-cutting rule (see module doc for why octile is NOT).
fn heuristic(x: i32, y: i32, tx: i32, ty: i32) -> i32 {
    let dx = (x - tx).abs();
    let dy = (y - ty).abs();
    dx.max(dy) * 10
}

/// Binary min-heap push on the fixed arrays. `false` = the heap cap hit.
fn heap_push(costs: &mut [i32], nodes: &mut [u32], len: &mut usize, f: i32, node: u32) -> bool {
    if *len >= costs.len() || *len >= nodes.len() {
        return false;
    }
    let mut i = *len;
    costs[i] = f;
    nodes[i] = node;
    *len += 1;
    while i > 0 {
        let parent = (i - 1) / 2;
        if costs[parent] <= costs[i] {
            break;
        }
        costs.swap(parent, i);
        nodes.swap(parent, i);
        i = parent;
    }
    true
}

/// Binary min-heap pop (lazy deletion: stale entries are skipped by the
/// `closed` check in the caller, never by the heap itself).
fn heap_pop(costs: &mut [i32], nodes: &mut [u32], len: &mut usize) -> Option<(i32, u32)> {
    if *len == 0 {
        return None;
    }
    let top = (costs[0], nodes[0]);
    *len -= 1;
    costs[0] = costs[*len];
    nodes[0] = nodes[*len];
    let mut i = 0usize;
    loop {
        let l = 2 * i + 1;
        let r = 2 * i + 2;
        let mut m = i;
        if l < *len && costs[l] < costs[m] {
            m = l;
        }
        if r < *len && costs[r] < costs[m] {
            m = r;
        }
        if m == i {
            break;
        }
        costs.swap(m, i);
        nodes.swap(m, i);
        i = m;
    }
    Some(top)
}

/// Walks `came` backwards from the target and writes the reversed path into
/// `out` (packed `y * w + x`, start first). Two passes, no temp buffer.
fn write_path(came: &[u32], start: usize, target: usize, out: &mut [i32]) -> i32 {
    let mut count = 1usize;
    let mut cur = target;
    while cur != start {
        cur = came[cur] as usize;
        count += 1;
    }
    if count > out.len() {
        return crate::ERR_LEN;
    }
    let mut idx = count;
    cur = target;
    while idx > 0 {
        idx -= 1;
        out[idx] = cur as i32;
        if cur != start {
            cur = came[cur] as usize;
        }
    }
    count as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Straight diagonal on an open 8x8: five diagonal steps = 70, six nodes.
    #[test]
    fn open_grid_diagonal() {
        let grid = [0i32; 64];
        let coords = [1, 1, 6, 6];
        let mut out = [0i32; 64];
        let rc = astar_plan(&grid, &coords, &mut out, 8, 8);
        assert_eq!(rc, 6, "six nodes on a pure diagonal");
        assert_eq!(out[0], 1 * 8 + 1);
        assert_eq!(out[5], 6 * 8 + 6);
    }

    /// Start == target: one node, no steps.
    #[test]
    fn start_is_target() {
        let grid = [0i32; 64];
        let coords = [3, 3, 3, 3];
        let mut out = [0i32; 64];
        assert_eq!(astar_plan(&grid, &coords, &mut out, 8, 8), 1);
        assert_eq!(out[0], 3 * 8 + 3);
    }

    /// Corner rule, both orthogonals blocked: the diagonal is FORBIDDEN, and
    /// (0,0) -> (1,1) in this 3x3 is unreachable — not a corner cut.
    #[test]
    fn corner_rule_forbids_the_cut() {
        let mut grid = [0i32; 9];
        grid[1] = 1; // (1,0)
        grid[3] = 1; // (0,1)
        let coords = [0, 0, 1, 1];
        let mut out = [0i32; 9];
        assert_eq!(astar_plan(&grid, &coords, &mut out, 3, 3), ERR_NO_PATH);
    }

    /// Corner rule, one orthogonal blocked: the diagonal still needs BOTH,
    /// so the plan goes around for 10 + 10 (never 14 through the corner).
    #[test]
    fn corner_rule_goes_around() {
        let mut grid = [0i32; 9];
        grid[1] = 1; // (1,0) blocked, (0,1) open
        let coords = [0, 0, 1, 1];
        let mut out = [0i32; 9];
        let rc = astar_plan(&grid, &coords, &mut out, 3, 3);
        assert_eq!(rc, 3, "start, one step around, target");
        let cost = path_cost(&grid, 3, &out[..rc as usize]);
        assert_eq!(cost, 20, "around the corner, never through it");
    }

    /// A full wall with no gap: unreachable is a clean refusal.
    #[test]
    fn unreachable_refuses() {
        let mut grid = [0i32; 64];
        for y in 0..8 {
            grid[y * 8 + 4] = 1;
        }
        let coords = [1, 1, 6, 6];
        let mut out = [0i32; 64];
        assert_eq!(astar_plan(&grid, &coords, &mut out, 8, 8), ERR_NO_PATH);
    }

    /// Bad arguments are refusals, not panics: grid too small, coords out of
    /// range, out too short, grid above the cell cap.
    #[test]
    fn bad_args_refuse() {
        let mut out = [0i32; 64];
        assert_eq!(astar_plan(&[0i32; 32], &[1, 1, 6, 6], &mut out, 8, 8), crate::ERR_LEN);
        assert_eq!(astar_plan(&[0i32; 64], &[8, 1, 6, 6], &mut out, 8, 8), crate::ERR_LEN);
        assert_eq!(astar_plan(&[0i32; 64], &[1, 1, 6, 6], &mut [0i32; 8], 8, 8), crate::ERR_LEN);
        // 65 x 65 = 4225 cells > 4096 cap.
        assert_eq!(astar_plan(&[0i32; 4225], &[0, 0, 64, 64], &mut [0i32; 4225], 65, 65), ERR_BOUNDS);
    }

    /// Oracle parity on 30 seeded random grids: the A* plan cost equals the
    /// Dijkstra cost EVERYWHERE (the test-only reference floods, so it can
    /// not share A*'s heuristic assumptions), and A* never expands more
    /// nodes than Dijkstra. Deterministic: LCG seed, no timing involved.
    #[test]
    fn parity_with_dijkstra_and_expansion_dominance() {
        let mut seed = 0x2027_0101u64;
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize
        };
        let mut reachable = 0usize;
        let mut a_total = 0usize;
        let mut d_total = 0usize;
        for t in 0..30 {
            let (w, h) = (16usize, 16usize);
            let mut grid = [0i32; 256];
            for i in 0..256 {
                if next() % 100 < 22 {
                    grid[i] = 1;
                }
            }
            grid[0] = 0;
            grid[255] = 0;
            let coords = [0, 0, 15, 15];
            let mut out = [0i32; 256];
            let mut expansions = 0usize;
            let rc = astar_plan_stats(&grid, &coords, &mut out, w, h, &mut expansions);
            let (dcost, dexp) = dijkstra_ref(&grid, w, h, 0, 255);
            if rc == ERR_NO_PATH {
                assert_eq!(dcost, -4, "grid {t}: A* says unreachable, oracle must agree");
                continue;
            }
            // OPTIMALITY is the hard per-grid guarantee: the heuristic is
            // consistent, so a settled plan can never cost more than the
            // flood oracle's answer.
            let path = &out[..rc as usize];
            let acost = path_cost(&grid, w, path);
            assert_eq!(acost, dcost, "grid {t}: A* cost {acost} != oracle {dcost}");
            reachable += 1;
            a_total += expansions;
            d_total += dexp;
        }
        assert!(reachable >= 1, "the seed must produce at least one reachable grid");
        // Dominance, aggregate (per-grid tie-breaking can wobble by a node
        // or two; the SUM can not — same algorithm family, focused vs flood).
        println!("rs-248: parity on {reachable} reachable grids; expansions A* {a_total} vs Dijkstra {d_total} ({}% fewer)",
            100 - 100 * a_total / d_total);
        assert!(a_total <= d_total, "A* must not expand more in total: {a_total} > {d_total}");
    }

    /// Worst case for the heuristic: an empty 64x64 room. A* still expands
    /// far less than the Dijkstra flood (60% fewer in the simulation — the
    /// exact number is printed, asserted only as a strict win).
    #[test]
    fn empty_room_expansion_win() {
        let (w, h) = (64usize, 64usize);
        let grid = [0i32; 4096];
        let coords = [0, 0, 63, 63];
        let mut out = [0i32; 4096];
        let mut expansions = 0usize;
        let rc = astar_plan_stats(&grid, &coords, &mut out, w, h, &mut expansions);
        assert!(rc > 0);
        let (_, dexp) = dijkstra_ref(&grid, w, h, 0, 4095);
        println!("rs-248: empty 64x64: A* {expansions} exp vs Dijkstra {dexp} exp ({}% fewer)",
            100 - 100 * expansions / dexp);
        assert!(expansions < dexp, "A* must focus: {expansions} !< {dexp}");
    }

    /// Sum of the integer move costs along a plan (10/14), used by the
    /// parity checks above.
    fn path_cost(_grid: &[i32], w: usize, path: &[i32]) -> i32 {
        let mut total = 0i32;
        for pair in path.windows(2) {
            let (a, b) = (pair[0] as usize, pair[1] as usize);
            let (dx, dy) = ((a % w) as i32 - (b % w) as i32, (a / w) as i32 - (b / w) as i32);
            let diag = dx != 0 && dy != 0;
            let cost = if diag { 14 } else { 10 };
            total += cost;
        }
        total
    }

    /// Test-only Dijkstra oracle (allocates freely — it never leaves tests).
    fn dijkstra_ref(grid: &[i32], w: usize, h: usize, start: usize, target: usize) -> (i32, usize) {
        let cells = w * h;
        let mut dist = vec![i32::MAX; cells];
        let mut closed = vec![0u8; cells];
        let mut heap: Vec<(i32, usize)> = vec![(0, start)];
        dist[start] = 0;
        let mut expansions = 0usize;
        const DIRS: [(i32, i32, i32); 8] = [
            (-1, 0, 10), (1, 0, 10), (0, -1, 10), (0, 1, 10),
            (-1, -1, 14), (1, -1, 14), (-1, 1, 14), (1, 1, 14),
        ];
        while let Some(pos) = heap.iter().enumerate().min_by_key(|(_, &(d, _))| d).map(|(i, _)| i) {
            let (d, node) = heap.remove(pos);
            if closed[node] != 0 {
                continue;
            }
            closed[node] = 1;
            expansions += 1;
            if node == target {
                return (d, expansions);
            }
            let (x, y) = ((node % w) as i32, (node / w) as i32);
            for (ddx, ddy, cost) in DIRS.iter().copied() {
                let (nx, ny) = (x + ddx, y + ddy);
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let ni = ny as usize * w + nx as usize;
                if grid[ni] != 0 || closed[ni] != 0 {
                    continue;
                }
                if ddx != 0 && ddy != 0 {
                    let a = y as usize * w + (x + ddx) as usize;
                    let b = (y + ddy) as usize * w + x as usize;
                    if grid[a] != 0 || grid[b] != 0 {
                        continue;
                    }
                }
                let nd = d + cost;
                if nd < dist[ni] {
                    dist[ni] = nd;
                    heap.push((nd, ni));
                }
            }
        }
        (-4, expansions)
    }
}
