//! Pure-Rust QR matrix, payload formatters, and barcode bar encoding helpers.

pub use super::code128::BarcodeEncodeError;
use super::{code128, qr_encode};

/// Error returned when a QR payload cannot be encoded within ISO/IEC 18004 Versions 1–40.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrEncodeError {
    /// Payload byte length exceeds Version 40 byte-mode capacity for `level`.
    PayloadTooLarge {
        /// Actual payload length in bytes.
        len: usize,
        /// Maximum supported Version 40 capacity in bytes for `level`.
        max: usize,
        /// Requested error-correction level.
        level: QrErrorCorrection,
    },
}

impl std::fmt::Display for QrEncodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PayloadTooLarge { len, max, level } => write!(
                f,
                "QR payload of {len} bytes exceeds Version 40 capacity of {max} bytes for EC level {}",
                level.as_str()
            ),
        }
    }
}

impl std::error::Error for QrEncodeError {}

/// QR error-correction level token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrErrorCorrection {
    /// ~7% recovery capacity.
    Low,
    /// ~15% recovery capacity.
    #[default]
    Medium,
    /// ~25% recovery capacity.
    Quartile,
    /// ~30% recovery capacity.
    High,
}

impl QrErrorCorrection {
    /// Returns the canonical level token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "L",
            Self::Medium => "M",
            Self::Quartile => "Q",
            Self::High => "H",
        }
    }
}

/// Module rendering shape emitted as `data-shape`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrShape {
    /// Crisp square modules.
    #[default]
    Square,
    /// Rounded modules.
    Rounded,
    /// Circular dot modules.
    Dots,
}

impl QrShape {
    /// Returns the `data-shape` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Rounded => "rounded",
            Self::Dots => "dots",
        }
    }
}

/// Lifecycle state for dynamic QR codes emitted as `data-status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrStatus {
    /// Ready to scan.
    #[default]
    Active,
    /// Loading payload.
    Loading,
    /// Code expired and must refresh.
    Expired,
    /// Successfully scanned.
    Scanned,
}

impl QrStatus {
    /// Returns the `data-status` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Loading => "loading",
            Self::Expired => "expired",
            Self::Scanned => "scanned",
        }
    }
}

/// Expiration timer visual style token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrTimerStyle {
    /// Linear bar indicator.
    #[default]
    Bar,
    /// Circular countdown ring.
    Ring,
}

impl QrTimerStyle {
    /// Returns the `data-timer-style` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Bar => "bar",
            Self::Ring => "ring",
        }
    }
}

/// Namespace for standard QR payload URI formatters.
pub struct QrPayload;

impl QrPayload {
    /// Formats a Wi-Fi configuration QR string with `ZXing` escaping.
    pub fn wifi(ssid: &str, password: &str, security: &str) -> String {
        let sec = escape_wifi_field(security);
        let s = escape_wifi_field(ssid);
        let p = escape_wifi_field(password);
        format!("WIFI:T:{sec};S:{s};P:{p};;")
    }

    /// Formats a minimal vCard 3.0 payload string with RFC 2426 value escaping.
    pub fn vcard(name: &str, phone: &str, email: &str) -> String {
        let n = escape_vcard_value(name);
        let t = escape_vcard_value(phone);
        let e = escape_vcard_value(email);
        format!("BEGIN:VCARD\nVERSION:3.0\nFN:{n}\nTEL:{t}\nEMAIL:{e}\nEND:VCARD")
    }

    /// Formats a `mailto:` URI payload with control-byte stripping and percent encoding.
    pub fn mailto(email: &str, subject: &str) -> String {
        let e = encode_mailto_address(email);
        let s = percent_encode_unreserved(subject);
        format!("mailto:{e}?subject={s}")
    }

    /// Formats an `otpauth://totp/...` URI for authenticator apps.
    pub fn totp(issuer: &str, account: &str, secret: &str) -> String {
        let iss = percent_encode_unreserved(issuer);
        let acc = percent_encode_unreserved(account);
        let sec = sanitize_totp_secret(secret);
        format!("otpauth://totp/{iss}:{acc}?secret={sec}&issuer={iss}")
    }
}

fn escape_wifi_field(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if matches!(ch, '\r' | '\n') {
            continue;
        }
        if matches!(ch, '\\' | ';' | ',' | ':' | '"') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

fn escape_vcard_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push_str("\\n");
            }
            '\n' => out.push_str("\\n"),
            '\\' | ';' | ',' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

