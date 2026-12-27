//! World persistence: Anvil region files plus a minimal NBT codec, hand-rolled
//! for the exact subset the chunk format uses. Compression goes through our
//! `packet_zlib` kernel (zlib-rs, the same library the wire already trusts).
//!
//! The contract that makes this safe: a chunk saved to a region file and
//! loaded back produces BYTE-IDENTICAL wire bytes to a freshly generated one
//! (pinned by `payload_round_trips_to_identical_wire`). If anything about a
//! payload does not parse, the loader fails closed and the chunk is simply
//! regenerated -- a broken file can never produce a broken chunk.

use crate::chunk::{block_name, body_from, column_heights, sections_of, state_id, Section};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

// ---------------------------------------------------------------------------
// NBT: the subset the chunk payload needs, reader and writer.
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, PartialEq)]
pub enum Tag {
    Byte(i8),
    Int(i32),
    Long(i64),
    ByteArray(Vec<u8>),
    String(String),
    /// Element type id followed by the items.
    List(u8, Vec<Tag>),
    Compound(Vec<(String, Tag)>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

fn type_id(tag: &Tag) -> u8 {
    match tag {
        Tag::Byte(_) => 0x01,
        Tag::Int(_) => 0x03,
        Tag::Long(_) => 0x04,
        Tag::ByteArray(_) => 0x07,
        Tag::String(_) => 0x08,
        Tag::List(_, _) => 0x09,
        Tag::Compound(_) => 0x0A,
        Tag::IntArray(_) => 0x0B,
        Tag::LongArray(_) => 0x0C,
    }
}

fn write_payload(out: &mut Vec<u8>, tag: &Tag) {
    match tag {
        Tag::Byte(b) => out.push(*b as u8),
        Tag::Int(v) => out.extend_from_slice(&v.to_be_bytes()),
        Tag::Long(v) => out.extend_from_slice(&v.to_be_bytes()),
        Tag::ByteArray(v) => {
            out.extend_from_slice(&(v.len() as i32).to_be_bytes());
            out.extend_from_slice(v);
        }
        Tag::String(s) => {
            out.extend_from_slice(&(s.len() as u16).to_be_bytes());
            out.extend_from_slice(s.as_bytes());
        }
        Tag::List(t, items) => {
            out.push(*t);
            out.extend_from_slice(&(items.len() as i32).to_be_bytes());
            for it in items {
                write_payload(out, it);
            }
        }
        Tag::Compound(fields) => {
            for (name, value) in fields {
                write_named(out, name, value);
            }
            out.push(0x00); // TAG_End
        }
        Tag::IntArray(v) => {
            out.extend_from_slice(&(v.len() as i32).to_be_bytes());
            for x in v {
                out.extend_from_slice(&x.to_be_bytes());
            }
        }
        Tag::LongArray(v) => {
            out.extend_from_slice(&(v.len() as i32).to_be_bytes());
            for x in v {
                out.extend_from_slice(&x.to_be_bytes());
            }
        }
    }
}

fn write_named(out: &mut Vec<u8>, name: &str, tag: &Tag) {
    out.push(type_id(tag));
    out.extend_from_slice(&(name.len() as u16).to_be_bytes());
    out.extend_from_slice(name.as_bytes());
    write_payload(out, tag);
}

fn take<'a>(data: &'a [u8], p: &mut usize, n: usize) -> Option<&'a [u8]> {
    let s = data.get(*p..(*p).checked_add(n)?)?;
    *p += n;
    Some(s)
}

