//! Regression tests for PR #64 (`WorldMap` Core): Natural Earth & Mercator projections,
//! `globe_clip` horizon `large-arc-flag`, Antarctica seam removal, multi-lobe stitching,
//! route clipping, diverging/non-positive choropleth scaling, deterministic metadata lookup,
//! Singapore handling, `short_country_label`, and 0-indexed label zoom tiers.

use std::collections::HashMap;

use adoreka_charts_core::world_map::{
    COUNTRIES, ChoroplethScale, ChoroplethTone, GeoLocation, MapCamera, MapProjection, MapRegion,
    MapRoute, WorldMapConfig, append_projected_ring, build_world_map_scene,
    build_world_map_scene_with_config, country_center, country_geom_index, country_meta,
    fit_bounds, project_point, project_polyline_path, resolve_country_info, short_country_label,
    unproject_point,
};

fn assert_finite_closed_path(path: &str, label: &str) {
    assert!(!path.is_empty(), "{label}: empty path");
    assert!(!path.contains("NaN") && !path.contains("inf"), "{label}: non-finite path");
    assert!(path.contains('Z'), "{label}: missing Z");
}

#[test]
fn natural_earth_and_mercator_round_trip_and_bounds() {
    let cam = MapCamera { lon: 15.0, lat: 10.0, zoom: 1.0 };
    let pts = [(0.0, 0.0), (101.6869, 3.139), (-74.006, 40.7128), (139.6917, -33.8688)];
    for proj in [MapProjection::NaturalEarth, MapProjection::Mercator] {
        for &(lon, lat) in &pts {
            let p = project_point(lon, lat, proj, cam, 880.0, 410.0);
            assert!(p.visible, "{proj} ({lon},{lat}) should be visible");
            let (ulon, ulat) = unproject_point(p.x, p.y, proj, cam, 880.0, 410.0)
                .unwrap_or_else(|| panic!("{proj} failed to unproject ({lon},{lat})"));
            assert!((ulon - lon).abs() < 1e-4, "{proj} lon {ulon} vs {lon}");
            assert!((ulat - lat).abs() < 1e-4, "{proj} lat {ulat} vs {lat}");
        }
    }

    let np = project_point(0.0, 90.0, MapProjection::Mercator, cam, 880.0, 410.0);
    let sp = project_point(0.0, -90.0, MapProjection::Mercator, cam, 880.0, 410.0);
    assert!(np.x.is_finite() && np.y.is_finite() && sp.x.is_finite() && sp.y.is_finite());
    let (_, nlat) = unproject_point(np.x, np.y, MapProjection::Mercator, cam, 880.0, 410.0)
        .unwrap_or((0.0, 0.0));
    assert!((85.05..=85.052).contains(&nlat), "Mercator north clamp lat={nlat}");
    assert!(unproject_point(2.0, 2.0, MapProjection::NaturalEarth, cam, 880.0, 410.0).is_none());
    assert_eq!(MapProjection::NaturalEarth.as_str(), "natural-earth");
    assert_eq!(MapProjection::Mercator.as_str(), "mercator");
    assert_eq!(MapProjection::NaturalEarth.to_string(), "natural-earth");
    assert_eq!(MapProjection::Mercator.to_string(), "mercator");
    assert!(MapProjection::NaturalEarth.is_planar() && MapProjection::Mercator.is_planar());
    assert!(!MapProjection::Globe.is_planar() && MapProjection::ALL.len() == 4);
}

#[test]
fn natural_earth_and_mercator_scenes_and_regions_are_finite() {
    let cam = MapCamera { lon: 68.0, lat: 20.0, zoom: 1.0 };
    for proj in [MapProjection::NaturalEarth, MapProjection::Mercator] {
        let scene = build_world_map_scene(proj, cam, 880.0, 410.0, &HashMap::new(), &[], &[]);
        assert_eq!(scene.countries.len(), 177, "{proj} country count");
        for c in &scene.countries {
            assert_finite_closed_path(&c.d, c.name);
        }
        for &region in MapRegion::ALL {
            let rc = region.camera(proj, 880.0, 410.0);
            assert!(rc.lon.is_finite() && rc.lat.is_finite() && rc.zoom.is_finite());
            assert!((0.6..=5.0).contains(&rc.zoom));
        }
        let pac = fit_bounds(150.0, -140.0, -25.0, 25.0, proj, 880.0, 410.0);
        assert!((pac.lon - (-175.0)).abs() < 1e-4);
    }
}

