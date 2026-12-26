//! Accessible RSX components for `qr_code` primitives (pure RSX `<svg>`, zero raw HTML).

use dioxus::prelude::*;

use super::matrix::{
    QrErrorCorrection, QrShape, QrStatus, QrTimerStyle, encode_code128_bars, encode_qr_matrix,
};

#[derive(Clone)]
struct QrCtx {
    value: String,
    level: QrErrorCorrection,
    shape: QrShape,
    status: QrStatus,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Payload string encoded into the matrix.
    pub value: String,
    /// Error-correction level.
    #[props(default)]
    pub level: QrErrorCorrection,
    /// Module shape token.
    #[props(default)]
    pub shape: QrShape,
    /// Current dynamic status token.
    #[props(default)]
    pub status: QrStatus,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child frame, overlay, caption, timer, and action slots.
    pub children: Element,
}

/// Top-level QR code container.
#[component]
pub fn Root(props: RootProps) -> Element {
    use_context_provider(|| QrCtx {
        value: props.value,
        level: props.level,
        shape: props.shape,
        status: props.status,
    });
    rsx! {
        div {
            "data-slot": "qr-code",
            "data-level": props.level.as_str(),
            "data-shape": props.shape.as_str(),
            "data-status": props.status.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Frame`].
#[derive(Props, Clone, PartialEq)]
pub struct FrameProps {
    /// Accessible description of the QR code.
    #[props(default = "QR code".to_string())]
    pub aria_label: String,
    /// Optional inner overlay elements.
    #[props(default)]
    pub children: Element,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Pure RSX SVG QR matrix frame (`role="img"`).
#[component]
pub fn Frame(props: FrameProps) -> Element {
    let ctx = use_context::<QrCtx>();
    let matrix = encode_qr_matrix(ctx.value.as_bytes(), ctx.level);
    let s = matrix.size;
    let rx = match ctx.shape {
        QrShape::Square => "0",
        QrShape::Rounded => "0.25",
        QrShape::Dots => "0.5",
    };
    rsx! {
        div {
            "data-slot": "qr-frame",
            ..props.attributes,
            svg {
                role: "img",
                "aria-label": "{props.aria_label}",
                view_box: "0 0 {s} {s}",
                fill: "currentColor",
                for y in 0..s {
                    for x in 0..s {
                        if matrix.get(x, y) {
                            rect { key: "{x}-{y}", x: "{x}", y: "{y}", width: "1", height: "1", rx: "{rx}" }
                        }
                    }
                }
            }
            {props.children}
        }
    }
}

/// Props for [`Overlay`].
#[derive(Props, Clone, PartialEq)]
pub struct OverlayProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Center badge or logo content.
    pub children: Element,
}

/// Center logo/icon overlay slot.
#[component]
pub fn Overlay(props: OverlayProps) -> Element {
    rsx! { div { "data-slot": "qr-overlay", ..props.attributes, {props.children} } }
}

/// Props for [`Caption`].
#[derive(Props, Clone, PartialEq)]
pub struct CaptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Helper caption text.
    pub children: Element,
}

/// Caption slot below the QR code frame.
#[component]
pub fn Caption(props: CaptionProps) -> Element {
    rsx! { p { "data-slot": "qr-caption", ..props.attributes, {props.children} } }
}

/// Props for [`StatusOverlay`].
#[derive(Props, Clone, PartialEq)]
pub struct StatusOverlayProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Status message or refresh action.
    pub children: Element,
}

/// Live status overlay rendered over expired/loading QR frames.
#[component]
pub fn StatusOverlay(props: StatusOverlayProps) -> Element {
    let ctx = use_context::<QrCtx>();
    rsx! {
        div {
            role: "status",
            "data-slot": "qr-status-overlay",
            "data-status": ctx.status.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Timer`].
#[derive(Props, Clone, PartialEq)]
pub struct TimerProps {
    /// Remaining time in seconds.
    pub remaining_secs: u32,
    /// Visual indicator style.
    #[props(default)]
    pub style_kind: QrTimerStyle,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Countdown indicator for rotating/expiring QR codes.
#[component]
pub fn Timer(props: TimerProps) -> Element {
    rsx! {
        div {
            role: "timer",
            "data-slot": "qr-timer",
            "data-timer-style": props.style_kind.as_str(),
            ..props.attributes,
            "{props.remaining_secs}s"
        }
    }
}

/// Props for [`Barcode`].
#[derive(Props, Clone, PartialEq)]
pub struct BarcodeProps {
    /// Barcode string payload.
    pub value: String,
    /// Accessible barcode label.
    #[props(default = "Barcode".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Pure RSX SVG barcode strip rendered from [`encode_code128_bars`].
#[component]
pub fn Barcode(props: BarcodeProps) -> Element {
    let (total_w, bars) = encode_code128_bars(&props.value);
    rsx! {
        svg {
            role: "img",
            "aria-label": "{props.aria_label}",
            view_box: "0 0 {total_w} 32",
            "data-slot": "qr-barcode",
            fill: "currentColor",
            ..props.attributes,
            for (idx, (x, w)) in bars.into_iter().enumerate() {
                rect { key: "{idx}", x: "{x}", y: "0", width: "{w}", height: "32" }
            }
        }
    }
}

/// Props for [`SecretKey`].
#[derive(Props, Clone, PartialEq)]
pub struct SecretKeyProps {
    /// Manual setup key text (e.g. Base32 TOTP secret).
    pub value: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Monospace manual-entry key readout.
#[component]
pub fn SecretKey(props: SecretKeyProps) -> Element {
    rsx! { code { "data-slot": "qr-secret-key", ..props.attributes, "{props.value}" } }
}

/// Props for [`Actions`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionsProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Download/copy/refresh controls.
    pub children: Element,
}

/// Action bar slot below the QR code.
#[component]
pub fn Actions(props: ActionsProps) -> Element {
    rsx! { div { "data-slot": "qr-actions", ..props.attributes, {props.children} } }
}