fn read_i(data: &[u8], p: &mut usize) -> Option<i32> {
    let b = take(data, p, 4)?;
    Some(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// Simpler, correct string reader.
fn read_string_simple(data: &[u8], p: &mut usize) -> Option<String> {
    let b = take(data, p, 2)?;
    let n = u16::from_be_bytes([b[0], b[1]]) as usize;
    let bytes = take(data, p, n)?;
    String::from_utf8(bytes.to_vec()).ok()
}

fn read_payload(t: u8, data: &[u8], p: &mut usize) -> Option<Tag> {
    Some(match t {
        0x01 => Tag::Byte(*take(data, p, 1)?.first()? as i8),
        0x03 => Tag::Int(read_i(data, p)?),
        0x04 => {
            let b = take(data, p, 8)?;
            Tag::Long(i64::from_be_bytes([
                b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
            ]))
        }
        0x07 => {
            let n = read_i(data, p)?;
            if n < 0 {
                return None;
            }
            Tag::ByteArray(take(data, p, n as usize)?.to_vec())
        }
        0x08 => Tag::String(read_string_simple(data, p)?),
        0x09 => {
            let elem = *take(data, p, 1)?.first()?;
            let count = read_i(data, p)?;
            if count < 0 {
                return None;
            }
            let mut items = Vec::with_capacity(count as usize);
            for _ in 0..count {
                items.push(read_payload(elem, data, p)?);
            }
            Tag::List(elem, items)
        }
        0x0A => Tag::Compound(read_compound_body(data, p)?),
        0x0B => {
            let n = read_i(data, p)?;
            if n < 0 {
                return None;
            }
            let mut v = Vec::with_capacity(n as usize);
            for _ in 0..n {
                v.push(read_i(data, p)?);
            }
            Tag::IntArray(v)
        }
        0x0C => {
            let n = read_i(data, p)?;
            if n < 0 {
                return None;
            }
            let mut v = Vec::with_capacity(n as usize);
            for _ in 0..n {
                let b = take(data, p, 8)?;
                v.push(i64::from_be_bytes([
                    b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
                ]));
            }
            Tag::LongArray(v)
        }
        _ => return None,
    })
}

fn read_compound_body(data: &[u8], p: &mut usize) -> Option<Vec<(String, Tag)>> {
    let mut out = Vec::new();
    loop {
        let t = *take(data, p, 1)?.first()?;
        if t == 0x00 {
            return Some(out);
        }
        let name = read_string_simple(data, p)?;
        let tag = read_payload(t, data, p)?;
        out.push((name, tag));
    }
}

/// Parses a root TAG_Compound (unnamed). `None` on anything unexpected.
pub fn read_nbt(data: &[u8]) -> Option<Vec<(String, Tag)>> {
    if data.first() != Some(&0x0A) {
        return None;
    }
    let mut p = 1usize;
    let _ = read_string_simple(data, &mut p)?;
    read_compound_body(data, &mut p)
}

// ---------------------------------------------------------------------------
// Chunk payload: the Anvil NBT for one column.
// ---------------------------------------------------------------------------

/// The DataVersion of Minecraft 1.16.5.
const DATA_VERSION: i32 = 2586;

/// Builds the NBT payload saved into the region file for chunk (cx, cz):
/// Level { xPos, zPos, LastUpdate, InhabitedTime, Status, Heightmaps,
/// Biomes, Sections { Y, Palette, Data } }.
pub fn chunk_payload(cx: i32, cz: i32) -> Vec<u8> {
    let sections = sections_of(cx, cz);
    let heights = crate::chunk::column_heights(cx, cz);
    let packed = crate::chunk::pack_heightmaps(&heights);
    let level = vec![
        ("xPos".to_string(), Tag::Int(cx)),
        ("zPos".to_string(), Tag::Int(cz)),
        ("LastUpdate".to_string(), Tag::Long(0)),
        ("InhabitedTime".to_string(), Tag::Long(0)),
        ("Status".to_string(), Tag::String("full".to_string())),
        (
            "Heightmaps".to_string(),
            Tag::Compound(vec![
                ("MOTION_BLOCKING".to_string(), Tag::LongArray(packed.0.to_vec())),
                ("WORLD_SURFACE".to_string(), Tag::LongArray(packed.1.to_vec())),
            ]),
        ),
        ("Biomes".to_string(), Tag::IntArray(vec![1i32; 1024])),
        (
            "Sections".to_string(),
            Tag::List(0x0A, sections.iter().map(section_to_tag).collect()),
        ),
    ];
    // Anvil root: { DataVersion, Level { ... } } -- Level must be a NAMED
    // field of the root compound, not the root body itself.
    let mut out = Vec::new();
    out.push(0x0A);
    out.extend_from_slice(&[0u8, 0u8]); // root name: empty
    write_payload(
        &mut out,
        &Tag::Compound(vec![
            ("DataVersion".to_string(), Tag::Int(DATA_VERSION)),
            ("Level".to_string(), Tag::Compound(level)),
        ]),
    );
    out
}

fn section_to_tag(s: &Section) -> Tag {
    let mut fields = vec![
        ("Y".to_string(), Tag::Byte(s.y)),
        (
            "Palette".to_string(),
            Tag::List(
                0x0A,
                s.palette
                    .iter()
                    .map(|st| {
                        Tag::Compound(vec![(
                            "Name".to_string(),
                            Tag::String(block_name(*st).to_string()),
                        )])
                    })
                    .collect(),
            ),
        ),
    ];
    if !s.longs.is_empty() {
        fields.push(("Data".to_string(), Tag::LongArray(s.longs.clone())));
    }
    Tag::Compound(fields)
}

fn field_of<'a>(fields: &'a [(String, Tag)], name: &str) -> Option<&'a Tag> {
    fields.iter().find(|(n, _)| n == name).map(|(_, t)| t)
}

