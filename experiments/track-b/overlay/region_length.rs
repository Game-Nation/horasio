//! Experimental bounds check for Feather's Anvil chunk-record read.
//! A region location is a count of 4096-byte sectors; the 4-byte length
//! field is included in that allocation but not in the length value itself.
//! This validates only the compressed record boundary, not the file header,
//! decompressed NBT, or the contents of a real world.

const SECTOR_BYTES: u64 = 4096;
const MAX_COMPRESSED_LENGTH: u32 = 1_048_576;

pub(crate) fn record_fits(len: u32, sectors: u32) -> bool {
    len > 0 && len <= MAX_COMPRESSED_LENGTH
        && u64::from(len) + 4 <= u64::from(sectors) * SECTOR_BYTES
}

#[cfg(test)]
mod tests {
    use super::record_fits;

    #[test]
    fn boundary_cases() {
        for (len, sectors, expected) in [
            (0, 1, false), (1, 0, false), (1, 1, true),
            (4092, 1, true), (4093, 1, false), (8188, 2, true),
            (8189, 2, false), (1_048_576, 255, false),
            (1_048_576, 257, true), (1_048_577, 257, false),
            (u32::MAX, u32::MAX, false),
        ] {
            assert_eq!(record_fits(len, sectors), expected, "len={len} sectors={sectors}");
        }
    }

    #[test]
    fn all_small_sector_boundaries() {
        for sectors in 1..=255u32 {
            let limit = sectors * 4096 - 4;
            assert!(record_fits(limit, sectors));
            assert!(!record_fits(limit + 1, sectors));
        }
    }
}
