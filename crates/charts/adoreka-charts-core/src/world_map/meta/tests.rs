use crate::world_map::COUNTRIES;

use super::lookup::canonical_country_name;
use super::{
    Continent, country_center, country_meta, iso2_to_flag, nearest_country, resolve_country_info,
};

#[test]
fn flag_generation_and_country_info_resolution() {
    assert_eq!(iso2_to_flag("MY"), "🇲🇾");
    assert_eq!(iso2_to_flag("br"), "🇧🇷");
    assert_eq!(iso2_to_flag("PK"), "🇵🇰");
    assert_eq!(iso2_to_flag("??"), "🌐");

    let br = resolve_country_info("Brazil", Some(42.0), vec![("Tier".into(), "A".into())])
        .expect("Brazil must resolve");
    assert_eq!(br.iso2, "BR");
    assert_eq!(br.capital, "Brasília");
    assert_eq!(br.currency_code, "BRL");
    assert_eq!(br.dial_code, "+55");
    assert_eq!(br.continent, Continent::SouthAmerica);
    assert_eq!(br.custom_fields.len(), 1);

    assert_eq!(country_meta("Jordan").unwrap().utc_offset, "UTC+03:00");
    assert_eq!(country_meta("Paraguay").unwrap().utc_offset, "UTC-03:00");
    assert_eq!(country_meta("Bulgaria").unwrap().currency_code, "EUR");
    assert_eq!(country_meta("Zimbabwe").unwrap().currency_code, "ZWG");
}

#[test]
fn case_insensitive_alias_lookup() {
    let us_meta = country_meta("united states").expect("lowercase alias must resolve");
    assert_eq!(us_meta.iso2, "US");
    assert_eq!(us_meta.name, "United States of America");
    assert_eq!(canonical_country_name("UNITED STATES"), "United States of America");

    let us_info = resolve_country_info("United States", Some(123.0), Vec::new()).expect("US alias");
    assert_eq!(us_info.iso2, "US");
    assert_eq!(us_info.name, "United States of America");

    assert!(country_center("united states").is_some());
    assert!(country_center("russian federation").is_some());
    assert!(country_meta("ivory coast").is_some_and(|m| m.iso2 == "CI"));
    assert!(country_meta("viet nam").is_some_and(|m| m.iso2 == "VN"));
}

#[test]
fn all_177_countries_have_real_iso_and_flag() {
    let mut missing = Vec::new();
    for c in COUNTRIES {
        match country_meta(c.name) {
            Some(m) => {
                assert_ne!(m.iso2, "—", "missing iso2 for {}", c.name);
                assert_ne!(m.iso3, "—", "missing iso3 for {}", c.name);
                let info = resolve_country_info(c.name, None, Vec::new()).unwrap();
                assert_ne!(info.flag, "🌐", "fallback flag for {}", c.name);
            }
            None => missing.push(c.name),
        }
    }
    assert!(
        missing.is_empty(),
        "Countries in COUNTRIES missing from COUNTRY_META_TABLE ({}): {:?}",
        missing.len(),
        missing
    );
}

#[test]
fn nearest_country_lookup_matches_kl() {
    let (name, km) = nearest_country(101.6869, 3.139).unwrap();
    assert_eq!(name, "Malaysia");
    assert!(km < 250.0);
}