#[test]
fn globe_clip_emits_large_arc_for_over_180_deg_horizon_span() {
    // CW spherical cap covering lat >= -20° (radius 110° around North Pole) crosses the
    // southern horizon from cam_lat = -10°, spanning ~320° (> 180°) CW around the globe rim.
    let mut cap: Vec<(f32, f32)> =
        (0..=36_u8).map(|i| (180.0 - f32::from(i) * 10.0, -20.0)).collect();
    cap.push(cap[0]);
    let cam_cap = MapCamera { lon: 0.0, lat: -10.0, zoom: 1.0 };
    let mut cap_d = String::new();
    append_projected_ring(&mut cap_d, &cap, MapProjection::Globe, cam_cap, 880.0, 410.0);
    assert_finite_closed_path(&cap_d, "northern cap >180deg");
    let cap_tokens: Vec<&str> = cap_d.split_whitespace().collect();
    let mut saw_large_arc = false;
    for (i, tok) in cap_tokens.iter().enumerate() {
        if tok.starts_with('A') && i + 4 < cap_tokens.len() && cap_tokens[i + 3] == "1" {
            assert_eq!(cap_tokens[i + 4], "1", "CW sweep flag must be 1");
            saw_large_arc = true;
        }
    }
    assert!(saw_large_arc, "expected >180° horizon span to emit large-arc-flag=1: {cap_d}");

    // Antarctica must stay finite, closed, and CW-swept across all southern camera views.
    let antarctica =
        COUNTRIES.iter().find(|c| c.name == "Antarctica").expect("Antarctica geometry exists");
    for lat in [-15.0_f64, -20.0, -30.0, -40.0, -60.0] {
        let cam = MapCamera { lon: 0.0, lat, zoom: 1.0 };
        let mut d = String::new();
        for ring in antarctica.rings {
            append_projected_ring(&mut d, ring, MapProjection::Globe, cam, 880.0, 410.0);
        }
        assert_finite_closed_path(&d, "Antarctica");
    }
}

#[test]
fn globe_clip_strips_antarctica_south_pole_seam() {
    let antarctica =
        COUNTRIES.iter().find(|c| c.name == "Antarctica").expect("Antarctica geometry exists");
    let main_ring =
        antarctica.rings.iter().find(|r| r.len() > 200).expect("Antarctica main ring exists");

    let cam = MapCamera { lon: 0.0, lat: -85.0, zoom: 1.0 };
    let pole = project_point(0.0, -90.0, MapProjection::Globe, cam, 880.0, 410.0);
    let mut d = String::new();
    append_projected_ring(&mut d, main_ring, MapProjection::Globe, cam, 880.0, 410.0);
    assert_finite_closed_path(&d, "Antarctica south pole");

    // No vertex in the projected 3D ring should land directly on the South Pole cut coordinate.
    let tokens: Vec<&str> = d.split_whitespace().collect();
    let mut i = 0;
    while i + 1 < tokens.len() {
        let tok = tokens[i];
        if let Some(xs) = tok.strip_prefix('M').or_else(|| tok.strip_prefix('L'))
            && let (Ok(x), Ok(y)) = (xs.parse::<f64>(), tokens[i + 1].parse::<f64>())
        {
            assert!(
                (x - pole.x).hypot(y - pole.y) > 2.0,
                "unexpected South Pole seam vertex at ({x}, {y}) near ({}, {})",
                pole.x,
                pole.y
            );
            i += 2;
        } else {
            i += 1;
        }
    }
}

#[test]
fn globe_clip_stitches_multi_lobe_ring_without_inversion() {
    // Synthetic CW ring dipping behind the horizon twice on the front hemisphere.
    let ring: Vec<(f32, f32)> = vec![
        (-100.0, 40.0),
        (-60.0, 40.0),
        (-60.0, 10.0),
        (-100.0, 10.0),
        (-100.0, -10.0),
        (-60.0, -10.0),
        (-60.0, -40.0),
        (-100.0, -40.0),
        (-100.0, 40.0),
    ];
    let cam = MapCamera { lon: 0.0, lat: 0.0, zoom: 1.0 };
    let mut d = String::new();
    append_projected_ring(&mut d, &ring, MapProjection::Globe, cam, 880.0, 410.0);
    assert_finite_closed_path(&d, "multi-lobe");
    let arc_count = d.matches('A').count();
    assert!(
        arc_count >= 2,
        "expected multi-lobe stitching to emit >= 2 horizon arcs, got {arc_count}: {d}"
    );
}