fn as_compound(tag: &Tag) -> Option<&Vec<(String, Tag)>> {
    match tag {
        Tag::Compound(f) => Some(f),
        _ => None,
    }
}

/// Rebuilds the wire Chunk Data body from a stored payload. Fails closed:
/// anything unexpected returns None and the caller regenerates the chunk.
pub fn wire_from_payload(payload: &[u8]) -> Option<Vec<u8>> {
    let root = read_nbt(payload)?;
    let level = as_compound(field_of(&root, "Level")?)?;
    let cx = match field_of(level, "xPos")? {
        Tag::Int(v) => *v,
        _ => return None,
    };
    let cz = match field_of(level, "zPos")? {
        Tag::Int(v) => *v,
        _ => return None,
    };
    let biome = match field_of(level, "Biomes")? {
        Tag::IntArray(v) if !v.is_empty() => v[0],
        _ => return None,
    };
    let hm = as_compound(field_of(level, "Heightmaps")?)?;
    let motion = match field_of(hm, "MOTION_BLOCKING")? {
        Tag::LongArray(v) if v.len() == 37 => v.clone(),
        _ => return None,
    };
    let mut surface = [0u8; 256];
    for i in 0..256usize {
        surface[i] = ((motion[i / 7] >> ((i % 7) * 9)) & 0x1FF) as u8;
    }
    let secs = match field_of(level, "Sections")? {
        Tag::List(_, items) => items,
        _ => return None,
    };
    let mut sections: Vec<Section> = Vec::with_capacity(secs.len());
    for it in secs {
        let f = as_compound(it)?;
        let y = match field_of(f, "Y")? {
            Tag::Byte(b) => *b,
            _ => return None,
        };
        let palette_names = match field_of(f, "Palette")? {
            Tag::List(_, names) => names,
            _ => return None,
        };
        let mut palette = Vec::with_capacity(palette_names.len());
        for nm in palette_names {
            let nf = as_compound(nm)?;
            let s = match field_of(nf, "Name")? {
                Tag::String(s) => s.clone(),
                _ => return None,
            };
            palette.push(state_id(&s)?);
        }
        let longs = match field_of(f, "Data") {
            Some(Tag::LongArray(v)) => v.clone(),
            None => Vec::new(),
            Some(_) => return None,
        };
        // The save format carries no explicit block_count (vanilla 1.16.5
        // NBT), so reconstruct it from the data, fail-closed:
        // - bits 0 (no Data): uniform section -- AIR means empty, anything
        //   else is a full 4096-solid section (a partial section always has
        //   air in its palette and therefore packed data);
        // - bits > 0: derive bits from the palette width and count voxels
        //   whose slot equals the AIR slot (4 | 64 and 8 | 64, so the
        //   contiguous packing has no padding to skip).
        let (bits, block_count) = if longs.is_empty() {
            let solid = palette.first().copied().unwrap_or(0) != 0;
            (0u8, if solid { 4096 } else { 0 })
        } else {
            let bits: u8 = if palette.len() <= 16 { 4 } else { 8 };
            let stride: usize = bits as usize;
            let air_slot = palette.iter().position(|&s| s == 0);
            let mut bc = 4096i32;
            if let Some(a) = air_slot {
                let mut air_voxels = 0i32;
                for i in 0..4096usize {
                    let bit = i * stride;
                    let slot = ((longs[bit / 64] >> (bit % 64)) as usize)
                        & ((1usize << stride) - 1);
                    if slot == a {
                        air_voxels += 1;
                    }
                }
                bc = 4096 - air_voxels;
            }
            (bits, bc)
        };
        sections.push(Section {
            y,
            block_count,
            bits,
            palette,
            longs,
        });
    }
    if sections.len() != crate::chunk::SECTION_COUNT {
        return None;
    }
    Some(body_from(cx, cz, &sections, &surface, biome))
}

