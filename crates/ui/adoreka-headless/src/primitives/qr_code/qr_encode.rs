//! ISO/IEC 18004 QR Code matrix builder, masking, and penalty scorer.

use super::matrix::{QrEncodeError, QrErrorCorrection, QrMatrix};
use super::qr_tables::{encode_data_codewords, format_ec_bits, interleave_blocks, select_spec};
use super::qr_versions::ALIGN_CENTERS;

struct Grid {
    size: usize,
    modules: Vec<bool>,
    is_fn: Vec<bool>,
}

impl Grid {
    fn new(size: usize) -> Self {
        Self { size, modules: vec![false; size * size], is_fn: vec![false; size * size] }
    }

    fn set_fn(&mut self, x: usize, y: usize, dark: bool) {
        if x < self.size && y < self.size {
            let idx = y * self.size + x;
            if let (Some(m), Some(f)) = (self.modules.get_mut(idx), self.is_fn.get_mut(idx)) {
                *m = dark;
                *f = true;
            }
        }
    }

    fn draw_finder(&mut self, ox: usize, oy: usize) {
        for dy in -1isize..=7 {
            for dx in -1isize..=7 {
                if let (Some(x), Some(y)) = (ox.checked_add_signed(dx), oy.checked_add_signed(dy))
                    && x < self.size
                    && y < self.size
                {
                    let dist = (dx - 3).abs().max((dy - 3).abs());
                    self.set_fn(x, y, dist != 2 && dist != 4);
                }
            }
        }
    }

    fn draw_alignment(&mut self, cx: usize, cy: usize) {
        for dy in -2isize..=2 {
            for dx in -2isize..=2 {
                if let (Some(x), Some(y)) = (cx.checked_add_signed(dx), cy.checked_add_signed(dy)) {
                    let dist = dx.abs().max(dy.abs());
                    self.set_fn(x, y, dist != 1);
                }
            }
        }
    }

    fn draw_function_patterns(&mut self, version: usize) {
        let s = self.size;
        for i in 0..s {
            self.set_fn(6, i, i % 2 == 0);
            self.set_fn(i, 6, i % 2 == 0);
        }
        self.draw_finder(0, 0);
        self.draw_finder(s - 7, 0);
        self.draw_finder(0, s - 7);
        let centers = ALIGN_CENTERS.get(version.saturating_sub(1)).copied().unwrap_or(&[]);
        for &cy in centers {
            for &cx in centers {
                let in_finder = ((cx <= 8 || cx >= s - 9) && cy <= 8) || (cx <= 8 && cy >= s - 9);
                if !in_finder {
                    self.draw_alignment(cx, cy);
                }
            }
        }
        self.draw_format_bits(QrErrorCorrection::Low, 0);
        if version >= 7 {
            self.draw_version_bits(version);
        }
    }

    fn draw_format_bits(&mut self, level: QrErrorCorrection, mask: u32) {
        let data = (format_ec_bits(level) << 3) | (mask & 7);
        let mut rem = data;
        for _ in 0..10 {
            rem = (rem << 1) ^ ((rem >> 9) * 0x537);
        }
        let bits = ((data << 10) | rem) ^ 0x5412;
        let s = self.size;
        for i in 0..=5 {
            self.set_fn(8, i, ((bits >> i) & 1) != 0);
        }
        self.set_fn(8, 7, ((bits >> 6) & 1) != 0);
        self.set_fn(8, 8, ((bits >> 7) & 1) != 0);
        self.set_fn(7, 8, ((bits >> 8) & 1) != 0);
        for i in 9..15 {
            self.set_fn(14 - i, 8, ((bits >> i) & 1) != 0);
        }
        for i in 0..8 {
            self.set_fn(s - 1 - i, 8, ((bits >> i) & 1) != 0);
        }
        for i in 8..15 {
            self.set_fn(8, s - 15 + i, ((bits >> i) & 1) != 0);
        }
        self.set_fn(8, s - 8, true);
    }

