//!
//! Provides ..., a one-line description
//!
//! More detailed description
//!
//! # Examples
//!

use crate::error::LogError;
use chrono::{DateTime, NaiveDate, Utc};
use core::{fmt::Display, str::FromStr};
use rfham_core::{
    agencies::Agency, callsigns::CallSign, countries::CountryCode, licenses::LicenseClass,
    modes::OperatingMode,
};
use rfham_itu::allocations::AllocationBand;
use rfham_maidenhead::MaidenheadLocator;
use rfham_rigs::protocol::{Frequency, SignedFrequency};
use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use strum::{EnumIs, EnumIter, FromRepr};
use tracing::error;
use uuid::Uuid;

// ------------------------------------------------------------------------------------------------
// Public Macros
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Public Datatypes
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
pub struct PrincipalId(String);

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, DeserializeFromStr, SerializeDisplay,
)]
pub struct Key(Uuid);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
pub struct Timestamp(DateTime<Utc>);

// ------------------------------------------------------------------------------------------------
// Public Entity Meta Types
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct EntityId {
    pub id: Key,
    pub meta: Metadata,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct DependentEntityId {
    pub id: Key,
    pub parent_id: Key,
    pub meta: Metadata,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Metadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_hash: Option<String>,
    pub created: StorageEventMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified: Option<StorageEventMetadata>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct StorageEventMetadata {
    pub timestamp: Timestamp,
    pub principal: PrincipalId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acting_as: Option<PrincipalId>,
}

// ------------------------------------------------------------------------------------------------
// Public Entity Types
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Operator {
    identity: EntityId,
    #[serde(flatten)]
    user: NewOperator,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct NewOperator {
    full_name: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    licenses: Vec<License>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_station: Option<Key>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_log: Option<Key>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct License {
    id: EntityId,
    agency: Agency,
    class: LicenseClass,
    issued: NaiveDate,
    #[serde(skip_serializing_if = "Option::is_none")]
    expires: Option<NaiveDate>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ContactLog {
    id: EntityId,
    owner: PrincipalId,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    purpose: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_station: Option<Key>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_log: Option<Key>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<Note>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Contact {
    id: DependentEntityId,
    #[serde(skip_serializing_if = "Option::is_none")]
    started_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    completed_at: Option<Timestamp>,
    other_station: Station,
    #[serde(skip_serializing_if = "Option::is_none")]
    club_callsign: Option<CallSign>,
    #[serde(skip_serializing_if = "Option::is_none")]
    frequency: Option<Frequency>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repeater_offset: Option<SignedFrequency>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allocation_band: Option<AllocationBand>,
    mode: OperatingMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    received_signal_report: Option<SignalReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sent_signal_report: Option<SignalReport>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<Note>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Station {
    id: EntityId,
    callsign: CallSign,
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    location: Option<StationLocation>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<Note>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct StationLocation {
    id: DependentEntityId,
    locator_grid: MaidenheadLocator,
    #[serde(skip_serializing_if = "Option::is_none")]
    elevation: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tz_offset: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    itu_zone: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cq_zone: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Competition {}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Tag {
    label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    in_group: Option<TagGroup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    font_icon: Option<char>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct TagGroup {
    label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    // colors?
}

// ------------------------------------------------------------------------------------------------
// Public Non-Entity Types
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Address {
    #[serde(skip_serializing_if = "Option::is_none")]
    street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    street_line_2: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    county_or_district: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    state_or_province: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    postal_code: Option<String>,
    country: CountryCode,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Note {
    time: Timestamp,
    text: String, // any text EXCLUDING Unicode control characters (U+0000 through U+001F) and the delete character (U+007F).
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct SignalReport {
    readability: Readability,
    signal_strength: SignalStrength,
    db_over_s9: Option<u8>,
    tone: Option<Tone>,
    signal_distorted_by_auroral_propagation: bool,
    frequency_shift_at_key_on_off: bool,
    frequency_drift: bool,
    key_clicks: bool,
    signal_distorted_by_multipath_propagation: bool,
    signal_distorted_by_scatter_propagation: bool,
    exceptionally_stable_frequency: bool,
}

// ------------------------------------------------------------------------------------------------
// Public Type Enums
// ------------------------------------------------------------------------------------------------

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Deserialize,
    Serialize,
    EnumIs,
    EnumIter,
    FromRepr,
)]
#[repr(u8)]
pub enum Readability {
    /// Completely unreadable.
    Unreadable = 1,
    /// Barely readable, occasional words distinguishable.
    BarelyReadable = 2,
    /// Readable with considerable difficulty.
    ReadableWithDifficulty = 3,
    /// Readable with practically no difficulty.
    PracticallyReadable = 4,
    /// Perfectly readable
    PerfectlyReadable = 5,
}

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Deserialize,
    Serialize,
    EnumIs,
    EnumIter,
    FromRepr,
)]
#[repr(u8)]
pub enum SignalStrength {
    /// Faint, signal is barely perceptible
    Faint = 1,
    VeryWeak = 2,
    Weak = 3,
    Fair = 4,
    FairlyGood = 5,
    Good = 6,
    ModeratelyStrong = 7,
    Strong = 8,
    ExtremelyStrong = 9,
}

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Deserialize,
    Serialize,
    EnumIs,
    EnumIter,
    FromRepr,
)]
#[repr(u8)]
pub enum Tone {
    /// 60 Hz AC or less, very rough and broad
    ExtremelyRough = 1,
    /// 60 Hz AC or less, very rough and broad
    VeryRough = 2,
    /// Rough AC tone, rectified but not filtered
    Rough = 3,
    /// Rough note, some trace of filtering
    RatherRough = 4,
    /// Filtered rectified AC but strongly ripple-modulated
    MusicallyModulated = 5,
    /// Filtered tone, definite trace of ripple modulation
    Modulated = 6,
    /// Near pure tone, trace of ripple modulation
    NearPure = 7,
    /// Near perfect tone, slight trace of modulation
    NearPerfect = 8,
    /// Perfect tone, no trace of ripple or modulation of any kind
    Perfect = 9,
}

// ------------------------------------------------------------------------------------------------
// Public Functions
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Private Macros
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Private Types
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl PrincipalId {}

// ------------------------------------------------------------------------------------------------

impl Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", self.0.hyphenated())
    }
}

impl Default for Key {
    fn default() -> Self {
        Self(Uuid::now_v7())
    }
}

impl From<Key> for Uuid {
    fn from(key: Key) -> Self {
        key.0
    }
}

impl TryFrom<Uuid> for Key {
    type Error = LogError;

    fn try_from(value: Uuid) -> Result<Self, Self::Error> {
        if value.get_version_num() != 7 {
            Err(LogError::Deserialization("Key"))
        } else {
            Ok(Self(value))
        }
    }
}

impl FromStr for Key {
    type Err = LogError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let raw_uuid = Uuid::parse_str(s).map_err(|e| {
            error!("Failed to parse Key (UUID) from string: {s}, error: {e}");
            LogError::Deserialization("Key")
        })?;
        Self::try_from(raw_uuid)
    }
}

// ------------------------------------------------------------------------------------------------

impl Display for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", self.0.format("%F %T"))
    }
}

impl FromStr for Timestamp {
    type Err = LogError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            DateTime::parse_from_str(s, "%F %T")
                .map_err(|e| {
                    error!("Failed to parse Timestamp from string: {s}, error: {e}");
                    LogError::Deserialization("Timestamp")
                })?
                .into(),
        ))
    }
}