// ---------------------------------------------------------------------------
// Region files: the Anvil container. 8 KiB header (1 KiB location entries of
// 3-byte sector offset + 1-byte sector count, 1 KiB timestamps), then payload
// sectors of 4 KiB: u32 BE length (including the compression byte), 0x02
// (zlib), zlib data from our kernel.
// ---------------------------------------------------------------------------

fn region_of(cx: i32, cz: i32) -> (i32, i32) {
    (cx >> 5, cz >> 5)
}

fn region_path(dir: &Path, rx: i32, rz: i32) -> PathBuf {
    dir.join(format!("r.{}.{}.mca", rx, rz))
}

fn slot(cx: i32, cz: i32) -> usize {
    ((cx & 31) as usize) + ((cz & 31) as usize) * 32
}

fn save_region(dir: &Path, rx: i32, rz: i32, chunks: &[(i32, i32, &[u8])]) -> std::io::Result<()> {
    let mut loc = vec![0u8; 4096];
    let mut ts = vec![0u8; 4096];
    let mut blob: Vec<u8> = Vec::new();
    let mut sector: u32 = 2; // header occupies sectors 0 and 1
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(0);
    for (cx, cz, payload) in chunks {
        let mut z = vec![0u8; oxihybrid_packet_zlib::output_bound(payload.len())];
        let n = oxihybrid_packet_zlib::deflate(*payload, &mut z).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::Other, "deflate failed")
        })?;
        let mut rec = Vec::with_capacity(n + 5);
        // The length INCLUDES the compression byte, per the Anvil spec.
        rec.extend_from_slice(&((n as u32 + 1).to_be_bytes()));
        rec.push(2u8); // zlib
        rec.extend_from_slice(&z[..n]);
        let pad = (4096 - rec.len() % 4096) % 4096;
        let sectors = (rec.len() + pad) / 4096;
        let i = slot(*cx, *cz);
        loc[4 * i..4 * i + 3].copy_from_slice(&sector.to_be_bytes()[1..4]);
        loc[4 * i + 3] = sectors as u8;
        ts[4 * i..4 * i + 4].copy_from_slice(&now.to_be_bytes());
        blob.extend_from_slice(&rec);
        blob.extend(std::iter::repeat(0u8).take(pad));
        sector += sectors as u32;
    }
    let mut file = Vec::with_capacity(8192 + blob.len());
    file.extend_from_slice(&loc);
    file.extend_from_slice(&ts);
    file.extend_from_slice(&blob);
    // Atomic replace: a kill -9 mid-write leaves the old file, never a torn one.
    let tmp = dir.join(format!(".r.{}.{}.mca.tmp", rx, rz));
    std::fs::write(&tmp, &file)?;
    std::fs::rename(&tmp, region_path(dir, rx, rz))
}

