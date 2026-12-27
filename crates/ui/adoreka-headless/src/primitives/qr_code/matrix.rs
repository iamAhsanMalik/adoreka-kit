//! Pure-Rust QR matrix, payload formatters, and barcode bar encoding helpers.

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
    /// Returns `true` when module `(x, y)` is filled.
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x < self.size && y < self.size {
            self.modules.get(y * self.size + x).copied().unwrap_or(false)
        } else {
            false
        }
    }

    /// Serializes the matrix as a standalone SVG string.
    pub fn to_svg(&self, fg: &str, bg: &str) -> String {
        use std::fmt::Write;
        let s = self.size;
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {s} {s}\" shape-rendering=\"crispEdges\"><rect width=\"{s}\" height=\"{s}\" fill=\"{bg}\"/>"
        );
        for y in 0..s {
            for x in 0..s {
                if self.get(x, y) {
                    let _ = write!(
                        svg,
                        "<rect x=\"{x}\" y=\"{y}\" width=\"1\" height=\"1\" fill=\"{fg}\"/>"
                    );
                }
            }
        }
        svg.push_str("</svg>");
        svg
    }
}

/// Builds a deterministic 21×21 matrix with standard finder patterns and data bits derived from `data`.
pub fn encode_qr_matrix(data: &[u8], level: QrErrorCorrection) -> QrMatrix {
    const SIZE: usize = 21;
    let mut modules = vec![false; SIZE * SIZE];
    let mut set = |x: usize, y: usize, val: bool| {
        if x < SIZE
            && y < SIZE
            && let Some(cell) = modules.get_mut(y * SIZE + x)
        {
            *cell = val;
        }
    };
    for (ox, oy) in [(0, 0), (SIZE - 7, 0), (0, SIZE - 7)] {
        for dy in 0..7 {
            for dx in 0..7 {
                let border = dx == 0 || dx == 6 || dy == 0 || dy == 6;
                let center = (2..=4).contains(&dx) && (2..=4).contains(&dy);
                set(ox + dx, oy + dy, border || center);
            }
        }
    }
    let mut seed = u64::from(match level {
        QrErrorCorrection::Low => 1u8,
        QrErrorCorrection::Medium => 2,
        QrErrorCorrection::Quartile => 3,
        QrErrorCorrection::High => 4,
    })
    .wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for b in data {
        seed = seed.rotate_left(7) ^ u64::from(*b).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    }
    for y in 0..SIZE {
        for x in 0..SIZE {
            let in_finder = (y < 8 && !(8..SIZE - 8).contains(&x)) || (x < 8 && y >= SIZE - 8);
            if !in_finder {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                set(x, y, (seed >> 63) == 1);
            }
        }
    }
    QrMatrix { size: SIZE, modules }
}

/// Encodes `input` bytes into `(total_width, [(x, width), ...])` bar segments.
pub fn encode_code128_bars(input: &str) -> (usize, Vec<(usize, usize)>) {
    let mut bars = vec![(0usize, 2usize), (3, 1), (5, 2)];
    let mut x = 8usize;
    for b in input.bytes() {
        let w1 = ((b & 0x03) + 1) as usize;
        let s1 = (((b >> 2) & 0x01) + 1) as usize;
        let w2 = (((b >> 3) & 0x01) + 1) as usize;
        bars.push((x, w1));
        x += w1 + s1;
        bars.push((x, w2));
        x += w2 + 1;
    }
    bars.push((x, 2));
    x += 3;
    (x, bars)
}

/// Renders a simple deterministic SVG barcode from [`encode_code128_bars`].
pub fn render_code128_svg(input: &str, height: u32, fg_color: &str, bg_color: &str) -> String {
    use std::fmt::Write;
    let (total_w, bars) = encode_code128_bars(input);
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {total_w} {height}\"><rect width=\"{total_w}\" height=\"{height}\" fill=\"{bg_color}\"/>"
    );
    for (x, w) in bars {
        let _ = write!(
            svg,
            "<rect x=\"{x}\" y=\"0\" width=\"{w}\" height=\"{height}\" fill=\"{fg_color}\"/>"
        );
    }
    svg.push_str("</svg>");
    svg
}
