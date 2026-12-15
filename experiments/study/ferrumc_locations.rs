// Derived from ferrumc-rs/ferrumc src/lib/adapters/anvil/src/lib.rs,
// revision ce74af7ce087fbb07dc0ce18d5051daa595a4b23, get_locations.
// Changes: takes a fixed-size table argument, is feature-gated, and has
// independent synthetic tests. It does not map or read files.
//
// MIT License
// Copyright (c) 2024 Saad Muhammad
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

/// Decode nonzero packed location entries without validating them.
/// Research only: this is not a safe Anvil reader and is not used by the server.
#[cfg(feature = "ferrumc-location-study")]
pub fn nonempty_locations(table: &[u8; 4096]) -> Vec<u32> {
    let mut locations = Vec::with_capacity(1024);
    for i in 0..1024 {
        let location = (u32::from(table[i * 4]) << 24)
            | (u32::from(table[i * 4 + 1]) << 16)
            | (u32::from(table[i * 4 + 2]) << 8)
            | u32::from(table[i * 4 + 3]);
        if location != 0 {
            locations.push(location);
        }
    }
    locations
}

#[cfg(all(test, feature = "ferrumc-location-study"))]
mod tests {
    use super::nonempty_locations;

    // Independent synthetic oracle based on standard big-endian conversion.
    fn reference(table: &[u8; 4096]) -> Vec<u32> {
        table.chunks_exact(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
            .filter(|v| *v != 0).collect()
    }

    #[test]
    fn known_packed_bytes_and_sparse_order() {
        let mut table = [0u8; 4096];
        table[0..4].copy_from_slice(&[0, 0, 2, 1]);
        table[400..404].copy_from_slice(&[0xff, 0x80, 0x01, 0xff]);
        table[4092..4096].copy_from_slice(&[0, 0, 0, 1]);
        assert_eq!(nonempty_locations(&table), vec![0x0000_0201, 0xff80_01ff, 1]);
        assert_eq!(nonempty_locations(&table), reference(&table));
        assert!(nonempty_locations(&[0; 4096]).is_empty());
    }

    #[test]
    fn synthetic_tables_match_independent_reference() {
        let mut state: u32 = 0x1165_754;
        for round in 0..512 {
            let mut table = [0u8; 4096];
            for slot in table.chunks_exact_mut(4) {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                if (state & 7) != 0 {
                    slot.copy_from_slice(&state.to_be_bytes());
                }
            }
            assert_eq!(nonempty_locations(&table), reference(&table), "table {}", round);
        }
    }
}
