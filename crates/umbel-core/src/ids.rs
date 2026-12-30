//! Record ids and the hybrid logical clock (data-model.md preamble).
//!
//! Ids are UUIDv7: 16 bytes in the database, lowercase hyphenated strings at the boundary.
//! The time and random bytes are passed in, so this module never reads a clock or a random
//! source.

use std::fmt;
use std::str::FromStr;

use uuid::{Builder, Uuid};

/// A record id: a UUIDv7, so ids sort in the order they were made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id([u8; 16]);

impl Id {
    /// A UUIDv7 for `unix_ms`, its other bits from `random`.
    pub fn new_v7(unix_ms: u64, random: [u8; 10]) -> Self {
        Self(
            Builder::from_unix_timestamp_millis(unix_ms, &random)
                .into_uuid()
                .into_bytes(),
        )
    }

    pub fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// From a database blob; anything but 16 bytes is refused.
    pub fn from_slice(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    pub fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }

    /// The milliseconds since 1970 the id was made at.
    pub fn unix_ms(&self) -> u64 {
        u64::from_be_bytes([
            0, 0, self.0[0], self.0[1], self.0[2], self.0[3], self.0[4], self.0[5],
        ])
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Uuid::from_bytes(self.0).hyphenated().fmt(f)
    }
}

/// Parsing failed: not a lowercase, hyphenated UUID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("not an id")]
pub struct BadId;

impl FromStr for Id {
    type Err = BadId;

    /// Only the boundary's form is accepted: 36 characters, lowercase, hyphenated.
    fn from_str(text: &str) -> Result<Self, BadId> {
        let canonical = text.len() == 36 && !text.bytes().any(|b| b.is_ascii_uppercase());
        if !canonical {
            return Err(BadId);
        }
        Uuid::try_parse(text)
            .map(|uuid| Self(uuid.into_bytes()))
            .map_err(|_| BadId)
    }
}

/// A hybrid logical clock value: 48 bits of milliseconds, then a 16-bit counter. It only
/// moves forward, even if the device clock goes back, so records made later always compare
/// greater (ADR 0002).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hlc(u64);

impl Hlc {
    const COUNTER_BITS: u32 = 16;
    const COUNTER_MAX: u64 = (1 << Self::COUNTER_BITS) - 1;

    pub fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub fn raw(&self) -> u64 {
        self.0
    }

    pub fn millis(&self) -> u64 {
        self.0 >> Self::COUNTER_BITS
    }

    pub fn counter(&self) -> u64 {
        self.0 & Self::COUNTER_MAX
    }

    fn from_parts(millis: u64, counter: u64) -> Self {
        Self((millis << Self::COUNTER_BITS) | counter)
    }

    /// The next value after `self` for a clock reading of `now_ms`.
    pub fn tick(self, now_ms: u64) -> Self {
        let now_ms = now_ms.min((1 << 48) - 1);
        if now_ms > self.millis() {
            Self::from_parts(now_ms, 0)
        } else if self.counter() < Self::COUNTER_MAX {
            Self::from_parts(self.millis(), self.counter() + 1)
        } else {
            Self::from_parts(self.millis() + 1, 0)
        }
    }
}

impl serde::Serialize for Id {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> serde::Deserialize<'de> for Id {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_round_trip() {
        let id = Id::new_v7(1_798_600_000_000, [7; 10]);
        let text = id.to_string();
        assert_eq!(text.len(), 36);
        assert_eq!(text, text.to_lowercase());
        assert_eq!(text.parse::<Id>(), Ok(id));
        assert_eq!(Id::from_slice(id.as_bytes()), Some(id));
    }

    #[test]
    fn only_the_boundary_form_parses() {
        let id = Id::new_v7(1, [0xab; 10]).to_string();
        assert_eq!(id.to_uppercase().parse::<Id>(), Err(BadId));
        assert_eq!(id.replace('-', "").parse::<Id>(), Err(BadId));
        assert_eq!("not an id".parse::<Id>(), Err(BadId));
        assert_eq!(Id::from_slice(&[0; 15]), None);
    }

    #[test]
    fn ids_sort_by_time() {
        let early = Id::new_v7(1_000, [255; 10]);
        let late = Id::new_v7(1_001, [0; 10]);
        assert!(early < late);
        assert_eq!(late.unix_ms(), 1_001);
    }

    #[test]
    fn hlc_moves_forward_even_when_the_clock_goes_back() {
        let a = Hlc::default().tick(5_000);
        let b = a.tick(4_000);
        let c = b.tick(5_000);
        let d = c.tick(6_000);
        assert!(a < b && b < c && c < d);
        assert_eq!((b.millis(), b.counter()), (5_000, 1));
        assert_eq!((d.millis(), d.counter()), (6_000, 0));
    }

    #[test]
    fn hlc_counter_overflow_moves_the_millis() {
        let full = Hlc::from_parts(10, Hlc::COUNTER_MAX);
        let next = full.tick(10);
        assert_eq!((next.millis(), next.counter()), (11, 0));
        assert!(next > full);
    }
}