    fn draw_version_bits(&mut self, version: usize) {
        let mut rem = version as u32;
        for _ in 0..12 {
            rem = (rem << 1) ^ ((rem >> 11) * 0x1F25);
        }
        let bits = ((version as u32) << 12) | rem;
        let s = self.size;
        for i in 0..18 {
            let dark = ((bits >> i) & 1) != 0;
            let a = s - 11 + i % 3;
            let b = i / 3;
            self.set_fn(a, b, dark);
            self.set_fn(b, a, dark);
        }
    }

    fn place_codewords(&mut self, codewords: &[u8]) {
        let s = self.size;
        let mut bit_idx = 0usize;
        let mut right = s.saturating_sub(1);
        let mut upward = true;
        while right > 0 {
            if right == 6 {
                right = 5;
            }
            for step in 0..s {
                let y = if upward { s - 1 - step } else { step };
                for dx in 0..2 {
                    let x = right.saturating_sub(dx);
                    let idx = y * s + x;
                    if !self.is_fn.get(idx).copied().unwrap_or(true) {
                        let dark = codewords
                            .get(bit_idx >> 3)
                            .is_some_and(|&byte| ((byte >> (7 - (bit_idx & 7))) & 1) != 0);
                        if let Some(m) = self.modules.get_mut(idx) {
                            *m = dark;
                        }
                        bit_idx += 1;
                    }
                }
            }
            upward = !upward;
            if right < 2 {
                break;
            }
            right -= 2;
        }
    }

    fn apply_mask(&mut self, mask: u32) {
        let s = self.size;
        for y in 0..s {
            for x in 0..s {
                let idx = y * s + x;
                if self.is_fn.get(idx).copied().unwrap_or(true) {
                    continue;
                }
                let invert = match mask {
                    0 => (x + y).is_multiple_of(2),
                    1 => y.is_multiple_of(2),
                    2 => x.is_multiple_of(3),
                    3 => (x + y).is_multiple_of(3),
                    4 => (x / 3 + y / 2).is_multiple_of(2),
                    5 => (x * y) % 2 + (x * y) % 3 == 0,
                    6 => ((x * y) % 2 + (x * y) % 3).is_multiple_of(2),
                    _ => ((x + y) % 2 + (x * y) % 3).is_multiple_of(2),
                };
                if invert && let Some(m) = self.modules.get_mut(idx) {
                    *m = !*m;
                }
            }
        }
    }

    fn penalty_score(&self) -> usize {
        let s = self.size;
        let mut score = 0usize;
        let get = |x: usize, y: usize| self.modules.get(y * s + x).copied().unwrap_or(false);
        for y in 0..s {
            let (mut run_col, mut run_len) = (false, 0usize);
            for x in 0..s {
                let c = get(x, y);
                if c == run_col {
                    run_len += 1;
                    if run_len == 5 {
                        score += 3;
                    } else if run_len > 5 {
                        score += 1;
                    }
                } else {
                    run_col = c;
                    run_len = 1;
                }
            }
        }
        for x in 0..s {
            let (mut run_col, mut run_len) = (false, 0usize);
            for y in 0..s {
                let c = get(x, y);
                if c == run_col {
                    run_len += 1;
                    if run_len == 5 {
                        score += 3;
                    } else if run_len > 5 {
                        score += 1;
                    }
                } else {
                    run_col = c;
                    run_len = 1;
                }
            }
        }
        for y in 0..s.saturating_sub(1) {
            for x in 0..s.saturating_sub(1) {
                let c = get(x, y);
                if c == get(x + 1, y) && c == get(x, y + 1) && c == get(x + 1, y + 1) {
                    score += 3;
                }
            }
        }
        score += self.penalty_rule_3();
        let dark = self.modules.iter().filter(|&&m| m).count();
        let total = s * s;
        let k = (dark * 20).abs_diff(total * 10) / total;
        score + k * 10
    }