#[test]
fn route_antimeridian_horizon_and_zoom_clipping() {
    // Trans-Pacific route crossing the ±180° antimeridian.
    let pacific = vec![(170.0, 20.0), (-170.0, 20.0)];
    let cam_flat = MapCamera { lon: 0.0, lat: 0.0, zoom: 1.0 };
    for proj in [MapProjection::Flat, MapProjection::NaturalEarth, MapProjection::Mercator] {
        let d = project_polyline_path(&pacific, proj, cam_flat, 880.0, 410.0);
        assert!(!d.is_empty() && !d.contains("NaN") && !d.contains("inf"));
        assert!(
            d.matches('M').count() >= 2,
            "{proj} must split antimeridian route into 2 subpaths: {d}"
        );
    }

    // Zoomed-in planar route passing straight through viewport (lon = 0°) must stay visible.
    let through = vec![(-80.0, 0.0), (80.0, 0.0)];
    let zoomed = MapCamera { lon: 0.0, lat: 0.0, zoom: 6.0 };
    for proj in [MapProjection::Flat, MapProjection::NaturalEarth, MapProjection::Mercator] {
        let d = project_polyline_path(&through, proj, zoomed, 880.0, 410.0);
        assert!(d.contains('M') && d.contains('L'), "{proj} zoomed route disappeared: {d}");
    }

    // Shortest-arc segment (-120° -> +120°) wraps across ±180° instead of shooting across lon=0°.
    let wrap_only = vec![(-120.0, 0.0), (120.0, 0.0)];
    assert!(
        project_polyline_path(&wrap_only, MapProjection::Flat, zoomed, 880.0, 410.0).is_empty(),
        "Pacific-wrapping segment must not cross zoomed viewport centered at lon=0"
    );

    // Globe route crossing behind horizon must clip cleanly onto the globe limb (radius r).
    let cam_g = MapCamera { lon: 0.0, lat: 0.0, zoom: 1.0 };
    let route = MapRoute::new(
        "horizon",
        GeoLocation::new("Origin", 0.0, 0.0),
        GeoLocation::new("Far", 130.0, 0.0),
    );
    let scene = build_world_map_scene(
        MapProjection::Globe,
        cam_g,
        880.0,
        410.0,
        &HashMap::new(),
        &[route],
        &[],
    );
    assert_eq!(scene.routes.len(), 1);
    let rd = &scene.routes[0].d;
    assert!(!rd.is_empty() && !rd.contains("NaN"));
    let tokens: Vec<&str> = rd.split_whitespace().collect();
    let last_y: f64 = tokens[tokens.len() - 1].parse().expect("last y");
    let last_x: f64 =
        tokens[tokens.len() - 2].trim_start_matches(['M', 'L']).parse().expect("last x");
    let dist_from_center = (last_x - 440.0).hypot(last_y - 205.0);
    assert!(
        (dist_from_center - scene.globe_radius).abs() < 1.0,
        "clipped route endpoint should touch limb ({}), got {}",
        scene.globe_radius,
        dist_from_center
    );
}

#[test]
fn choropleth_non_positive_and_diverging_scales() {
    let mut vals = HashMap::new();
    vals.insert("United States".to_string(), 100.0);
    vals.insert("Germany".to_string(), 0.0);
    vals.insert("Japan".to_string(), -50.0);
    vals.insert("Brazil".to_string(), -100.0);

    let cam = MapCamera { lon: 5.0, lat: 12.0, zoom: 1.0 };
    for scale in [ChoroplethScale::Linear, ChoroplethScale::Diverging, ChoroplethScale::Quantile] {
        let sc = build_world_map_scene_with_config(
            MapProjection::Flat,
            cam,
            880.0,
            410.0,
            &vals,
            &[],
            &[],
            WorldMapConfig::default().with_choropleth_scale(scale),
        );
        assert!(sc.choropleth_diverging, "{scale:?} should activate diverging mode");
        assert_eq!(sc.choropleth_breaks.len(), 5);
        assert!(sc.choropleth_breaks[0] < 0.0);
        assert!((sc.choropleth_breaks[2] - 0.0).abs() < 1e-9);
        assert!(sc.choropleth_breaks[4] > 0.0);

        let us = sc.countries.iter().find(|c| c.name == "United States of America").unwrap();
        let de = sc.countries.iter().find(|c| c.name == "Germany").unwrap();
        let jp = sc.countries.iter().find(|c| c.name == "Japan").unwrap();
        let br = sc.countries.iter().find(|c| c.name == "Brazil").unwrap();

        assert_eq!(us.tone, ChoroplethTone::Positive);
        assert_eq!(de.tone, ChoroplethTone::Neutral);
        assert_eq!(jp.tone, ChoroplethTone::Negative);
        assert_eq!(br.tone, ChoroplethTone::Negative);
        assert_ne!(de.choropleth_color(), Some("#6366f1"));
        assert_ne!(jp.choropleth_color(), Some("#6366f1"));
        assert_ne!(br.choropleth_color(), Some("#6366f1"));
        assert_eq!(de.intensity.to_bits(), 0.0_f64.to_bits());
        assert!(br.intensity > jp.intensity);
    }

    // Positive-only dataset stays sequential (non-diverging).
    let mut pos = HashMap::new();
    pos.insert("United States".to_string(), 100.0);
    pos.insert("Germany".to_string(), 0.0);
    let seq = build_world_map_scene_with_config(
        MapProjection::Flat,
        cam,
        880.0,
        410.0,
        &pos,
        &[],
        &[],
        WorldMapConfig::default().with_choropleth_scale(ChoroplethScale::Linear),
    );
    assert!(!seq.choropleth_diverging);
    let de = seq.countries.iter().find(|c| c.name == "Germany").unwrap();
    assert_eq!(de.tone, ChoroplethTone::Neutral);
    assert_ne!(de.choropleth_color(), Some("#6366f1"));
}

