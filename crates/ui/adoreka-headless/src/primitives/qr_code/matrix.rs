//! Pure-Rust QR matrix, payload formatters, and barcode bar encoding helpers.

use super::{code128, qr_encode};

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
    /// Formats a Wi-Fi configuration QR string.
    pub fn wifi(ssid: &str, password: &str, security: &str) -> String {
        format!("WIFI:T:{security};S:{ssid};P:{password};;")
    }

    /// Formats a minimal vCard 3.0 payload string.
    pub fn vcard(name: &str, phone: &str, email: &str) -> String {
        format!("BEGIN:VCARD\nVERSION:3.0\nFN:{name}\nTEL:{phone}\nEMAIL:{email}\nEND:VCARD")
    }

    /// Formats a `mailto:` URI payload.
    pub fn mailto(email: &str, subject: &str) -> String {
        format!("mailto:{email}?subject={subject}")
    }

    /// Formats an `otpauth://totp/...` URI for authenticator apps.
    pub fn totp(issuer: &str, account: &str, secret: &str) -> String {
        format!("otpauth://totp/{issuer}:{account}?secret={secret}&issuer={issuer}")
    }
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
pub fn encode_qr_matrix(data: &[u8], level: QrErrorCorrection) -> QrMatrix {
    qr_encode::encode_qr(data, level)
}

/// Encodes `input` into standards-compliant ISO/IEC 15417 Code 128B `(total_width, bars)`.
pub fn encode_code128_bars(input: &str) -> (usize, Vec<(usize, usize)>) {
    code128::encode_code128_b(input)
}

/// Renders a scannable SVG Code 128B barcode with 10-module quiet zones.
pub fn render_code128_svg(input: &str, height: u32, fg_color: &str, bg_color: &str) -> String {
    use std::fmt::Write;
    let fg = crate::core::sanitize::escape_xml_attr(fg_color);
    let bg = crate::core::sanitize::escape_xml_attr(bg_color);
    let (code_w, bars) = encode_code128_bars(input);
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
    svg
}
