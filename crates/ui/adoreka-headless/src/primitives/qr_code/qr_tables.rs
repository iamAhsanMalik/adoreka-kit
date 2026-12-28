//! Pure-Rust ISO/IEC 18004 QR Code encoder (Byte mode, Versions 1–10, EC L/M/Q/H).

use super::matrix::QrErrorCorrection;

#[derive(Clone, Copy)]
pub(super) struct VersionSpec {
    pub version: usize,
    ec_per_block: usize,
    blocks_g1: usize,
    data_g1: usize,
    blocks_g2: usize,
    data_g2: usize,
}

impl VersionSpec {
    const fn total_data_codewords(self) -> usize {
        self.blocks_g1 * self.data_g1 + self.blocks_g2 * self.data_g2
    }
}

const fn vs(
    version: usize,
    ec_per_block: usize,
    blocks_g1: usize,
    data_g1: usize,
    blocks_g2: usize,
    data_g2: usize,
) -> VersionSpec {
    VersionSpec { version, ec_per_block, blocks_g1, data_g1, blocks_g2, data_g2 }
}

// ISO/IEC 18004 Table 9: Versions 1..=10 for [Low, Medium, Quartile, High].
const SPECS: [[VersionSpec; 4]; 10] = [
    [vs(1, 7, 1, 19, 0, 0), vs(1, 10, 1, 16, 0, 0), vs(1, 13, 1, 13, 0, 0), vs(1, 17, 1, 9, 0, 0)],
    [
        vs(2, 10, 1, 34, 0, 0),
        vs(2, 16, 1, 28, 0, 0),
        vs(2, 22, 1, 22, 0, 0),
        vs(2, 28, 1, 16, 0, 0),
    ],
    [
        vs(3, 15, 1, 55, 0, 0),
        vs(3, 26, 1, 44, 0, 0),
        vs(3, 18, 2, 17, 0, 0),
        vs(3, 22, 2, 13, 0, 0),
    ],
    [vs(4, 20, 1, 80, 0, 0), vs(4, 18, 2, 32, 0, 0), vs(4, 26, 2, 24, 0, 0), vs(4, 16, 4, 9, 0, 0)],
    [
        vs(5, 26, 1, 108, 0, 0),
        vs(5, 24, 2, 43, 0, 0),
        vs(5, 18, 2, 15, 2, 16),
        vs(5, 22, 2, 11, 2, 12),
    ],
    [
        vs(6, 18, 2, 68, 0, 0),
        vs(6, 16, 4, 27, 0, 0),
        vs(6, 24, 4, 19, 0, 0),
        vs(6, 28, 4, 15, 0, 0),
    ],
    [
        vs(7, 20, 2, 78, 0, 0),
        vs(7, 18, 4, 31, 0, 0),
        vs(7, 18, 2, 14, 4, 15),
        vs(7, 26, 4, 13, 1, 14),
    ],
    [
        vs(8, 24, 2, 97, 0, 0),
        vs(8, 22, 2, 38, 2, 39),
        vs(8, 22, 4, 18, 2, 19),
        vs(8, 26, 4, 14, 2, 15),
    ],
    [
        vs(9, 30, 2, 116, 0, 0),
        vs(9, 22, 3, 36, 2, 37),
        vs(9, 20, 4, 16, 4, 17),
        vs(9, 24, 4, 12, 4, 13),
    ],
    [
        vs(10, 18, 2, 68, 2, 69),
        vs(10, 26, 4, 43, 1, 44),
        vs(10, 24, 6, 19, 2, 20),
        vs(10, 28, 6, 15, 2, 16),
    ],
];

pub(super) const ALIGN_CENTERS: [&[usize]; 10] = [
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
];

const fn level_index(level: QrErrorCorrection) -> usize {
    match level {
        QrErrorCorrection::Low => 0,
        QrErrorCorrection::Medium => 1,
        QrErrorCorrection::Quartile => 2,
        QrErrorCorrection::High => 3,
    }
}

pub(super) const fn format_ec_bits(level: QrErrorCorrection) -> u32 {
    match level {
        QrErrorCorrection::Low => 0b01,
        QrErrorCorrection::Medium => 0b00,
        QrErrorCorrection::Quartile => 0b11,
        QrErrorCorrection::High => 0b10,
    }
}