#[test]
fn deterministic_iso_lookup_and_singapore_handling() {
    // Contested ISO2 codes must always resolve deterministically to the sovereign state.
    assert_eq!(country_meta("CY").map(|m| m.iso3), Some("CYP"));
    assert_eq!(country_meta("CYP").map(|m| m.name), Some("Cyprus"));
    assert_eq!(country_meta("CYN").map(|m| m.name), Some("Northern Cyprus"));
    assert_eq!(country_meta("SO").map(|m| m.iso3), Some("SOM"));
    assert_eq!(country_meta("SOM").map(|m| m.name), Some("Somalia"));
    assert_eq!(country_meta("SOL").map(|m| m.name), Some("Somaliland"));

    let cy_idx = country_geom_index("CY").expect("CY geom index");
    assert_eq!(COUNTRIES[cy_idx].name, "Cyprus");
    let so_idx = country_geom_index("SO").expect("SO geom index");
    assert_eq!(COUNTRIES[so_idx].name, "Somalia");
    assert_eq!(COUNTRIES[country_geom_index("CYN").expect("CYN")].name, "Northern Cyprus");
    assert_eq!(COUNTRIES[country_geom_index("SOL").expect("SOL")].name, "Somaliland");

    // ISO2 & ISO3 work for standard countries.
    assert_eq!(country_meta("US").map(|m| m.iso3), Some("USA"));
    assert_eq!(country_meta("USA").map(|m| m.iso2), Some("US"));
    assert_eq!(country_geom_index("MYS"), country_geom_index("MY"));

    // Singapore has metadata & center/info fallback, but no 1:110m polygon in `data.rs`.
    assert_eq!(country_meta("Singapore").map(|m| m.iso2), Some("SG"));
    assert_eq!(country_meta("SG").map(|m| m.iso3), Some("SGP"));
    assert_eq!(country_meta("SGP").map(|m| m.name), Some("Singapore"));
    assert!(country_geom_index("Singapore").is_none());
    assert!(country_geom_index("SG").is_none());
    assert!(country_geom_index("SGP").is_none());
    let sg_center = country_center("SG").expect("Singapore center fallback");
    assert!((sg_center.lon - 103.8198).abs() < 1e-3);
    let sg_info = resolve_country_info("SGP", Some(42.0), Vec::new()).expect("Singapore info");
    assert_eq!(sg_info.iso2, "SG");
    assert_eq!(sg_info.flag, "🇸🇬");
}

#[test]
fn short_country_label_and_zero_indexed_tiers() {
    assert_eq!(short_country_label("Democratic Republic of the Congo"), "DR Congo");
    assert_eq!(short_country_label("Dem. Rep. Congo"), "DR Congo");
    assert_eq!(short_country_label("Republic of the Congo"), "Congo");

    let cfg = WorldMapConfig::default().with_country_labels(true);
    let sc = build_world_map_scene_with_config(
        MapProjection::Flat,
        MapCamera { lon: 20.0, lat: 0.0, zoom: 1.0 },
        880.0,
        410.0,
        &HashMap::new(),
        &[],
        &[],
        cfg,
    );
    assert_ne!(sc.country_labels, [] as [adoreka_charts_core::world_map::PlacedCountryLabel; 0]);
    assert!(sc.country_labels.iter().all(|l| l.tier == 0));
    if let Some(drc) =
        sc.country_labels.iter().find(|l| l.name == "Democratic Republic of the Congo")
    {
        assert_eq!(drc.display_name, "DR Congo");
    }
}
