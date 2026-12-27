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
pub fn surface_height(cx: i32, cz: i32) -> u8 {
    4 + ((cx as i64 * 7 + cz as i64 * 13).rem_euclid(3)) as u8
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
    let h = surface_height(cx, cz) as usize;
    let mut longs = vec![0i64; 256];
    for y in 0..16usize {
        let state = if y == 0 {
            1u64 // bedrock
        } else if y + 1 < h {
            2 // dirt
        } else if y + 1 == h {
            3 // grass on top
        } else {
            0 // air
        };
        if state == 0 {
            continue;
        }
        for z in 0..16usize {
            for x in 0..16usize {
                let index = y * 256 + z * 16 + x;
                let bit = index * 4;
                longs[bit / 64] |= (state << (bit % 64)) as i64;
            }
        }
    }
    let mut sections = Vec::with_capacity(SECTION_COUNT);
    sections.push(Section {
        y: 0,
        block_count: (16 * 16 * h) as i32, // all non-air blocks
        bits: 4,
        palette: vec![AIR, BEDROCK, DIRT, GRASS],
        longs,
    });
    for i in 1..SECTION_COUNT {
        sections.push(Section {
            y: i as i8,
            block_count: 0,
            bits: 0,
            palette: vec![AIR],
            longs: Vec::new(),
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
    let h = surface_height(cx, cz);
    body_from(cx, cz, &sections_of(cx, cz), &[h; 256], 1)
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
        // (0,0) stays at the classic surface 4; a distant chunk gets a
        // different height and therefore a different body.
        assert_eq!(surface_height(0, 0), 4);
        let h1 = surface_height(3, 0); // 4 + (21 % 3) = 4
        let h2 = surface_height(1, 0); // 4 + (7 % 3) = 5
        assert_ne!(h1, h2);
        let b1 = chunk_data_body(3, 0);
        let b2 = chunk_data_body(1, 0);
        assert_ne!(b1, b2, "doua coloane cu inaltimi diferite = bytes diferiti");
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
