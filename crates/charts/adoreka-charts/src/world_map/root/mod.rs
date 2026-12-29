//! `world_map::Root` — owns reactive `Memo<Rc<ProjectedWorldScene>>`, controlled/uncontrolled
//! projection/camera/theme/selection state, deterministic instance IDs, reactive hover &
//! auto-rotate flags, smooth `requestAnimationFrame` camera fly-to transitions, and
//! `requestAnimationFrame`-driven 3D Globe auto-rotation (both respect `prefers-reduced-motion`).

#[cfg(target_arch = "wasm32")]
mod animation;

use std::collections::HashMap;
use std::rc::Rc;

use adoreka_charts_core::RendererMode;
use adoreka_charts_core::world_map::{
    ChoroplethScale, CountryLabelConfig, MapCamera, MapMarker, MapProjection, MapRoute, MapTheme,
    PinnedCountryCallout, WorldMapConfig, build_world_map_scene_full,
};
use dioxus::prelude::*;

use super::context::{
    CountryClickEvent, FlyToState, HoveredMapTarget, MapClickEvent, MapContextMenuEvent,
    MarkerClickEvent, WorldMapContext, resolve_initial_camera,
};

/// Headless root container for the 177-country interactive 3D Orthographic Globe and Flat `WorldMap`.
#[component]
pub fn Root(
    /// Optional explicit instance ID used to scope SVG `<defs>` gradient IDs.
    /// Defaults to the deterministic Dioxus `ScopeId` for hydration-safe SSR/WASM parity.
    #[props(default)]
    id: Option<String>,
    #[props(default)] initial_projection: MapProjection,
    #[props(default)] initial_camera: MapCamera,
    #[props(default)] initial_theme: MapTheme,
    /// Rendering backend (`RendererMode::Svg` default; `Canvas` uses HTML5 `Canvas2D` on `wasm32`
    /// and falls back to SVG on SSR/native/Blitz).
    #[props(default = RendererMode::Svg)]
    renderer: ReadSignal<RendererMode>,
    /// Optional controlled projection signal (captured at mount; switching `Some`/`None`
    /// after mount is ignored).
    #[props(default)]
    projection: Option<Signal<MapProjection>>,
    /// Optional controlled camera signal (captured at mount; switching `Some`/`None`
    /// after mount is ignored).
    #[props(default)]
    camera: Option<Signal<MapCamera>>,
    /// Optional controlled theme signal (captured at mount; switching `Some`/`None`
    /// after mount is ignored).
    #[props(default)]
    theme: Option<Signal<MapTheme>>,
    /// Optional controlled selected-country signal (captured at mount; switching `Some`/`None`
    /// after mount is ignored).
    #[props(default)]
    selected_country: Option<Signal<Option<String>>>,
    #[props(default = true)] show_country_on_hover: ReadSignal<bool>,
    #[props(default = false)] auto_rotate: ReadSignal<bool>,
    /// When `true`, plain wheel scrolling zooms the map; when `false` (default), Ctrl/Cmd + wheel
    /// zooms so page scrolling is never hijacked.
    #[props(default = false)]
    wheel_zoom: ReadSignal<bool>,
    /// When `true`, renders progressive zoom-aware country labels with collision avoidance.
    #[props(default = false)]
    show_country_labels: ReadSignal<bool>,
    /// Optional configuration for progressive country label zoom thresholds and caps.
    #[props(default)]
    country_label_config: ReadSignal<CountryLabelConfig>,
    /// Choropleth scaling mode (`Linear`, `Log`, `Quantile`; defaults to `Linear`).
    #[props(default)]
    choropleth_scale: ReadSignal<ChoroplethScale>,
    #[props(default)] pinned_callouts: ReadSignal<Vec<PinnedCountryCallout>>,
    #[props(default)] country_values: ReadSignal<HashMap<String, f64>>,
    #[props(default)] custom_metadata: ReadSignal<HashMap<String, Vec<(String, String)>>>,
    #[props(default)] routes: ReadSignal<Vec<MapRoute>>,
    /// Optional proportional markers / bubbles rendered on top of countries.
    #[props(default)]
    markers: ReadSignal<Vec<MapMarker>>,
    #[props(default)] on_hover: Option<EventHandler<Option<HoveredMapTarget>>>,
    #[props(default)] on_camera_change: Option<EventHandler<MapCamera>>,
    #[props(default)] on_projection_change: Option<EventHandler<MapProjection>>,
    #[props(default)] on_country_click: Option<EventHandler<CountryClickEvent>>,
    #[props(default)] on_map_click: Option<EventHandler<MapClickEvent>>,
    /// Optional callback fired when a user clicks a proportional [`MapMarker`].
    #[props(default)]
    on_marker_click: Option<EventHandler<MarkerClickEvent>>,
    /// Optional headless right-click context menu hook. When `Some`, `Canvas` calls
    /// `prevent_default()` on `contextmenu` and emits the clicked coordinates and target.
    #[props(default)]
    on_context_menu: Option<EventHandler<MapContextMenuEvent>>,
    #[props(default = 880.0)] width: ReadSignal<f64>,
    #[props(default = 410.0)] height: ReadSignal<f64>,
    #[props(default)] class: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let resolved_id =
        use_hook(|| id.unwrap_or_else(|| crate::viewbox::deterministic_scope_id('m')));
    let surface_id = use_signal(|| resolved_id.clone());
    let local_projection = use_signal(|| initial_projection);
    let proj_sig = projection.unwrap_or(local_projection);
    let (theme_sig, theme_user_overridden) = init_theme_sig(initial_theme, theme);
    let resolved_cam = resolve_initial_camera(initial_projection, initial_camera);
    let local_camera = use_signal(|| resolved_cam);
    let cam_sig = camera.unwrap_or(local_camera);
    let local_selected = use_signal(|| None::<String>);
    let sel_sig = selected_country.unwrap_or(local_selected);
    let selected_marker = use_signal(|| None::<String>);
    let mut hover_enabled = use_signal(|| *show_country_on_hover.peek());
    let mut rotate = use_signal(|| *auto_rotate.peek());
    let is_dragging = use_signal(|| false);
    let last_map_click = use_signal(|| None::<MapClickEvent>);
    let hovered_target = use_signal(|| None::<HoveredMapTarget>);
    let hovered_region = use_signal(|| None::<String>);
    let hover_client = use_signal(|| None::<(f64, f64)>);
    let fly_to_state = use_signal(|| None::<FlyToState>);

    use_effect(move || {
        let next = *show_country_on_hover.read();
        if *hover_enabled.peek() != next {
            hover_enabled.set(next);
        }
    });
    use_effect(move || {
        let next = *auto_rotate.read();
        if *rotate.peek() != next {
            rotate.set(next);
        }
    });
    #[cfg(target_arch = "wasm32")]
    {
        animation::use_fly_to_effect(cam_sig, fly_to_state, is_dragging, on_camera_change);
        animation::use_auto_rotate_effect(cam_sig, rotate, is_dragging, fly_to_state, proj_sig);
    }

    let scene = use_memo(move || {
        let cfg = WorldMapConfig::default()
            .with_choropleth_scale(*choropleth_scale.read())
            .with_country_labels(*show_country_labels.read())
            .with_country_label_config(*country_label_config.read());
        Rc::new(build_world_map_scene_full(
            *proj_sig.read(),
            *cam_sig.read(),
            *width.read(),
            *height.read(),
            &country_values.read(),
            &routes.read(),
            &markers.read(),
            &pinned_callouts.read(),
            cfg,
        ))
    });

    use_context_provider(|| WorldMapContext {
        surface_id: surface_id.into(),
        projection: proj_sig,
        renderer,
        theme: theme_sig,
        camera: cam_sig,
        show_country_on_hover: hover_enabled,
        auto_rotate: rotate,
        wheel_zoom,
        is_dragging,
        pinned_callouts,
        country_values,
        choropleth_scale,
        show_country_labels,
        country_label_config,
        custom_metadata,
        routes,
        markers,
        selected_country: sel_sig,
        selected_marker,
        last_map_click,
        hovered_target,
        hovered_region,
        hover_client,
        on_hover,
        on_camera_change,
        on_projection_change,
        on_country_click,
        on_map_click,
        on_marker_click,
        on_context_menu,
        theme_user_overridden,
        fly_to_state,
        scene,
        width,
        height,
    });

    rsx! {
        div {
            class: "{class}",
            style: "position:relative;",
            "data-world-map": "",
            "data-map-theme": theme_sig.read().as_str(),
            "data-hover-enabled": if *hover_enabled.read() { "true" } else { "false" },
            ..attributes,
            {children}
        }
    }
}

fn init_theme_sig(
    initial_theme: MapTheme,
    theme: Option<Signal<MapTheme>>,
) -> (Signal<MapTheme>, Signal<bool>) {
    #[cfg(target_arch = "wasm32")]
    let auto_follow =
        theme.is_none() && matches!(initial_theme, MapTheme::AppleDark | MapTheme::AppleLight);
    let theme_user_overridden = use_signal(|| false);
    let local_theme = use_signal(|| {
        #[cfg(target_arch = "wasm32")]
        if auto_follow
            && let Some(attr) = animation::read_document_theme_attr()
            && let Some(mapped) = animation::map_theme_for_doc_attr(&attr)
        {
            return mapped;
        }
        initial_theme
    });
    let theme_sig = theme.unwrap_or(local_theme);
    #[cfg(target_arch = "wasm32")]
    animation::use_doc_theme_sync(auto_follow, theme_sig, theme_user_overridden);
    (theme_sig, theme_user_overridden)
}
