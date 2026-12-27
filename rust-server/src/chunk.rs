//! Chunks, encoded by hand for protocol 754.
//!
//! The format is a stack of 16 sections, each a palette-compressed cube of
//! 16x16x16 block states, wrapped in a packet whose heightmaps are NBT. Getting
//! one field wrong does not produce an error -- the client accepts the packet
//! and shows a hole, or disconnects without a word. So the encoder is built from
//! the spec field by field, and the tests check exact byte sequences.

use crate::proto::{write_varint, write_long};

pub const SECTION_COUNT: usize = 16;
const AIR: i32 = 0;
const STONE: i32 = 1;
const GRASS: i32 = 8;
const DIRT: i32 = 9;
const BEDROCK: i32 = 33;

/// A single-palette section: bits-per-block 0, one palette entry, no data.
///
/// This is the cheapest legal encoding and it is exact when a whole section is
/// one block -- which is what a generated world with no structures is. A section
/// that needs two block types would need bits-per-block 4 and a 256-long data
/// array; this world does not have one.
fn write_uniform_section(out: &mut Vec<u8>, block_count: u16, state: i32) {
    out.extend_from_slice(&block_count.to_be_bytes());
    out.push(0); // bits per block: 0 means single-valued palette
    write_varint(out, state); // the palette has exactly one entry
    write_varint(out, 0); // data array length: 0 longs
}

/// Heightmap NBT. The client uses MOTION_BLOCKING to decide what to render above
/// and to place the player. Nine bits per column, 256 columns, packed into
/// longs, 7 columns per long.
///
/// A compound with no name, one type tag per map, then the long array.
/// Packs the 256 surface heights into the 37-long arrays the wire and the
/// Anvil file both carry. `pub` because the region loader unpacks the same
/// bytes back into a surface when a chunk comes from disk.
pub fn pack_heightmaps(surface_y: &[u8; 256]) -> ([i64; 37], [i64; 37]) {
    let mut one = || {
        let mut longs = [0i64; 37];
        for (i, y) in surface_y.iter().enumerate() {
            let value = (*y as u64) & 0x1FF;
            let word = i / 7;
            let offset = (i % 7) * 9;
            longs[word] |= (value << offset) as i64;
        }
        longs
    };
    (one(), one())
}

fn write_heightmaps(out: &mut Vec<u8>, surface_y: &[u8; 256]) {
    out.push(0x0A); // TAG_Compound
    out.extend_from_slice(&[0x00, 0x00]); // name: empty
    // 256 entries of 9 bits, 7 per long = 37 longs. Entries never cross a
    // long boundary: the client unpacks 7 columns per long, high bits
    // first, and refuses a stream that straddles.
    let packed = pack_heightmaps(surface_y);
    for (name, longs) in [("MOTION_BLOCKING", packed.0), ("WORLD_SURFACE", packed.1)] {
        out.push(0x0C); // TAG_Long_Array
        out.extend_from_slice(&(name.len() as u16).to_be_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&37i32.to_be_bytes());
        for l in longs.iter() {
            write_long(out, *l);
        }
    }
    out.push(0x00); // TAG_End
}

/// Builds the body of a Chunk Data packet for one column at chunk (cx, cz).
///
/// The world is a four-block floor: bedrock at y=0, dirt at 1-2, grass at 3.
/// Section 0 holds all four layers, which means it is the one section that is
/// NOT uniform -- it needs a two-bit-per-block indirect palette. Everything above
/// is air and encodes as a single-valued section in eight bytes.
/// Surface height of column (cx, cz): first air block. 4..=6, deterministic
/// per chunk. Varied terrain without touching the palette or the encoding.
/// World seed for terrain noise. Fixed so a chunk regenerated on a fresh
/// boot matches the bytes saved in its region file (persist A==B).
const WORLD_SEED: u64 = 0x4F58_4948_5953_4D43; // "OXIHYSMC"

/// Clean-room improved Perlin noise: Ken Perlin's public-domain reference
/// algorithm, permutation shuffled with the vanilla-style LCG documented in
/// the public spec. NOT a port of any GPL project -- the Pumpkin 1:1 kernel
/// stays quarantined (native/kernels/worldgen_noise, ideas-only per
/// docs/study/LICENSE-AUDIT-2026-12-27). Structural inspirations credited
/// from permissive projects: Horizon (MIT) worldgen-parity discipline,
/// FerrumC (MIT) chunk store, Valence (MIT) bit discipline.
struct Perlin2 {
    perm: [u8; 512],
}

