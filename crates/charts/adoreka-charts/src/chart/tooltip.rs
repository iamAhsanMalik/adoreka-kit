//! `chart::Tooltip` — headless rich analytics tooltip (`Cursor | Pinned | Inline | Off`)
//! with lazy `SceneIr::format_row_value`, smart ARIA announcements (`role="tooltip"` on pointer
//! hover; `role="status"` + `aria-live="polite"` only on keyboard/selection/inline), optional
//! localization labels, GPU-composited `translate3d` cursor positioning with flip hysteresis,
//! and a custom `children` render slot.

use std::cell::Cell;
use std::rc::Rc;

use adoreka_charts_core::{HitMode, TooltipMode, compute_tooltip_analytics};
use dioxus::prelude::*;

use crate::chart::context::use_chart;
use crate::chart::svg_layer::SceneProp;

/// Isolated tooltip body subscribed only to `(scene, bucket_idx)` so cursor pixel movement
/// inside the same bucket never re-runs `compute_tooltip_analytics` or row formatting.
#[component]
fn TooltipAnalyticsBody(
    scene: SceneProp,
    bucket_idx: usize,
    hide_label: bool,
    show_total: bool,
    total_label: String,
    vs_avg_label: String,
) -> Element {
    let Some(bucket) = scene.hit_buckets.get(bucket_idx) else {
        return rsx! {};
    };
    let is_sequential = matches!(scene.hit_mode, HitMode::CartesianX | HitMode::Cartesian2D);
    let meta = compute_tooltip_analytics(&scene, bucket);

    rsx! {
        if !hide_label {
            div { "data-tooltip-header": "",
                span { "data-tooltip-label": "", "{bucket.label}" }
                if meta.count > 2 && meta.cur_total.is_finite() {
                    span {
                        "data-tooltip-rank": if meta.rank == 1 { "peak" } else { "normal" },
                        if meta.rank == 1 { "Peak #1" } else { "#{meta.rank}/{meta.count}" }
                    }
                }
                if is_sequential {
                    if let Some(pct) = meta.prev_pct {
                        span {
                            "data-tooltip-delta": if pct >= 0.0 { "up" } else { "down" },
                            "data-direction": if pct >= 0.0 { "up" } else { "down" },
                            if pct >= 0.0 { "↑{pct:.1}%" } else { "↓{pct.abs():.1}%" }
                        }
                    }
                } else if let Some(share) = meta.share_of_all {
                    if share > 0.0 && share < 99.9 {
                        span { "data-tooltip-share": "", "{share:.1}%" }
                    }
                }
            }
        }

        div { "data-tooltip-rows": "",
            for (i, r) in bucket.rows.iter().enumerate() {
                div { key: "tr-{i}", "data-tooltip-row": "",
                    span { "data-tooltip-name": "",
                        span { "data-tooltip-swatch": "", "aria-hidden": "true", style: "background:{r.color}" }
                        "{r.name}"
                    }
                    span { "data-tooltip-value": "", "{scene.format_row_value(r)}" }
                }
            }
        }

        if show_total && bucket.rows.len() > 1 && meta.cur_total.is_finite() {
            div { "data-tooltip-footer": "",
                span { "{total_label}" }
                strong { "{scene.format_value(meta.cur_total)}" }
            }
        } else if let Some(vs_avg) = meta.vs_avg_pct {
            div { "data-tooltip-footer": "",
                span { "{vs_avg_label}" }
                strong {
                    if vs_avg >= 0.0 { "+{vs_avg:.1}%" } else { "{vs_avg:.1}%" }
                }
            }
        }
    }
}