fn push_percent_encoded(out: &mut String, byte: u8) {
    use std::fmt::Write;
    let _ = write!(out, "%{byte:02X}");
}

fn percent_encode_unreserved(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        if matches!(b, b'\r' | b'\n') {
            continue;
        }
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            push_percent_encoded(&mut out, b);
        }
    }
    out
}

fn encode_mailto_address(email: &str) -> String {
    let mut out = String::with_capacity(email.len());
    for b in email.bytes() {
        if matches!(b, b'\r' | b'\n') {
            continue;
        }
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'@' | b'+') {
            out.push(char::from(b));
        } else {
            push_percent_encoded(&mut out, b);
        }
    }
    out
}

fn sanitize_totp_secret(secret: &str) -> String {
    let trimmed = secret.trim();
    let body = trimmed.trim_end_matches('=');
    let pad_len = trimmed.len() - body.len();
    let mut out: String = body
        .chars()
        .map(|ch| ch.to_ascii_uppercase())
        .filter(|ch| matches!(ch, 'A'..='Z' | '2'..='7'))
        .collect();
    out.extend(std::iter::repeat_n('=', pad_len));
    out
}

/// Deterministic square boolean module matrix (`size x size`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    /// Module grid dimension.
    pub size: usize,
    modules: Vec<bool>,
}

impl QrMatrix {
    pub(super) const fn from_modules(size: usize, modules: Vec<bool>) -> Self {
        Self { size, modules }
    }

    /// Returns `true` when module `(x, y)` is filled.
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x < self.size && y < self.size {
            self.modules.get(y * self.size + x).copied().unwrap_or(false)
        } else {
            false
        }
    }

    /// Serializes the matrix as a standalone SVG string with a 4-module quiet zone.
    pub fn to_svg(&self, fg: &str, bg: &str) -> String {
        use std::fmt::Write;
        let fg = crate::core::sanitize::escape_xml_attr(fg);
        let bg = crate::core::sanitize::escape_xml_attr(bg);
        let q = 4usize;
        let total = self.size + q * 2;
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {total} {total}\" shape-rendering=\"crispEdges\"><rect width=\"{total}\" height=\"{total}\" fill=\"{bg}\"/>"
        );
        for y in 0..self.size {
            for x in 0..self.size {
                if self.get(x, y) {
                    let rx = x + q;
                    let ry = y + q;
                    let _ = write!(
                        svg,
                        "<rect x=\"{rx}\" y=\"{ry}\" width=\"1\" height=\"1\" fill=\"{fg}\"/>"
                    );
                }
            }
        }
        svg.push_str("</svg>");
        svg
    }
}

/// Encodes `data` into a standards-compliant ISO/IEC 18004 QR Code matrix.
pub fn encode_qr_matrix(data: &[u8], level: QrErrorCorrection) -> Result<QrMatrix, QrEncodeError> {
    qr_encode::encode_qr(data, level)
}

/// Encodes `input` into standards-compliant ISO/IEC 15417 Code 128B `(total_width, bars)`.
pub fn encode_code128_bars(
    input: &str,
) -> Result<(usize, Vec<(usize, usize)>), BarcodeEncodeError> {
    code128::encode_code128_b(input)
}

/// Renders a scannable SVG Code 128B barcode with 10-module quiet zones.
pub fn render_code128_svg(
    input: &str,
    height: u32,
    fg_color: &str,
    bg_color: &str,
) -> Result<String, BarcodeEncodeError> {
    use std::fmt::Write;
    let (code_w, bars) = encode_code128_bars(input)?;
    let fg = crate::core::sanitize::escape_xml_attr(fg_color);
    let bg = crate::core::sanitize::escape_xml_attr(bg_color);
    let quiet = 10usize;
    let total_w = code_w + quiet * 2;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {total_w} {height}\" shape-rendering=\"crispEdges\"><rect width=\"{total_w}\" height=\"{height}\" fill=\"{bg}\"/>"
    );
    for (x, w) in bars {
        let bx = x + quiet;
        let _ = write!(
            svg,
            "<rect x=\"{bx}\" y=\"0\" width=\"{w}\" height=\"{height}\" fill=\"{fg}\"/>"
        );
    }
    svg.push_str("</svg>");
    Ok(svg)
}