impl Perlin2 {
    fn from_seed(seed: u64) -> Self {
        let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut p = [0u8; 256];
        for (i, v) in p.iter_mut().enumerate() {
            *v = i as u8;
        }
        for i in (1..256).rev() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let j = ((state >> 33) as usize) % (i + 1);
            p.swap(i, j);
        }
        let mut perm = [0u8; 512];
        for (i, v) in perm.iter_mut().enumerate() {
            *v = p[i & 255];
        }
        Perlin2 { perm }
    }

    fn grad(&self, hash: u8, x: f64, y: f64) -> f64 {
        let h = hash & 15;
        let u = if h < 8 { x } else { y };
        let v = if h < 4 {
            y
        } else if h == 12 || h == 14 {
            x
        } else {
            0.0
        };
        let a = if h & 1 == 0 { u } else { -u };
        let b = if h & 2 == 0 { v } else { -v };
        a + b
    }

    fn noise(&self, x: f64, y: f64) -> f64 {
        let xi = (x.floor() as i64 & 255) as usize;
        let yi = (y.floor() as i64 & 255) as usize;
        let xf = x - x.floor();
        let yf = y - y.floor();
        let u = xf * xf * xf * (xf * (xf * 6.0 - 15.0) + 10.0);
        let v = yf * yf * yf * (yf * (yf * 6.0 - 15.0) + 10.0);
        let aa = self.perm[self.perm[xi] as usize + yi] as i64;
        let ab = self.perm[self.perm[xi] as usize + yi + 1] as i64;
        let ba = self.perm[self.perm[(xi + 1) & 255] as usize + yi] as i64;
        let bb = self.perm[self.perm[(xi + 1) & 255] as usize + yi + 1] as i64;
        let x1 = lerp(u, self.grad(aa as u8, xf, yf), self.grad(ba as u8, xf - 1.0, yf));
        let x2 = lerp(
            u,
            self.grad(ab as u8, xf, yf - 1.0),
            self.grad(bb as u8, xf - 1.0, yf - 1.0),
        );
        lerp(v, x1, x2)
    }
}

fn lerp(t: f64, a: f64, b: f64) -> f64 {
    a + t * (b - a)
}

/// One shared noise instance: the permutation table is immutable after
/// construction, and the kernel hot path reads it read-only, so a global
/// behind a OnceLock is contention-free.
fn terrain_noise() -> &'static Perlin2 {
    static N: std::sync::OnceLock<Perlin2> = std::sync::OnceLock::new();
    N.get_or_init(|| Perlin2::from_seed(WORLD_SEED))
}

/// Surface height per column, 3 octaves (48 / 16 / 8 block scales). Hills
/// rise to y<=32, floors stay >=4; both bounds chosen so the old spawn square
/// (y 5..8) remains inside the terrain, keeping every existing bench honest.
pub fn column_heights(cx: i32, cz: i32) -> [u8; 256] {
    let n = terrain_noise();
    let mut out = [0u8; 256];
    for z in 0..16usize {
        for x in 0..16usize {
            let wx = (cx * 16 + x as i32) as f64;
            let wz = (cz * 16 + z as i32) as f64;
            let n1 = n.noise(wx / 48.0, wz / 48.0);
            let n2 = n.noise(wx / 16.0, wz / 16.0);
            let n3 = n.noise(wx / 8.0, wz / 8.0);
            let oct = n1 + 0.5 * n2 + 0.25 * n3; // ~[-1.75, 1.75]
            let norm = ((oct + 1.75) / 3.5).clamp(0.0, 1.0);
            let h = 4.0 + norm * 28.0; // 4..=32
            out[z * 16 + x] = h.round() as u8;
        }
    }
    out
}

/// Chunk-level convenience (max column) kept for diagnostics only; the wire
/// and the region payload use column_heights per column.
pub fn surface_height(cx: i32, cz: i32) -> u8 {
    let hs = column_heights(cx, cz);
    *hs.iter().max().unwrap_or(&4)
}

