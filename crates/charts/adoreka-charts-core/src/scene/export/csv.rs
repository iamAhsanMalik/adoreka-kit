//! RFC-4180 CSV export with OWASP formula-injection guarding.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use super::super::ir::{HitMode, SceneIr};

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

fn unique_header(name: &str, occ: usize, used: &mut HashSet<String>) -> String {
    if occ == 0 && !used.contains(name) {
        let h = name.to_string();
        used.insert(h.clone());
        return h;
    }
    let mut n = occ.saturating_add(1).max(2);
    loop {
        let candidate = format!("{name} ({n})");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n = n.saturating_add(1);
    }
}

fn has_per_bucket_names(scene: &SceneIr) -> bool {
    let Some(first) = scene.hit_buckets.first() else {
        return false;
    };
    if first.rows.len() != 1 || scene.hit_buckets.iter().any(|b| b.rows.len() > 1) {
        return false;
    }
    let first_name = first.rows[0].name.as_ref();
    if scene.hit_buckets.len() == 1 {
        return matches!(scene.hit_mode, HitMode::PolarSlice | HitMode::PolarRing)
            && first_name == first.label.as_str();
    }
    scene
        .hit_buckets
        .iter()
        .skip(1)
        .any(|b| b.rows.first().is_some_and(|r| r.name.as_ref() != first_name))
}

/// Exports the compiled [`SceneIr`]'s data buckets into an RFC-4180 CSV string (with `\n`
/// line endings for compatibility with existing callers).
///
/// String headers and category labels are guarded against spreadsheet formula injection
/// (OWASP CWE-1236) by prefixing `'` before leading `=`, `@`, `\t`, `\r`, or non-numeric
/// `+`/`-` (including after leading whitespace). Numeric value cells are emitted unquoted.
/// Duplicate series names within a bucket are disambiguated with `" (2)"`, `" (3)"`, etc.
#[must_use]
pub fn to_csv_string(scene: &SceneIr) -> String {
    if scene.hit_buckets.is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(scene.hit_buckets.len() * 48);
    out.push_str("Category");
    if has_per_bucket_names(scene) {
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
        return out;
    }
    write_series_matrix(&mut out, scene);
    out
}

fn write_series_matrix(out: &mut String, scene: &SceneIr) {
    let mut columns: Vec<String> = Vec::new();
    let mut col_index: HashMap<(&str, usize), usize> = HashMap::new();
    let mut used_headers: HashSet<String> = HashSet::new();
    let mut seen_in_bucket: HashMap<&str, usize> = HashMap::new();

    for b in &scene.hit_buckets {
        seen_in_bucket.clear();
        for r in &b.rows {
            let name = r.name.as_ref();
            let occ = seen_in_bucket.entry(name).or_insert(0);
            let key = (name, *occ);
            *occ += 1;
            if let Entry::Vacant(e) = col_index.entry(key) {
                let header = unique_header(name, key.1, &mut used_headers);
                let idx = columns.len();
                columns.push(header);
                e.insert(idx);
            }
        }
    }

    for col in &columns {
        out.push(',');
        push_csv_escaped(out, col);
    }
    out.push('\n');

    let mut row_vals: Vec<Option<f64>> = vec![None; columns.len()];
    for b in &scene.hit_buckets {
        push_csv_escaped(out, &b.label);
        row_vals.fill(None);
        seen_in_bucket.clear();
        for r in &b.rows {
            let name = r.name.as_ref();
            let occ = seen_in_bucket.entry(name).or_insert(0);
            let key = (name, *occ);
            *occ += 1;
            if let Some(&idx) = col_index.get(&key)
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
