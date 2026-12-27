//! Unit tests for Cartesian bar label formatting.

use super::format_signed_label;

#[test]
fn signed_label_does_not_double_prefix_plus() {
    assert_eq!(format_signed_label("+$54k".into(), 54.0), "+$54k");
    assert_eq!(format_signed_label("$54k".into(), 54.0), "+$54k");
    assert_eq!(format_signed_label("-$18k".into(), -18.0), "-$18k");
    assert_eq!(format_signed_label("0".into(), 0.0), "0");
}