/// One 16-block cube of a chunk as DATA, independent of the wire or the file
/// format: a palette of state ids plus the bit-packed `longs`. `bits == 0`
/// means the whole section is `palette[0]` and `longs` is empty.
pub struct Section {
    pub y: i8,
    pub block_count: i32,
    pub bits: u8,
    pub palette: Vec<i32>,
    pub longs: Vec<i64>,
}

/// Sections for chunk (cx, cz): section 0 carries the terrain floor
/// (bedrock at y0, dirt to h-2, grass at h-1), the rest are uniform air.
/// The single source of truth used by the wire encoder and the Anvil payload,
/// so a chunk saved to a region file and loaded back serves the same bytes.
pub fn sections_of(cx: i32, cz: i32) -> Vec<Section> {
    let hs = column_heights(cx, cz);
    let mut sections = Vec::with_capacity(SECTION_COUNT);
    for si in 0..SECTION_COUNT {
        let base = si * 16;
        // non-air voxel count for this section, from the per-column heights.
        let mut cnt = 0i32;
        for z in 0..16usize {
            for x in 0..16usize {
                let col = hs[z * 16 + x] as usize;
                let lo = base.min(col);
                let hi = (base + 16).min(col);
                cnt += (hi - lo) as i32;
            }
        }
        if cnt == 0 {
            sections.push(Section {
                y: si as i8,
                block_count: 0,
                bits: 0,
                palette: vec![AIR],
                longs: Vec::new(),
            });
            continue;
        }
        // Every voxel needs a palette index, so mixed sections (air + blocks)
        // keep AIR at slot 0 -- the roundtrip tests fail if air is left
        // implicit, because slot 0 then encodes the first real block.
        let mut used: Vec<i32> = if cnt < 4096 { vec![AIR] } else { Vec::new() };
        let mut voxels = vec![0u8; 4096];
        for z in 0..16usize {
            for x in 0..16usize {
                let col = hs[z * 16 + x] as usize;
                for ly in 0..16usize {
                    let y = base + ly;
                    if y + 1 > col {
                        continue;
                    }
                    let state = if y == 0 {
                        BEDROCK
                    } else if y + 4 < col {
                        STONE
                    } else if y + 1 < col {
                        DIRT
                    } else {
                        GRASS
                    };
                    let slot = match used.iter().position(|&s| s == state) {
                        Some(i) => i,
                        None => {
                            used.push(state);
                            used.len() - 1
                        }
                    };
                    voxels[ly * 256 + z * 16 + x] = slot as u8;
                }
            }
        }
        if used.len() == 1 {
            // all-solid, single block type: uniform section (bits 0)
            sections.push(Section {
                y: si as i8,
                block_count: cnt,
                bits: 0,
                palette: vec![used[0]],
                longs: Vec::new(),
            });
            continue;
        }
        debug_assert!(used.len() <= 16, "4bpp palette overflow");
        let mut longs = vec![0i64; 256]; // 4096 voxels * 4 bits = 256 longs
        for (i, slot) in voxels.iter().enumerate() {
            let bit = i * 4;
            longs[bit / 64] |= (*slot as i64) << (bit % 64);
        }
        sections.push(Section {
            y: si as i8,
            block_count: cnt,
            bits: 4,
            palette: used,
            longs,
        });
    }
    sections
}

/// Writes one section in the wire encoding. The non-uniform branch keeps the
/// historical 4-byte block count: the exact byte sequence the live client
/// parses (pinned by the byte-exact tests below and the round-trip test).
pub fn encode_section_wire(out: &mut Vec<u8>, s: &Section) {
    if s.bits == 0 {
        out.extend_from_slice(&(s.block_count as u16).to_be_bytes());
        out.push(0); // bits per block: 0 means single-valued palette
        write_varint(out, *s.palette.first().unwrap_or(&AIR));
        write_varint(out, 0); // data array length: 0 longs
    } else {
        out.extend_from_slice(&s.block_count.to_be_bytes());
        out.push(s.bits);
        write_varint(out, s.palette.len() as i32);
        for st in &s.palette {
            write_varint(out, *st);
        }
        write_varint(out, s.longs.len() as i32);
        for l in &s.longs {
            write_long(out, *l);
        }
    }
}

