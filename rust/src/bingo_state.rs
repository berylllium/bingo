struct BingoState {
    card_count: usize,
    card_bitsets: Vec<u32>,
    hit_arrays: Vec<Vec<(usize, usize)>>,
    dirty_cards: Vec<bool>,
}

impl BingoState {
    pub fn pull(&mut self, num: usize) {
        for pair in &self.hit_arrays[num] {
            self.card_bitsets[pair.0] ^= 1 << pair.1;
            self.dirty_cards[pair.0] = true;
        }
    }

    pub fn check_bingos(&self) -> usize {
        const BINGO_PATTERN_COUNT: usize = 12;
        const BINGO_PATTERNS: [u32; BINGO_PATTERN_COUNT] = [
            0b00000_00000_00000_00000_11111,
            0b00000_00000_00000_11111_00000,
            0b00000_00000_11111_00000_00000,
            0b00000_11111_00000_00000_00000,
            0b11111_00000_00000_00000_00000,
            0b10000_10000_10000_10000_10000,
            0b01000_01000_01000_01000_01000,
            0b00100_00100_00100_00100_00100,
            0b00010_00010_00010_00010_00010,
            0b00001_00001_00001_00001_00001,
            0b10000_01000_00100_00010_00001,
            0b00001_00010_00100_01000_10000,
        ];

        let mut bingo_counter = 0;

        for (card_idx, bitset) in self.card_bitsets.iter().copied().enumerate() {
            if !self.dirty_cards[card_idx] {
                continue;
            }
            for bingo_pattern in BINGO_PATTERNS {
                if bitset & bingo_pattern == bingo_pattern {
                    bingo_counter += 1;
                }
            }
        }

        bingo_counter
    }
}
