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

/// Escapes a single CSV field according to RFC 4180 rules.
pub fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// Encodes `data` as an RFC 4180 UTF-8 CSV string.
pub fn to_csv(data: &ExportData) -> String {
    let mut out = data.headers.iter().map(|h| csv_field(h)).collect::<Vec<_>>().join(",");
    out.push('\n');
    for row in &data.rows {
        out.push_str(&row.iter().map(|cell| csv_field(cell)).collect::<Vec<_>>().join(","));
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
