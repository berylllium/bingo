use rand::{SeedableRng, seq::SliceRandom};
use rand_pcg::Pcg64Mcg;

use crate::bingo_card;

#[derive(Debug)]
pub struct BingoState {
    card_count: usize,
    card_bitsets: Vec<u32>,
    hit_arrays: [Vec<(usize, usize)>; 75],
    dirty_cards: Vec<bool>,

    rng: Pcg64Mcg,
}

impl BingoState {
    pub fn new(card_count: usize) -> Self {
        let mut rng = Pcg64Mcg::seed_from_u64(0);

        let card_bitsets = vec![0; card_count];
        let mut hit_arrays = std::array::from_fn(|_| Vec::new());

        for card_idx in 0..card_count {
            let card = Self::generate_card(&mut rng);

            for (cell_idx, cell_value) in card.into_iter().enumerate() {
                hit_arrays[cell_value as usize - 1].push((card_idx, cell_idx));
            }
        }

        let dirty_cards = vec![false; card_count];

        Self {
            card_count,
            card_bitsets,
            hit_arrays,
            dirty_cards,
            rng,
        }
    }

    fn generate_card(rng: &mut Pcg64Mcg) -> [u32; 25] {
        let mut rand_sets: Vec<Vec<u32>> = vec![
            (1..=15).collect(),
            (16..=30).collect(),
            (31..=45).collect(),
            (46..=60).collect(),
            (61..=75).collect(),
        ];

        let mut card = [0; 25];

        for (col_idx, set) in rand_sets.iter_mut().enumerate() {
            set.shuffle(rng);

            for i in 0..5 {
                card[i + col_idx * 5] = set.pop().unwrap();
            }
        }

        card
    }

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
