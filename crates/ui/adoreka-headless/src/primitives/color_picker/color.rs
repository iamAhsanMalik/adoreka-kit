//! Pure-Rust HSV ↔ sRGB/Hex conversion utilities.

/// Color represented in hue (`0..=360`), saturation (`0..=1`), and value (`0..=1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HsvColor {
    /// Hue angle in degrees `[0.0, 360.0]`.
    pub h: f64,
    /// Saturation `[0.0, 1.0]`.
    pub s: f64,
    /// Value / brightness `[0.0, 1.0]`.
    pub v: f64,
}

impl Default for HsvColor {
    fn default() -> Self {
        Self { h: 210.0, s: 0.75, v: 0.9 }
    }
}

impl HsvColor {
    /// Constructs a clamped [`HsvColor`].
    #[must_use]
    pub fn new(h: f64, s: f64, v: f64) -> Self {
        Self {
            h: if h.is_finite() { h.rem_euclid(360.0) } else { 0.0 },
            s: if s.is_finite() { s.clamp(0.0, 1.0) } else { 0.0 },
            v: if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 },
        }
    }

    /// Converts this HSV color to 8-bit `(r, g, b)`.
    pub fn to_rgb(self) -> (u8, u8, u8) {
        let c = self.v * self.s;
        let hp = (self.h.rem_euclid(360.0)) / 60.0;
        let x = c * (1.0 - ((hp % 2.0) - 1.0).abs());
        let (r1, g1, b1) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = self.v - c;
        let ch = |u: f64| ((u + m).clamp(0.0, 1.0) * 255.0).round() as u8;
        (ch(r1), ch(g1), ch(b1))
    }

    /// Converts this HSV color to lowercase `#rrggbb` hex notation.
    pub fn to_hex(self) -> String {
        let (r, g, b) = self.to_rgb();
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    /// Converts 8-bit sRGB `(r, g, b)` to [`HsvColor`].
    #[must_use]
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        let rf = f64::from(r) / 255.0;
        let gf = f64::from(g) / 255.0;
        let bf = f64::from(b) / 255.0;
        let max = rf.max(gf).max(bf);
        let min = rf.min(gf).min(bf);
        let delta = max - min;
        let h = if delta <= f64::EPSILON {
            0.0
        } else if (max - rf).abs() <= f64::EPSILON {
            60.0 * (((gf - bf) / delta).rem_euclid(6.0))
        } else if (max - gf).abs() <= f64::EPSILON {
            60.0 * (((bf - rf) / delta) + 2.0)
        } else {
            60.0 * (((rf - gf) / delta) + 4.0)
        };
        let s = if max <= f64::EPSILON { 0.0 } else { delta / max };
        Self::new(h, s, max)
    }
}