impl Default for Timestamp {
    fn default() -> Self {
        Self(Utc::now())
    }
}

impl Timestamp {
    pub fn as_seconds(&self) -> i64 {
        self.0.timestamp()
    }

    pub fn from_seconds(seconds: i64) -> Self {
        Self(DateTime::<Utc>::from_timestamp_secs(seconds).unwrap())
    }
}

// ------------------------------------------------------------------------------------------------

impl Display for SignalReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(
            f,
            "{}{}",
            self.readability as u8, self.signal_strength as u8
        )?;
        if let Some(db_over_s9) = self.db_over_s9 {
            write!(f, "+{db_over_s9}")?;
        }
        if let Some(tone) = self.tone {
            write!(f, "{}", tone as u8)?;
        }
        if self.signal_distorted_by_auroral_propagation {
            write!(f, "A")?;
        }
        if self.frequency_shift_at_key_on_off {
            write!(f, "C")?;
        }
        if self.frequency_drift {
            write!(f, "D")?;
        }
        if self.key_clicks {
            write!(f, "K")?;
        }
        if self.signal_distorted_by_multipath_propagation {
            write!(f, "M")?;
        }
        if self.signal_distorted_by_scatter_propagation {
            write!(f, "S")?;
        }
        if self.exceptionally_stable_frequency {
            write!(f, "X")?;
        }
        Ok(())
    }
}