/// Headless rich analytics tooltip rendered inside `chart::Root`.
#[component]
pub fn Tooltip(
    #[props(default)] class: String,
    #[props(default = "Hover, tap, or use arrow keys to inspect".to_string())] empty_label: String,
    #[props(default = "Total".to_string())] total_label: String,
    #[props(default = "vs Avg".to_string())] vs_avg_label: String,
    /// Optional custom tooltip content overriding the default analytics card.
    #[props(default)]
    children: Option<Element>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_chart();
    // Hysteresis state prevents 238px flip-flopping right at the chart midpoint.
    let flipped_left = use_hook(|| Cell::new(false));
    let mode = *ctx.tooltip_mode.read();
    if mode == TooltipMode::Off {
        return rsx! {};
    }
    let hover_bucket = ctx.effective_hover_bucket();
    let scene_rc = Rc::clone(&ctx.scene.read());
    let hide_label = *ctx.hide_tooltip_label.read();
    let show_total = *ctx.show_tooltip_total.read();
    let indicator = *ctx.tooltip_indicator.read();
    if mode == TooltipMode::Inline {
        return render_inline_tooltip(
            &scene_rc,
            hover_bucket,
            &class,
            &empty_label,
            hide_label,
            children,
            attributes,
        );
    }
    let active_bucket = match hover_bucket {
        Some(h) if !(mode == TooltipMode::Cursor && h.is_synced) => {
            scene_rc.hit_buckets.get(h.bucket_idx).map(|b| (h, b))
        }
        _ => None,
    };
    let sr_announcement = format_sr_announcement(&scene_rc, active_bucket);
    let is_active = active_bucket.is_some();
    let style_pos = compute_tooltip_style(&ctx, &scene_rc, mode, active_bucket, &flipped_left);
    let is_selected = active_bucket.is_some_and(|(h, _)| h.is_selected);

    rsx! {
        div {
            role: "status", "aria-live": "polite", "aria-atomic": "true",
            "data-chart-sr-live": "", style: crate::SR_ONLY_STYLE,
            "{sr_announcement}"
        }
        div {
            role: if is_active { Some("tooltip") } else { None },
            "aria-hidden": if is_active { None } else { Some("true") },
            hidden: !is_active,
            class: "{class}", style: "{style_pos}", "data-chart-tooltip": "",
            "data-mode": mode.as_str(),
            "data-indicator": if is_active { Some(indicator.as_str()) } else { None },
            "data-selected": is_active.then_some(if is_selected { "true" } else { "false" }),
            "data-active": if is_active { "true" } else { "false" },
            ..attributes,
            if let Some(custom) = children {
                {custom}
            } else if let Some((h, _)) = active_bucket {
                TooltipAnalyticsBody {
                    scene: SceneProp(scene_rc), bucket_idx: h.bucket_idx, hide_label,
                    show_total, total_label, vs_avg_label,
                }
            }
        }
    }
}

fn render_inline_tooltip(
    scene_rc: &Rc<adoreka_charts_core::SceneIr>,
    hover_bucket: Option<crate::chart::context::HoverBucketState>,
    class: &str,
    empty_label: &str,
    hide_label: bool,
    children: Option<Element>,
    attributes: Vec<Attribute>,
) -> Element {
    let bucket = hover_bucket.and_then(|h| scene_rc.hit_buckets.get(h.bucket_idx));
    rsx! {
        div {
            role: "status", "aria-live": "polite", "aria-atomic": "true",
            class: "{class}", "data-chart-tooltip": "", "data-mode": "inline",
            "data-active": if bucket.is_some() { "true" } else { "false" },
            ..attributes,
            if let Some(custom) = children {
                {custom}
            } else if let Some(b) = bucket {
                if !hide_label {
                    span { "data-tooltip-label": "", "{b.label}" }
                }
                for (i, r) in b.rows.iter().enumerate() {
                    span { key: "ir-{i}", "data-tooltip-row": "",
                        span { "data-tooltip-swatch": "", "aria-hidden": "true", style: "background:{r.color}" }
                        span { "{r.name}: " }
                        strong { "{scene_rc.format_row_value(r)}" }
                    }
                }
            } else {
                span { "data-tooltip-empty": "", "{empty_label}" }
            }
        }
    }
}

