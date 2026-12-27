//! Pure-Rust RFC 4180 CSV export encoders and format metadata.

/// Projected tabular dataset ready for encoding into CSV, XLSX, or PDF.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ExportData {
    /// Column header labels.
    pub headers: Vec<String>,
    /// Projected string rows.
    pub rows: Vec<Vec<String>>,
    /// Human-readable document or sheet title.
    pub title: String,
}

/// Supported grid export formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    /// Comma-separated values (RFC 4180, always available client-side).
    Csv,
    /// Microsoft Excel OOXML workbook (`.xlsx`).
    Xlsx,
    /// Portable Document Format (`.pdf`).
    Pdf,
}

impl ExportFormat {
    /// Returns the lowercase file extension without a leading dot.
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Xlsx => "xlsx",
            Self::Pdf => "pdf",
        }
    }

    /// Returns the standard MIME content type for this format.
    pub const fn mime(self) -> &'static str {
        match self {
            Self::Csv => "text/csv",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Pdf => "application/pdf",
        }
    }
}

fn needs_formula_guard(value: &str) -> bool {
    let Some(first) = value.chars().next() else {
        return false;
    };
    match first {
        '=' | '@' | '\t' | '\r' => true,
        '+' | '-' => value.trim().parse::<f64>().is_err(),
        _ => false,
    }
}

/// Escapes a single CSV field according to RFC 4180 rules and neutralizes CWE-1236
/// spreadsheet formula-injection payloads (`=`, `+`, `-`, `@`, `\t`, `\r`).
pub fn csv_field(value: &str) -> String {
    let guarded = needs_formula_guard(value);
    let needs_quote = value.contains([',', '"', '\n', '\r']);
    if !guarded && !needs_quote {
        return value.to_string();
    }
    let mut out = String::with_capacity(value.len() + usize::from(guarded) + 4);
    push_csv_field(&mut out, value);
    out
}

fn push_csv_field(out: &mut String, value: &str) {
    let guarded = needs_formula_guard(value);
    let needs_quote = value.contains([',', '"', '\n', '\r']);
    if needs_quote {
        out.push('"');
    }
    if guarded {
        out.push('\'');
    }
    if needs_quote {
        for ch in value.chars() {
            if ch == '"' {
                out.push('"');
            }
            out.push(ch);
        }
        out.push('"');
    } else {
        out.push_str(value);
    }
}

/// Encodes `data` as an RFC 4180 UTF-8 CSV string using a single pre-sized buffer.
pub fn to_csv(data: &ExportData) -> String {
    let estimated_cols = data.headers.len().max(1);
    let mut out = String::with_capacity((data.rows.len() + 1) * estimated_cols * 12);
    for (idx, h) in data.headers.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        push_csv_field(&mut out, h);
    }
    out.push('\n');
    for row in &data.rows {
        for (idx, cell) in row.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            push_csv_field(&mut out, cell);
        }
        out.push('\n');
    }
    out
}

/// Encodes `data` as RFC 4180 UTF-8 CSV bytes.
pub fn to_csv_bytes(data: &ExportData) -> Vec<u8> {
    to_csv(data).into_bytes()
}

/// Projects a full filtered slice of rows into an [`ExportData`] payload.
pub fn project_export_data<T>(
    title: impl Into<String>,
    headers: Vec<String>,
    rows: &[T],
    project_row: impl Fn(&T) -> Vec<String>,
) -> ExportData {
    ExportData { title: title.into(), headers, rows: rows.iter().map(project_row).collect() }
}
