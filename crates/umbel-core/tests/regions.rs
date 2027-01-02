//! The hemisphere a region suggests (spec 002 tasks T004; research R3, data-model.md
//! "Region hemispheres").

use umbel_core::model::Hemisphere;
use umbel_core::regions::suggested_hemisphere;

const SOUTH: &[&str] = &[
    "AO", "AQ", "AR", "AS", "AU", "BI", "BO", "BR", "BW", "CK", "CL", "FJ", "FK", "GS", "HM", "IO",
    "KM", "LS", "MG", "MU", "MW", "MZ", "NA", "NC", "NF", "NR", "NU", "NZ", "PE", "PF", "PG", "PN",
    "PY", "RW", "SB", "SC", "SH", "SZ", "TF", "TL", "TO", "TV", "TZ", "UY", "VU", "WF", "WS", "ZA",
    "ZM", "ZW",
];

const ACROSS: &[&str] = &["EC", "ID", "CD", "GA", "CG", "KE", "KI", "UG", "CO"];

#[test]
fn southern_countries_and_territories() {
    for code in SOUTH.iter().chain(&["RE", "YT", "BV", "CC", "CX", "TK"]) {
        assert_eq!(
            suggested_hemisphere(code),
            Some(Hemisphere::South),
            "{code}"
        );
    }
}

#[test]
fn northern_countries_and_territories() {
    for code in [
        "US", "GB", "JP", "DE", "IN", "MX", "SO", "GF", "GP", "MQ", "FR", "CA",
    ] {
        assert_eq!(
            suggested_hemisphere(code),
            Some(Hemisphere::North),
            "{code}"
        );
    }
}

#[test]
fn countries_across_the_equator_suggest_nothing() {
    for code in ACROSS {
        assert_eq!(suggested_hemisphere(code), None, "{code}");
    }
}

#[test]
fn world_regions_and_unknown_codes_suggest_nothing() {
    for code in ["", "001", "150", "419", "ZZ", "XX", "A", "AUS", "U S", "🇦🇺"] {
        assert_eq!(suggested_hemisphere(code), None, "{code:?}");
    }
}

#[test]
fn lowercase_codes_are_read() {
    assert_eq!(suggested_hemisphere("au"), Some(Hemisphere::South));
    assert_eq!(suggested_hemisphere("us"), Some(Hemisphere::North));
    assert_eq!(suggested_hemisphere("ec"), None);
}

#[test]
fn every_assigned_code_is_placed_once() {
    let codes = umbel_core::regions::codes();
    assert_eq!(codes.len(), 249, "every assigned ISO 3166-1 alpha-2 code");
    let mut sorted: Vec<_> = codes.iter().map(|(code, _)| *code).collect();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), codes.len(), "no code twice");
    let across = codes.iter().filter(|(_, h)| h.is_none()).count();
    assert_eq!(across, ACROSS.len());
}