fn load_region(dir: &Path, rx: i32, rz: i32) -> Vec<((i32, i32), Vec<u8>)> {
    let data = match std::fs::read(region_path(dir, rx, rz)) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    if data.len() < 8192 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut scratch = vec![0u8; 256 * 1024];
    for i in 0..1024usize {
        let off = u32::from_be_bytes([0, data[4 * i], data[4 * i + 1], data[4 * i + 2]]) as usize;
        let cnt = data[4 * i + 3] as usize;
        if off == 0 || cnt == 0 {
            continue;
        }
        let start = off * 4096;
        if start + 5 > data.len() {
            continue;
        }
        let len =
            u32::from_be_bytes([data[start], data[start + 1], data[start + 2], data[start + 3]])
                as usize;
        if len < 1 || start + 4 + len > data.len() || data[start + 4] != 2 {
            continue;
        }
        let src = &data[start + 5..start + 4 + len];
        if src.len() > scratch.len() {
            scratch.resize(src.len() * 4, 0);
        }
        match oxihybrid_packet_zlib::inflate(src, &mut scratch) {
            oxihybrid_packet_zlib::Inflated::Done(n) => {
                let cx = rx * 32 + (i % 32) as i32;
                let cz = rz * 32 + (i / 32) as i32;
                out.push(((cx, cz), scratch[..n].to_vec()));
            }
            _ => continue, // corrupt entry: skip, never fail the whole file
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The store: in-memory map of chunk payloads, loaded at boot, saved on a
// timer. Chunks are inserted as they are generated, so every chunk the server
// has ever served is persisted.
// ---------------------------------------------------------------------------

pub struct WorldStore {
    pub dir: PathBuf,
    pub chunks: HashMap<(i32, i32), Vec<u8>>,
    pub dirty: bool,
}

impl WorldStore {
    /// Loads every region file in `dir`. A file it cannot parse is skipped
    /// (fail-closed): the world degrades to generation, never to a crash.
    pub fn open(dir: &Path) -> WorldStore {
        let mut chunks = HashMap::new();
        let _ = std::fs::create_dir_all(dir);
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !name.starts_with("r.") || !name.ends_with(".mca") {
                    continue;
                }
                let parts: Vec<&str> = name[2..name.len() - 4].split('.').collect();
                if parts.len() != 2 {
                    continue;
                }
                let (rx, rz) = match (parts[0].parse::<i32>(), parts[1].parse::<i32>()) {
                    (Ok(a), Ok(b)) => (a, b),
                    _ => continue,
                };
                for ((cx, cz), payload) in load_region(dir, rx, rz) {
                    chunks.insert((cx, cz), payload);
                }
            }
        }
        WorldStore {
            dir: dir.to_path_buf(),
            chunks,
            dirty: false,
        }
    }

    pub fn save_all(&mut self) -> std::io::Result<usize> {
        let mut groups: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
        for (cx, cz) in self.chunks.keys() {
            groups
                .entry(region_of(*cx, *cz))
                .or_default()
                .push((*cx, *cz));
        }
        let mut n = 0usize;
        for ((rx, rz), list) in groups {
            let refs: Vec<(i32, i32, &[u8])> = list
                .iter()
                .map(|(cx, cz)| {
                    (
                        *cx,
                        *cz,
                        self.chunks.get(&(*cx, *cz)).map(|v| v.as_slice()).unwrap_or(&[]),
                    )
                })
                .collect();
            save_region(&self.dir, rx, rz, &refs)?;
            n += refs.len();
        }
        self.dirty = false;
        Ok(n)
    }
}

static STORE: OnceLock<Mutex<WorldStore>> = OnceLock::new();

/// Opens the store from `dir` (env OXI_WORLD) and returns how many chunks
/// were loaded from disk.
pub fn init(dir: &Path) -> usize {
    println!(
        "[oximc] worldgen: clean-room perlin octaves (math public-domain + spec; inspiratie Horizon MIT / FerrumC MIT; kernel Pumpkin GPL = carantinat, not linked)"
    );
    let store = WorldStore::open(dir);
    let n = store.chunks.len();
    let _ = STORE.set(Mutex::new(store));
    n
}

/// Diagnostics for the periodic stats line: how many chunk payloads the
/// store holds (every chunk ever served, by design) and whether a save is
/// pending.
pub fn stats() -> (usize, bool) {
    with_store(|s| (s.chunks.len(), s.dirty)).unwrap_or((0, false))
}

fn with_store<R>(f: impl FnOnce(&mut WorldStore) -> R) -> Option<R> {
    STORE.get().map(|m| {
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut g)
    })
}

