//! Pure-Rust panic-free CSV/TSV/semicolon/pipe and flat JSON array-of-objects parser.

use std::collections::BTreeSet;

/// Safety cap on parsed rows inside WASM Data Studio.
pub const MAX_STUDIO_ROWS: usize = 5_000;

/// Detected input serialization format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataFormat {
    Csv,
    Tsv,
    SemicolonCsv,
    PipeCsv,
    Json,
}

impl DataFormat {
    /// Human-readable format badge label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Csv => "CSV",
            Self::Tsv => "TSV",
            Self::SemicolonCsv => "CSV (;)",
            Self::PipeCsv => "CSV (|)",
            Self::Json => "JSON",
        }
    }
}

/// Normalized tabular dataset produced from raw pasted text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataTable {
    pub format: DataFormat,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub truncated: bool,
}

/// Auto-detects JSON vs delimited input and parses into a [`DataTable`].
pub fn parse_table(raw: &str, has_header: bool) -> Result<DataTable, String> {
    let input = raw.strip_prefix('\u{feff}').unwrap_or(raw).trim();
    if input.is_empty() {
        return Err("Paste CSV, TSV, or JSON data, or pick a sample preset.".to_owned());
    }
    if input.starts_with('[') {
        parse_flat_json_array(input)
    } else {
        parse_delimited(input, has_header)
    }
}

fn detect_delimiter(first_line: &str) -> (char, DataFormat) {
    let mut in_quotes = false;
    let (mut c, mut t, mut s, mut p) = (0usize, 0usize, 0usize, 0usize);
    for ch in first_line.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => c += 1,
            '\t' if !in_quotes => t += 1,
            ';' if !in_quotes => s += 1,
            '|' if !in_quotes => p += 1,
            _ => {}
        }
    }
    if t >= c && t >= s && t >= p && t > 0 {
        ('\t', DataFormat::Tsv)
    } else if s >= c && s >= p && s > 0 {
        (';', DataFormat::SemicolonCsv)
    } else if p >= c && p > 0 {
        ('|', DataFormat::PipeCsv)
    } else {
        (',', DataFormat::Csv)
    }
}

fn parse_delimited(input: &str, has_header: bool) -> Result<DataTable, String> {
    let first = input.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let (delim, format) = detect_delimiter(first);
    let mut parsed: Vec<Vec<String>> = Vec::new();
    let mut truncated = false;

    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if parsed.len() > MAX_STUDIO_ROWS {
            truncated = true;
            break;
        }
        parsed.push(split_delimited_line(line, delim));
    }
    if parsed.is_empty() {
        return Err("No non-empty rows found.".to_owned());
    }

    let (headers, rows) = if has_header {
        let h = parsed.remove(0);
        (h, parsed)
    } else {
        let cols = parsed.first().map_or(0, Vec::len);
        let h = (1..=cols).map(|i| format!("Column {i}")).collect();
        (h, parsed)
    };
    Ok(DataTable { format, headers, rows, truncated })
}

fn split_delimited_line(line: &str, delim: char) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            if in_quotes && chars.peek() == Some(&'"') {
                cur.push('"');
                let _ = chars.next();
            } else {
                in_quotes = !in_quotes;
            }
        } else if ch == delim && !in_quotes {
            cells.push(cur.trim().to_owned());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    cells.push(cur.trim().to_owned());
    cells
}

fn parse_flat_json_array(input: &str) -> Result<DataTable, String> {
    let inner = input
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| "JSON input must be an array of flat objects.".to_owned())?;
    let mut objects = Vec::new();
    let mut depth = 0usize;
    let mut start = None::<usize>;
    let mut in_str = false;
    let mut escaped = false;

    for (idx, ch) in inner.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => {
                if depth == 0 {
                    start = Some(idx + 1);
                }
                depth += 1;
            }
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0
                    && let Some(s) = start.take()
                {
                    objects.push(&inner[s..idx]);
                }
            }
            _ => {}
        }
    }
    if objects.is_empty() {
        return Err("No JSON objects found inside array.".to_owned());
    }

    let mut headers = Vec::new();
    let mut seen = BTreeSet::new();
    let mut maps = Vec::new();
    let mut truncated = false;
    for obj in objects {
        if maps.len() >= MAX_STUDIO_ROWS {
            truncated = true;
            break;
        }
        let pairs = parse_object_pairs(obj);
        for (k, _) in &pairs {
            if seen.insert(k.clone()) {
                headers.push(k.clone());
            }
        }
        maps.push(pairs);
    }
    let rows = maps
        .into_iter()
        .map(|pairs| {
            headers
                .iter()
                .map(|h| {
                    pairs.iter().find(|(k, _)| k == h).map_or_else(String::new, |(_, v)| v.clone())
                })
                .collect()
        })
        .collect();
    Ok(DataTable { format: DataFormat::Json, headers, rows, truncated })
}

fn parse_object_pairs(obj: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in split_delimited_line(obj, ',') {
        if let Some((k, v)) = part.split_once(':') {
            let key = k.trim().trim_matches('"').to_owned();
            let val = v.trim().trim_matches('"').to_owned();
            if !key.is_empty() {
                out.push((key, val));
            }
        }
    }
    out
}
