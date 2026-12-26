//! Pure-Rust QR/Barcode matrix helpers and accessible RSX primitives.

mod components;
mod matrix;

pub use components::{
    Actions, ActionsProps, Barcode, BarcodeProps, Caption, CaptionProps, Frame, FrameProps,
    Overlay, OverlayProps, Root, RootProps, SecretKey, SecretKeyProps, StatusOverlay,
    StatusOverlayProps, Timer, TimerProps,
};
pub use matrix::{
    QrErrorCorrection, QrMatrix, QrPayload, QrShape, QrStatus, QrTimerStyle, encode_code128_bars,
    encode_qr_matrix, render_code128_svg,
};