/// Saves every dirty chunk group. Called on a timer; a save failure is
/// logged, never fatal.
pub fn flush_if_dirty() {
    with_store(|s| {
        if s.dirty {
            match s.save_all() {
                Ok(n) => println!("[oximc] world: saved {} chunks to {}", n, s.dir.display()),
                Err(e) => eprintln!("[oximc] world: save failed: {}", e),
            }
        }
    });
}

/// The one entry point the session uses instead of `chunk::chunk_data_body`:
/// serve from the store when the chunk is known (loaded or already
/// generated), otherwise generate, store and mark dirty.
pub fn chunk_body(cx: i32, cz: i32) -> Vec<u8> {
    let payload = with_store(|s| match s.chunks.get(&(cx, cz)) {
        Some(p) => Some(p.clone()),
        None => {
            let p = chunk_payload(cx, cz);
            s.chunks.insert((cx, cz), p.clone());
            s.dirty = true;
            Some(p)
        }
    })
    .flatten();
    match payload.and_then(|p| wire_from_payload(&p)) {
        Some(body) => body,
        None => crate::chunk::chunk_data_body(cx, cz), // fail-closed: regenerate
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk::chunk_data_body;

    #[test]
    fn payload_round_trips_to_identical_wire() {
        for cx in -2..3i32 {
            for cz in -2..3i32 {
                let payload = chunk_payload(cx, cz);
                // Staged parse: the panic message names the exact stage that
                // broke, so one CI run pinpoints the bug.
                let root = match read_nbt(&payload) {
                    Some(r) => r,
                    None => panic!("STAGE read_nbt failed at ({},{}) len={}", cx, cz, payload.len()),
                };
                let level = match root.iter().find(|(n, _)| n == "Level") {
                    Some((_, Tag::Compound(f))) => f,
                    _ => panic!("STAGE no Level compound at ({},{})", cx, cz),
                };
                match level.iter().find(|(n, _)| n == "Sections") {
                    Some((_, Tag::List(_, items))) if items.len() == 16 => {}
                    Some((_, Tag::List(_, items))) => panic!(
                        "STAGE sections count {} at ({},{})",
                        items.len(),
                        cx,
                        cz
                    ),
                    _ => panic!("STAGE no Sections list at ({},{})", cx, cz),
                }
                let wire = wire_from_payload(&payload)
                    .unwrap_or_else(|| panic!("STAGE wire_from_payload None at ({},{})", cx, cz));
                assert_eq!(
                    wire,
                    chunk_data_body(cx, cz),
                    "wire bytes differ after round trip at ({},{})",
                    cx,
                    cz
                );
            }
        }
    }

    #[test]
    fn region_file_round_trips_and_survives_reopen() {
        let dir = std::env::temp_dir().join(format!("oxiw-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut store = WorldStore {
            dir: dir.clone(),
            chunks: HashMap::new(),
            dirty: false,
        };
        let payloads: Vec<((i32, i32), Vec<u8>)> = [(0, 0), (1, 0), (31, 31), (-1, -1)]
            .iter()
            .map(|(cx, cz)| ((*cx, *cz), chunk_payload(*cx, *cz)))
            .collect();
        for ((cx, cz), p) in &payloads {
            store.chunks.insert((*cx, *cz), p.clone());
        }
        store.dirty = true;
        let saved = store.save_all().unwrap();
        assert_eq!(saved, 4);

        let reopened = WorldStore::open(&dir);
        for ((cx, cz), p) in &payloads {
            let got = reopened
                .chunks
                .get(&(*cx, *cz))
                .unwrap_or_else(|| panic!("chunk ({},{}) missing after reopen", cx, cz));
            assert_eq!(got, p, "payload bytes differ after reopen at ({},{})", cx, cz);
        }
        // And the loaded chunks still produce identical wire bytes.
        for ((cx, cz), _) in &payloads {
            assert_eq!(
                wire_from_payload(reopened.chunks.get(&(*cx, *cz)).unwrap()).unwrap(),
                chunk_data_body(*cx, *cz)
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nbt_reader_rejects_junk() {
        assert!(read_nbt(b"junk").is_none());
        assert!(read_nbt(b"").is_none());
    }
}