fn format_sr_announcement(
    scene_rc: &adoreka_charts_core::SceneIr,
    active_bucket: Option<(
        crate::chart::context::HoverBucketState,
        &adoreka_charts_core::HitBucket,
    )>,
) -> String {
    active_bucket
        .filter(|(h, _)| h.is_keyboard || h.is_selected)
        .map(|(_, bucket)| {
            let mut s = bucket.label.clone();
            if !bucket.rows.is_empty() {
                s.push_str(": ");
                for (i, r) in bucket.rows.iter().enumerate() {
                    if i > 0 {
                        s.push_str(", ");
                    }
                    s.push_str(&r.name);
                    s.push(' ');
                    s.push_str(&scene_rc.format_row_value(r));
                }
            }
            s
        })
        .unwrap_or_default()
}

fn bucket_anchor(
    scene_rc: &adoreka_charts_core::SceneIr,
    bucket: &adoreka_charts_core::HitBucket,
) -> Option<(f64, f64)> {
    if let (Some(bx), Some(by)) = (bucket.x, bucket.y) {
        return Some((bx, by));
    }
    if let Some(bx) = bucket.x {
        return Some((bx, 28.0));
    }
    let (s, e) = (bucket.start_deg?, bucket.end_deg?);
    let mid_rad = f64::midpoint(s, e).to_radians();
    let r = match (bucket.in_r, bucket.out_r) {
        (Some(in_r), Some(out_r)) => f64::midpoint(in_r, out_r),
        (_, Some(out_r)) => out_r * 0.7,
        _ => scene_rc.width.min(scene_rc.height) * 0.3,
    };
    Some((scene_rc.width * 0.5 + mid_rad.cos() * r, scene_rc.height * 0.5 + mid_rad.sin() * r))
}

fn compute_tooltip_style(
    ctx: &crate::chart::context::ChartContext,
    scene_rc: &adoreka_charts_core::SceneIr,
    mode: TooltipMode,
    active_bucket: Option<(
        crate::chart::context::HoverBucketState,
        &adoreka_charts_core::HitBucket,
    )>,
    flipped_left: &Cell<bool>,
) -> String {
    match active_bucket {
        Some((h, bucket)) if mode == TooltipMode::Cursor && !h.is_selected && !h.is_keyboard => {
            let anchor = bucket_anchor(scene_rc, bucket);
            let (cx, cy) = (*ctx.hover_pointer.read())
                .or(anchor)
                .unwrap_or((scene_rc.width * 0.5, 28.0));
            let is_polar = matches!(
                scene_rc.hit_mode,
                HitMode::PolarSlice | HitMode::PolarRing | HitMode::PolarRadar
            );
            let (flip_hi, flip_lo) = if is_polar { (0.52, 0.46) } else { (0.60, 0.48) };
            let flip_x = anchor.map_or(cx, |(ax, _)| ax);
            let next = if flipped_left.get() {
                flip_x >= scene_rc.width * flip_lo
            } else {
                flip_x > scene_rc.width * flip_hi
            };
            flipped_left.set(next);
            let x_expr = if next {
                format!("calc({cx:.1}px - 100% - 14px)")
            } else {
                format!("{:.1}px", cx + 14.0)
            };
            format!(
                "position:fixed;left:0;top:0;right:auto;bottom:auto;transform:translate3d(clamp(8px, {x_expr}, max(8px, calc(100vw - 100% - 8px))), clamp(8px, {:.1}px, max(8px, calc(100vh - 100% - 8px))), 0);will-change:transform;pointer-events:none;",
                cy - 28.0
            )
        }
        Some(_) => "position:absolute;left:auto;top:auto;right:14px;bottom:14px;transform:none;pointer-events:none;".to_string(),
        None => "pointer-events:none;".to_string(),
    }
}
