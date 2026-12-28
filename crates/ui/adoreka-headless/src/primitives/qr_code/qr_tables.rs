//! Pure-Rust ISO/IEC 18004 QR Code encoder helpers (Byte mode, Versions 1–40, EC L/M/Q/H).

use super::matrix::{QrEncodeError, QrErrorCorrection};
use super::qr_versions::{SPECS, VersionSpec};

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

pub(super) fn select_spec(
    len: usize,
    level: QrErrorCorrection,
) -> Result<VersionSpec, QrEncodeError> {
    let li = level_index(level);
    let mut max = 0usize;
    for row in &SPECS {
        if let Some(&spec) = row.get(li) {
            max = spec.max_byte_capacity();
            if len <= max {
                return Ok(spec);
            }
        }
    }
    Err(QrEncodeError::PayloadTooLarge { len, max, level })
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

pub(super) fn encode_data_codewords(
    data: &[u8],
    spec: VersionSpec,
    level: QrErrorCorrection,
) -> Result<Vec<u8>, QrEncodeError> {
    let max_payload = spec.max_byte_capacity();
    if data.len() > max_payload {
        return Err(QrEncodeError::PayloadTooLarge { len: data.len(), max: max_payload, level });
    }
    let cap = spec.total_data_codewords();
    let count_bits = spec.count_bits();
    let mut bits = Vec::with_capacity(cap * 8);
    let push_bits = |out: &mut Vec<bool>, val: usize, count: usize| {
        for i in (0..count).rev() {
            out.push(((val >> i) & 1) == 1);
        }
    };
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, data.len(), count_bits);
    for &b in data {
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
    Ok(codewords)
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
