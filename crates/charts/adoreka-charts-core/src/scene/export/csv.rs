//! RFC-4180 CSV export with OWASP formula-injection guarding.

use std::fmt::Write as _;

use super::super::ir::SceneIr;

#[inline]
fn push_csv_escaped(out: &mut String, input: &str) {
    let trimmed = input.trim_start();
    let first_raw = input.as_bytes().first().copied();
    let first_trim = trimmed.as_bytes().first().copied();
    let needs_formula_guard = matches!(first_raw, Some(b'=' | b'@' | b'\t' | b'\r' | b'\n'))
        || matches!(first_trim, Some(b'=' | b'@'))
        || (matches!(first_raw, Some(b'+' | b'-'))
            && !input.trim().parse::<f64>().is_ok_and(f64::is_finite))
        || (matches!(first_trim, Some(b'+' | b'-'))
            && !trimmed.parse::<f64>().is_ok_and(f64::is_finite));

    let needs_quote = needs_formula_guard || input.contains([',', '"', '\n', '\r']);
    if needs_quote {
        out.push('"');
        if needs_formula_guard {
            out.push('\'');
        }
        let mut last = 0;
        for (i, b) in input.bytes().enumerate() {
            if b == b'"' {
                out.push_str(&input[last..i]);
                out.push_str("\"\"");
                last = i + 1;
            }
        }
        out.push_str(&input[last..]);
        out.push('"');
    } else {
        out.push_str(input);
    }
}

/// Exports the compiled [`SceneIr`]'s data buckets into an RFC-4180 CSV string.
///
/// String headers and category labels are guarded against spreadsheet formula injection
/// (OWASP CWE-1236) by prefixing `'` before leading `=`, `@`, `\t`, `\r`, or non-numeric
/// `+`/`-` (including after leading whitespace). Numeric value cells are emitted unquoted.
#[must_use]
pub fn to_csv_string(scene: &SceneIr) -> String {
    let Some(first) = scene.hit_buckets.first() else {
        return String::new();
    };
    let mut out = String::with_capacity(scene.hit_buckets.len() * 48);
    out.push_str("Category");
    let has_per_bucket_names =
        first.rows.len() == 1
            && scene.hit_buckets.iter().all(|b| b.rows.len() <= 1)
            && scene.hit_buckets.iter().skip(1).any(|b| {
                b.rows.first().map(|r| r.name.as_ref()) != Some(first.rows[0].name.as_ref())
            });
    if has_per_bucket_names {
        out.push_str(",Value\n");
        for b in &scene.hit_buckets {
            push_csv_escaped(&mut out, &b.label);
            out.push(',');
            if let Some(r) = b.rows.first()
                && r.raw.is_finite()
            {
                let _ = write!(out, "{}", r.raw);
            }
            out.push('\n');
        }
    } else {
        let mut columns: Vec<&str> = Vec::new();
        let mut col_index: std::collections::HashMap<&str, usize> =
            std::collections::HashMap::new();
        for b in &scene.hit_buckets {
            for r in &b.rows {
                let name = r.name.as_ref();
                col_index.entry(name).or_insert_with(|| {
                    let idx = columns.len();
                    columns.push(name);
                    idx
                });
            }
        }
        for col in &columns {
            out.push(',');
            push_csv_escaped(&mut out, col);
        }
        out.push('\n');
        let mut row_vals: Vec<Option<f64>> = vec![None; columns.len()];
        for b in &scene.hit_buckets {
            push_csv_escaped(&mut out, &b.label);
            row_vals.fill(None);
            for r in &b.rows {
                if let Some(&idx) = col_index.get(r.name.as_ref())
                    && row_vals[idx].is_none()
                    && r.raw.is_finite()
                {
                    row_vals[idx] = Some(r.raw);
                }
            }
            for val in &row_vals {
                out.push(',');
                if let Some(v) = val {
                    let _ = write!(out, "{v}");
                }
            }
            out.push('\n');
        }
    }
    out
}