    fn penalty_rule_3(&self) -> usize {
        const P1: [bool; 11] =
            [true, false, true, true, true, false, true, false, false, false, false];
        const P2: [bool; 11] =
            [false, false, false, false, true, false, true, true, true, false, true];
        let s = self.size;
        if s < 11 {
            return 0;
        }
        let get = |x: usize, y: usize| self.modules.get(y * s + x).copied().unwrap_or(false);
        let mut score = 0usize;
        for y in 0..s {
            for x in 0..=s - 11 {
                let row: [bool; 11] = std::array::from_fn(|k| get(x + k, y));
                if row == P1 || row == P2 {
                    score += 40;
                }
            }
        }
        for x in 0..s {
            for y in 0..=s - 11 {
                let col: [bool; 11] = std::array::from_fn(|k| get(x, y + k));
                if col == P1 || col == P2 {
                    score += 40;
                }
            }
        }
        score
    }
}

/// Encodes `data` into a standards-compliant ISO/IEC 18004 QR Code matrix.
pub fn encode_qr(data: &[u8], level: QrErrorCorrection) -> Result<QrMatrix, QrEncodeError> {
    let spec = select_spec(data.len(), level)?;
    let size = 17 + 4 * spec.version;
    let data_cw = encode_data_codewords(data, spec, level)?;
    let all_cw = interleave_blocks(&data_cw, spec);
    let mut base = Grid::new(size);
    base.draw_function_patterns(spec.version);
    base.place_codewords(&all_cw);
    let mut best_mask = 0u32;
    let mut best_score = usize::MAX;
    for mask in 0..8u32 {
        base.apply_mask(mask);
        base.draw_format_bits(level, mask);
        let score = base.penalty_score();
        if score < best_score {
            best_score = score;
            best_mask = mask;
        }
        base.apply_mask(mask);
    }
    base.apply_mask(best_mask);
    base.draw_format_bits(level, best_mask);
    Ok(QrMatrix::from_modules(size, base.modules))
}

#[cfg(test)]
mod tests {
    use super::super::qr_versions::SPECS;
    use super::*;

    #[test]
    fn all_160_iso_table_entries_match_grid_capacity() {
        let levels = [
            QrErrorCorrection::Low,
            QrErrorCorrection::Medium,
            QrErrorCorrection::Quartile,
            QrErrorCorrection::High,
        ];
        for (vi, row) in SPECS.iter().enumerate() {
            let v = vi + 1;
            let mut grid = Grid::new(17 + 4 * v);
            grid.draw_function_patterns(v);
            let free_bits = grid.is_fn.iter().filter(|&&f| !f).count();
            let expected_codewords = free_bits / 8;
            for (li, spec) in row.iter().enumerate() {
                assert_eq!(spec.version, v, "version mismatch at v={v} level={:?}", levels[li]);
                assert_eq!(
                    spec.total_codewords(),
                    expected_codewords,
                    "codeword mismatch at v={v} level={:?}",
                    levels[li]
                );
            }
        }
        assert_eq!(SPECS[0][0].max_byte_capacity(), 17);
        assert_eq!(SPECS[9][0].max_byte_capacity(), 271);
        assert_eq!(SPECS[39][0].max_byte_capacity(), 2953);
        assert_eq!(SPECS[39][1].max_byte_capacity(), 2331);
        assert_eq!(SPECS[39][2].max_byte_capacity(), 1663);
        assert_eq!(SPECS[39][3].max_byte_capacity(), 1273);
    }

    #[test]
    fn penalty_rule_3_scores_row_col_and_both_quiet_sides() {
        let mut g = Grid::new(15);
        let both = [
            false, false, false, false, true, false, true, true, true, false, true, false, false,
            false, false,
        ];
        for (i, dark) in both.into_iter().enumerate() {
            g.set_fn(i, 0, dark);
            g.set_fn(14, i, dark);
        }
        assert_eq!(g.penalty_rule_3(), 160);
    }
}