impl FromStr for SignalReport {
    type Err = LogError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        let readability = chars
            .next()
            .ok_or(LogError::Deserialization("SignalReport"))?
            .to_digit(10)
            .ok_or(LogError::Deserialization("SignalReport"))?;
        let signal_strength = chars
            .next()
            .ok_or(LogError::Deserialization("SignalReport"))?
            .to_digit(10)
            .ok_or(LogError::Deserialization("SignalReport"))?;

        let mut report = SignalReport::new(
            Readability::from_repr(readability as u8)
                .ok_or(LogError::Deserialization("SignalReport"))?,
            SignalStrength::from_repr(signal_strength as u8)
                .ok_or(LogError::Deserialization("SignalReport"))?,
        );

        while let Some(c) = chars.next() {
            match c {
                '+' => {
                    // parse db_over_s9
                    let db_str: String =
                        chars.by_ref().take_while(|c| c.is_ascii_digit()).collect();
                    report = report.with_db_over_s9(db_str.parse::<u8>().map_err(|_| {
                        error!("Failed to parse db_over_s9 from string: {}", db_str);
                        LogError::Deserialization("SignalReport")
                    })?);
                }
                'A' => report = report.with_signal_distorted_by_auroral_propagation(),
                'C' => report = report.with_frequency_shift_at_key_on_off(),
                'D' => report = report.with_frequency_drift(),
                'K' => report = report.with_key_clicks(),
                'M' => report = report.with_signal_distorted_by_multipath_propagation(),
                'S' => report = report.with_signal_distorted_by_scatter_propagation(),
                'X' => report = report.with_exceptionally_stable_frequency(),
                d if d.is_ascii_digit() => {
                    // parse tone
                    report = report.with_tone(
                        Tone::from_repr(d.to_digit(10).unwrap() as u8)
                            .ok_or(LogError::Deserialization("SignalReport"))?,
                    );
                }
                _ => {
                    error!("Unexpected character {c:?} in SignalReport");
                    return Err(LogError::Deserialization("SignalReport"));
                }
            }
        }
        Ok(report)
    }
}

impl SignalReport {
    pub fn new(readability: Readability, signal_strength: SignalStrength) -> Self {
        Self {
            readability,
            signal_strength,
            db_over_s9: None,
            tone: None,
            signal_distorted_by_auroral_propagation: false,
            frequency_shift_at_key_on_off: false,
            frequency_drift: false,
            key_clicks: false,
            signal_distorted_by_multipath_propagation: false,
            signal_distorted_by_scatter_propagation: false,
            exceptionally_stable_frequency: false,
        }
    }

    pub fn new_cw(readability: Readability, signal_strength: SignalStrength, tone: Tone) -> Self {
        Self {
            readability,
            signal_strength,
            db_over_s9: None,
            tone: Some(tone),
            signal_distorted_by_auroral_propagation: false,
            frequency_shift_at_key_on_off: false,
            frequency_drift: false,
            key_clicks: false,
            signal_distorted_by_multipath_propagation: false,
            signal_distorted_by_scatter_propagation: false,
            exceptionally_stable_frequency: false,
        }
    }

