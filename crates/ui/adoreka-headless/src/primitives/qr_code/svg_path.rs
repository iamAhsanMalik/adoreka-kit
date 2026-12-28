//! Compact single-`<path>` SVG geometry builder for QR code matrices.

use std::fmt::Write;

use super::matrix::{QrMatrix, QrShape};

/// Encodes all dark modules of `mat` into a single SVG `<path d="...">` string.
///
/// Square modules are run-length merged horizontally to minimize DOM/VDOM size.
pub(super) fn build_qr_path(mat: &QrMatrix, shape: QrShape, quiet: usize) -> String {
    let s = mat.size;
    let mut d = String::with_capacity(s * s * 2);
    for y in 0..s {
        let py = y + quiet;
        match shape {
            QrShape::Square => write_square_row(&mut d, mat, y, py, quiet),
            QrShape::Rounded => {
                for x in 0..s {
                    if mat.get(x, y) {
                        let px = x + quiet;
                        let _ = write!(
                            d,
                            "M{px}.25 {py}h.5q.25 0 .25 .25v.5q0 .25-.25 .25h-.5q-.25 0-.25-.25v-.5q0-.25 .25-.25z"
                        );
                    }
                }
            }
            QrShape::Dots => {
                for x in 0..s {
                    if mat.get(x, y) {
                        let _ = write!(d, "M{}.5 {py}a.5 .5 0 1 0 0 1a.5 .5 0 1 0 0-1z", x + quiet);
                    }
                }
            }
        }
    }
    d
}

fn write_square_row(d: &mut String, mat: &QrMatrix, y: usize, py: usize, quiet: usize) {
    let s = mat.size;
    let mut x = 0;
    while x < s {
        if !mat.get(x, y) {
            x += 1;
            continue;
        }
        let start = x;
        while x < s && mat.get(x, y) {
            x += 1;
        }
        let len = x - start;
        let _ = write!(d, "M{} {py}h{len}v1h-{len}z", start + quiet);
    }
}