pub(super) fn select_spec(len: usize, level: QrErrorCorrection) -> VersionSpec {
    let li = level_index(level);
    for row in &SPECS {
        if let Some(&spec) = row.get(li) {
            let count_bits = if spec.version <= 9 { 8 } else { 16 };
            let needed_bytes = (4 + count_bits + len * 8).div_ceil(8);
            if needed_bytes <= spec.total_data_codewords() {
                return spec;
            }
        }
    }
    SPECS
        .last()
        .and_then(|row| row.get(li).or_else(|| row.first()))
        .copied()
        .unwrap_or(vs(10, 26, 4, 43, 1, 44))
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut res = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            res ^= a;
        }
        let hi = (a & 0x80) != 0;
        a <<= 1;
        if hi {
            a ^= 0x1D;
        }
        b >>= 1;
    }
    res
}

fn rs_remainder(data: &[u8], ec_len: usize) -> Vec<u8> {
    let mut poly = vec![0u8; ec_len];
    if let Some(last) = poly.last_mut() {
        *last = 1;
    }
    let mut root = 1u8;
    for _ in 0..ec_len {
        for j in 0..ec_len {
            let next = poly.get(j + 1).copied().unwrap_or(0);
            if let Some(slot) = poly.get_mut(j) {
                *slot = gf_mul(*slot, root) ^ next;
            }
        }
        root = gf_mul(root, 0x02);
    }
    let mut rem = vec![0u8; ec_len];
    for &b in data {
        let factor = b ^ rem.first().copied().unwrap_or(0);
        rem.rotate_left(1);
        if let Some(last) = rem.last_mut() {
            *last = 0;
        }
        for (r, &g) in rem.iter_mut().zip(poly.iter()) {
            *r ^= gf_mul(g, factor);
        }
    }
    rem
}

pub(super) fn encode_data_codewords(data: &[u8], spec: VersionSpec) -> Vec<u8> {
    let cap = spec.total_data_codewords();
    let count_bits = if spec.version <= 9 { 8 } else { 16 };
    let max_payload = cap.saturating_sub(if count_bits == 8 { 2 } else { 3 });
    let payload = data.get(..data.len().min(max_payload)).unwrap_or(data);
    let mut bits = Vec::with_capacity(cap * 8);
    let push_bits = |out: &mut Vec<bool>, val: usize, count: usize| {
        for i in (0..count).rev() {
            out.push(((val >> i) & 1) == 1);
        }
    };
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, payload.len(), count_bits);
    for &b in payload {
        push_bits(&mut bits, usize::from(b), 8);
    }
    let rem_bits = (cap * 8).saturating_sub(bits.len());
    bits.extend(std::iter::repeat_n(false, rem_bits.min(4)));
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }
    let mut codewords = Vec::with_capacity(cap);
    for chunk in bits.chunks(8) {
        let mut byte = 0u8;
        for &bit in chunk {
            byte = (byte << 1) | u8::from(bit);
        }
        codewords.push(byte);
    }
    let mut pi = 0usize;
    while codewords.len() < cap {
        codewords.push(if (pi & 1) == 0 { 0xEC } else { 0x11 });
        pi += 1;
    }
    codewords
}

pub(super) fn interleave_blocks(data_cw: &[u8], spec: VersionSpec) -> Vec<u8> {
    let mut data_blocks = Vec::with_capacity(spec.blocks_g1 + spec.blocks_g2);
    let mut ec_blocks = Vec::with_capacity(spec.blocks_g1 + spec.blocks_g2);
    let mut offset = 0usize;
    for (count, len) in [(spec.blocks_g1, spec.data_g1), (spec.blocks_g2, spec.data_g2)] {
        for _ in 0..count {
            let end = (offset + len).min(data_cw.len());
            let block = data_cw.get(offset..end).unwrap_or(&[]);
            data_blocks.push(block.to_vec());
            ec_blocks.push(rs_remainder(block, spec.ec_per_block));
            offset = end;
        }
    }
    let max_data = spec.data_g1.max(spec.data_g2);
    let mut out =
        Vec::with_capacity(data_cw.len() + (spec.blocks_g1 + spec.blocks_g2) * spec.ec_per_block);
    for i in 0..max_data {
        for blk in &data_blocks {
            if let Some(&b) = blk.get(i) {
                out.push(b);
            }
        }
    }
    for i in 0..spec.ec_per_block {
        for blk in &ec_blocks {
            if let Some(&b) = blk.get(i) {
                out.push(b);
            }
        }
    }
    out
}
