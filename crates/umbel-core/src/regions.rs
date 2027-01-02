//! The hemisphere a region suggests (spec 002 FR-006; research R3; data-model.md "Region
//! hemispheres").
//!
//! Every assigned ISO 3166-1 alpha-2 code, placed north or south when at least 90% of its
//! land area lies on that side of the equator. The shares were measured once, for spec 002's
//! plan, from Natural Earth's 1:50m admin-0 countries (public domain,
//! <https://www.naturalearthdata.com/>) on the WGS84 ellipsoid; this table is umbel's own,
//! written from that result. Codes Natural Earth folds into another country (`RE`, `YT`,
//! `BV`, `CC`, `CX`, `TK` south; `GF`, `GP`, `MQ` and the other small territories north) are
//! placed from where they are. The nine codes that are less than 90% on either side suggest
//! nothing, so the person chooses.

use crate::model::Hemisphere;

/// Less than 90% of the land on either side: Ecuador, Indonesia, DR Congo, Gabon, Congo,
/// Kenya, Kiribati, Uganda, Colombia.
const ACROSS: &[&str] = &["CD", "CG", "CO", "EC", "GA", "ID", "KE", "KI", "UG"];

/// At least 90% south of the equator.
const SOUTH: &[&str] = &[
    "AO", "AQ", "AR", "AS", "AU", "BI", "BO", "BR", "BV", "BW", "CC", "CK", "CL", "CX", "FJ", "FK",
    "GS", "HM", "IO", "KM", "LS", "MG", "MU", "MW", "MZ", "NA", "NC", "NF", "NR", "NU", "NZ", "PE",
    "PF", "PG", "PN", "PY", "RE", "RW", "SB", "SC", "SH", "SZ", "TF", "TK", "TL", "TO", "TV", "TZ",
    "UY", "VU", "WF", "WS", "YT", "ZA", "ZM", "ZW",
];

/// At least 90% north of the equator.
const NORTH: &[&str] = &[
    "AD", "AE", "AF", "AG", "AI", "AL", "AM", "AT", "AW", "AX", "AZ", "BA", "BB", "BD", "BE", "BF",
    "BG", "BH", "BJ", "BL", "BM", "BN", "BQ", "BS", "BT", "BY", "BZ", "CA", "CF", "CH", "CI", "CM",
    "CN", "CR", "CU", "CV", "CW", "CY", "CZ", "DE", "DJ", "DK", "DM", "DO", "DZ", "EE", "EG", "EH",
    "ER", "ES", "ET", "FI", "FM", "FO", "FR", "GB", "GD", "GE", "GF", "GG", "GH", "GI", "GL", "GM",
    "GN", "GP", "GQ", "GR", "GT", "GU", "GW", "GY", "HK", "HN", "HR", "HT", "HU", "IE", "IL", "IM",
    "IN", "IQ", "IR", "IS", "IT", "JE", "JM", "JO", "JP", "KG", "KH", "KN", "KP", "KR", "KW", "KY",
    "KZ", "LA", "LB", "LC", "LI", "LK", "LR", "LT", "LU", "LV", "LY", "MA", "MC", "MD", "ME", "MF",
    "MH", "MK", "ML", "MM", "MN", "MO", "MP", "MQ", "MR", "MS", "MT", "MV", "MX", "MY", "NE", "NG",
    "NI", "NL", "NO", "NP", "OM", "PA", "PH", "PK", "PL", "PM", "PR", "PS", "PT", "PW", "QA", "RO",
    "RS", "RU", "SA", "SD", "SE", "SG", "SI", "SJ", "SK", "SL", "SM", "SN", "SO", "SR", "SS", "ST",
    "SV", "SX", "SY", "TC", "TD", "TG", "TH", "TJ", "TM", "TN", "TR", "TT", "TW", "UA", "UM", "US",
    "UZ", "VA", "VC", "VE", "VG", "VI", "VN", "YE",
];

/// The hemisphere `region` (the device's region code) suggests: `None` for a code across
/// the equator, a world region such as `001` or `419`, an unknown code or none.
pub fn suggested_hemisphere(region: &str) -> Option<Hemisphere> {
    let code = region.trim().to_ascii_uppercase();
    if SOUTH.contains(&code.as_str()) {
        Some(Hemisphere::South)
    } else if NORTH.contains(&code.as_str()) {
        Some(Hemisphere::North)
    } else {
        None
    }
}

/// Every placed code with its hemisphere, `None` for those across the equator.
pub fn codes() -> Vec<(&'static str, Option<Hemisphere>)> {
    SOUTH
        .iter()
        .map(|c| (*c, Some(Hemisphere::South)))
        .chain(NORTH.iter().map(|c| (*c, Some(Hemisphere::North))))
        .chain(ACROSS.iter().map(|c| (*c, None)))
        .collect()
}