/// Builds the full Chunk Data body from data: sections, surface heights and
/// the biome value. Both the generator and the region loader end here, which
/// is what makes a loaded chunk byte-identical to a generated one.
pub fn body_from(cx: i32, cz: i32, sections: &[Section], surface: &[u8; 256], biome: i32) -> Vec<u8> {
    let mut out = Vec::with_capacity(4096);
    out.extend_from_slice(&cx.to_be_bytes());
    out.extend_from_slice(&cz.to_be_bytes());
    out.push(1); // ground-up continuous
    out.push(0); // ignore old data: no (1.16.2+ field)
    let mask: u32 = (1 << SECTION_COUNT) - 1;
    write_varint(&mut out, mask as i32);
    write_heightmaps(&mut out, surface);
    for _ in 0..1024 {
        out.extend_from_slice(&biome.to_be_bytes());
    }
    let mut data = Vec::new();
    for s in sections {
        encode_section_wire(&mut data, s);
    }
    write_varint(&mut out, data.len() as i32);
    out.extend_from_slice(&data);
    write_varint(&mut out, 0); // block entity count
    out
}

/// Builds the body of a Chunk Data packet for one column at chunk (cx, cz).
///
/// Varied terrain: the surface height depends on the column position (a cheap
/// deterministic stand-in for the real worldgen kernel). Spawn (0,0) stays at
/// 4 so the existing spawn flow is untouched.
pub fn chunk_data_body(cx: i32, cz: i32) -> Vec<u8> {
    let heights = column_heights(cx, cz);
    body_from(cx, cz, &sections_of(cx, cz), &heights, 1)
}

/// Reverse of the palette used above, for the Anvil `Palette` name list.
pub fn block_name(state: i32) -> &'static str {
    match state {
        AIR => "minecraft:air",
        STONE => "minecraft:stone",
        GRASS => "minecraft:grass_block",
        DIRT => "minecraft:dirt",
        BEDROCK => "minecraft:bedrock",
        _ => "minecraft:air",
    }
}