    pub fn with_tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn with_db_over_s9(mut self, db_over_s9: u8) -> Self {
        self.db_over_s9 = Some(db_over_s9);
        self
    }

    pub fn with_signal_distorted_by_auroral_propagation(mut self) -> Self {
        self.signal_distorted_by_auroral_propagation = true;
        self
    }

    pub fn with_frequency_shift_at_key_on_off(mut self) -> Self {
        self.frequency_shift_at_key_on_off = true;
        self
    }

    pub fn with_frequency_drift(mut self) -> Self {
        self.frequency_drift = true;
        self
    }

    pub fn with_key_clicks(mut self) -> Self {
        self.key_clicks = true;
        self
    }

    pub fn with_signal_distorted_by_multipath_propagation(mut self) -> Self {
        self.signal_distorted_by_multipath_propagation = true;
        self
    }

    pub fn with_signal_distorted_by_scatter_propagation(mut self) -> Self {
        self.signal_distorted_by_scatter_propagation = true;
        self
    }

    pub fn with_exceptionally_stable_frequency(mut self) -> Self {
        self.exceptionally_stable_frequency = true;
        self
    }
}

// ------------------------------------------------------------------------------------------------
// Private Functions
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Sub-Modules
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Unit Tests
// ------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signal_report_display_simple() {
        assert_eq!(
            "59",
            SignalReport::new(
                Readability::PerfectlyReadable,
                SignalStrength::ExtremelyStrong,
            )
            .to_string()
            .as_str()
        )
    }

    #[test]
    fn test_signal_report_parse_simple() {
        assert_eq!(
            SignalReport::new(
                Readability::PerfectlyReadable,
                SignalStrength::ExtremelyStrong,
            ),
            SignalReport::from_str("59").unwrap()
        )
    }

    #[test]
    fn test_signal_report_display_simple_with_db() {
        assert_eq!(
            "59+10",
            SignalReport::new(
                Readability::PerfectlyReadable,
                SignalStrength::ExtremelyStrong,
            )
            .with_db_over_s9(10)
            .to_string()
            .as_str()
        )
    }

    #[test]
    fn test_signal_report_parse_simple_with_db() {
        assert_eq!(
            SignalReport::new(
                Readability::PerfectlyReadable,
                SignalStrength::ExtremelyStrong,
            )
            .with_db_over_s9(10),
            SignalReport::from_str("59+10").unwrap()
        )
    }

    #[test]
    fn test_signal_report_display_cw() {
        assert_eq!(
            "599",
            SignalReport::new_cw(
                Readability::PerfectlyReadable,
                SignalStrength::ExtremelyStrong,
                Tone::Perfect
            )
            .to_string()
            .as_str()
        )
    }

    #[test]
    fn test_signal_report_parse_cw() {
        assert_eq!(
            SignalReport::new_cw(
                Readability::PerfectlyReadable,
                SignalStrength::ExtremelyStrong,
                Tone::Perfect
            ),
            SignalReport::from_str("599").unwrap()
        )
    }

    #[test]
    fn test_signal_report_display_cw_with_clicks() {
        assert_eq!(
            "599K",
            SignalReport::new_cw(
                Readability::PerfectlyReadable,
                SignalStrength::ExtremelyStrong,
                Tone::Perfect
            )
            .with_key_clicks()
            .to_string()
            .as_str()
        )
    }

    #[test]
    fn test_signal_report_parse_cw_with_clicks() {
        assert_eq!(
            SignalReport::new_cw(
                Readability::PerfectlyReadable,
                SignalStrength::ExtremelyStrong,
                Tone::Perfect
            )
            .with_key_clicks(),
            SignalReport::from_str("599K").unwrap()
        )
    }
}