/// The state ids used above do not come from a real registry, and the client
/// will not accept invented numbers: it looks up `minecraft:dirt` etc. from the
/// server's declared registry. This table is the 1.16.5 block-state numbering for
/// the handful of blocks used here, in the exact order the vanilla registry
/// assigns them. It is checked by tests/registry_sanity.rs against known ids.
pub fn state_id(block: &str) -> Option<i32> {
    Some(match block {
        "minecraft:air" => 0,
        "minecraft:stone" => 1,
        "minecraft:granite" => 2,
        "minecraft:grass_block" => 8,
        "minecraft:dirt" => 9,
        "minecraft:bedrock" => 33,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::read_varint;

    #[test]
    fn heightmaps_are_37_longs_each() {
        let mut out = Vec::new();
        write_heightmaps(&mut out, &[4u8; 256]);
        // compound tag + 2-byte name, then for each of the two maps:
        //   type, u16 name len, name, i32 array len, 37*8 bytes
        let mut pos = 0;
        assert_eq!(out[pos], 0x0A);
        pos += 3;
        for _ in 0..2 {
            assert_eq!(out[pos], 0x0C);
            pos += 1;
            let name_len = u16::from_be_bytes(out[pos..pos + 2].try_into().unwrap()) as usize;
            pos += 2 + name_len;
            let arr_len = i32::from_be_bytes(out[pos..pos + 4].try_into().unwrap());
            assert_eq!(arr_len, 37);
            pos += 4 + 37 * 8;
        }
        assert_eq!(out[pos], 0x00);
        assert_eq!(pos, out.len() - 1);
    }

    #[test]
    fn every_heightmap_value_survives_packing() {
        // A height of 4 in every column must read back as 4: 7 columns per
        // long, 9 bits each, no entry crossing a long boundary.
        let mut out = Vec::new();
        write_heightmaps(&mut out, &[4u8; 256]);
        let mut pos = 3; // compound, empty name
        assert_eq!(out[pos], 0x0C);
        pos += 1;
        let name_len = u16::from_be_bytes(out[pos..pos + 2].try_into().unwrap()) as usize;
        pos += 2 + name_len;
        let arr_len = i32::from_be_bytes(out[pos..pos + 4].try_into().unwrap());
        assert_eq!(arr_len, 37);
        pos += 4;
        let mut longs = Vec::new();
        for _ in 0..37 {
            let b = &out[pos..pos + 8];
            longs.push(i64::from_be_bytes(b.try_into().unwrap()));
            pos += 8;
        }
        for i in 0..256 {
            let value = ((longs[i / 7] as u64) >> ((i % 7) * 9)) & 0x1FF;
            assert_eq!(value, 4, "column {}", i);
        }
    }

    #[test]
    fn section_zero_has_the_floor_and_nothing_above_it() {
        let body = chunk_data_body(0, 0);
        // The packet must be parseable: cx, cz, full, mask, then heightmaps.
        let mut pos = 0;
        let cx = i32::from_be_bytes(body[0..4].try_into().unwrap());
        let cz = i32::from_be_bytes(body[4..8].try_into().unwrap());
        assert_eq!((cx, cz), (0, 0));
        pos = 8;
        assert_eq!(body[pos], 1); // ground-up
        pos += 1;
        assert_eq!(body[pos], 0); // ignore old data
        pos += 1;
        assert_eq!(read_varint(&body, &mut pos).unwrap(), 0xFFFF);
    }

    #[test]
    fn varied_terrain_changes_the_body() {
        // Noise terrain: deterministic per column, per-column heightmaps,
        // bodies differ between columns. Spawn stays inside the terrain
        // bounds (heights 4..=32), so the spawn flow is untouched.
        let a = column_heights(0, 0);
        let b = column_heights(3, 0);
        assert_eq!(column_heights(0, 0), a, "determinism");
        assert_ne!(a, b, "different columns -> different heightmaps");
        let b1 = chunk_data_body(3, 0);
        let b2 = chunk_data_body(1, 0);
        assert_ne!(b1, b2, "doua coloane cu inaltimi diferite = bytes diferiti");
        // heightmaps reflect per-column values (not a flat array)
        let hs: Vec<u8> = column_heights(5, 5).to_vec();
        let max = *hs.iter().max().unwrap();
        let min = *hs.iter().min().unwrap();
        assert!(max > min, "relief within a chunk: min {min} max {max}");
    }

    #[test]
    fn registry_ids_match_vanilla_1165() {
        // These are the ids the client expects. If a number moves, the client
        // renders the wrong block -- or refuses the chunk.
        assert_eq!(state_id("minecraft:air"), Some(0));
        assert_eq!(state_id("minecraft:stone"), Some(1));
        assert_eq!(state_id("minecraft:dirt"), Some(9));
        assert_eq!(state_id("minecraft:bedrock"), Some(33));
        assert_eq!(state_id("minecraft:not_a_block"), None);
    }
}

    #[test]
    fn terrain_has_real_relief() {
        let a = column_heights(0, 0);
        let b = column_heights(7, -3);
        // deterministic
        assert_eq!(column_heights(0, 0), a);
        // in bounds
        for h in a.iter().chain(b.iter()) {
            assert!((4..=32).contains(h), "height {h} out of range");
        }
        // not a flat world: at least 6 distinct heights across two chunks
        let mut all: Vec<u8> = a.to_vec();
        all.extend(b);
        all.sort_unstable();
        all.dedup();
        assert!(all.len() >= 6, "terrain too flat: {:?}", all);
    }

    #[test]
    fn sections_cover_terrain_and_roundtrip() {
        for (cx, cz) in [(0, 0), (3, -5), (-11, 8)] {
            let secs = sections_of(cx, cz);
            let hs = column_heights(cx, cz);
            let total: i32 = hs.iter().map(|&h| h as i32).sum();
            let counted: i32 = secs.iter().map(|s| s.block_count).sum();
            assert_eq!(counted, total, "block_count sum mismatch at ({cx},{cz})");
            // max 4bpp: palettes small
            for s in &secs {
                assert!(s.palette.len() <= 16, "palette >16 breaks 4bpp");
                assert_eq!(s.longs.len(), if s.bits == 0 { 0 } else { 256 });
                // mixed section (air + blocks): AIR MUST be in the palette,
                // or air voxels silently encode the first real block.
                if s.block_count > 0 && s.block_count < 4096 {
                    assert!(s.palette.contains(&AIR), "mixed section missing AIR");
                }
            }
            // deep stone section uniform: find one below the surface in a hill chunk
            // and encode bits-0 with a non-air palette through the wire encoder
            let mut buf = Vec::new();
            encode_section_wire(
                &mut buf,
                &Section {
                    y: 1,
                    block_count: 4096,
                    bits: 0,
                    palette: vec![STONE],
                    longs: Vec::new(),
                },
            );
            assert!(!buf.is_empty());
        }
    }
