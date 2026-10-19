//!
//! Operating modes and repeater duplex offsets for RFHAM.
//!
//!

use serde_with::{DeserializeFromStr, SerializeDisplay};
use strum::{AsRefStr, Display, EnumIs, EnumIter, EnumString};

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    DeserializeFromStr,
    SerializeDisplay,
    AsRefStr,
    Display,
    EnumIs,
    EnumString,
    EnumIter,
)]
pub enum OperatingMode {
    // --------------------------------------------------------------------------------------------
    // Morse modes
    // --------------------------------------------------------------------------------------------
    #[strum(serialize = "CW")]
    ContinuousWave,

    #[strum(serialize = "MCW")]
    ModulatedContinuousWave,

    #[strum(serialize = "CW-R")]
    ContinuousWaveReverse,

    #[strum(serialize = "FSK")]
    FrequencyShiftKeyed,

    // --------------------------------------------------------------------------------------------
    // Analog voice modes
    // --------------------------------------------------------------------------------------------
    #[strum(serialize = "AM")]
    AmplitudeModulated,

    #[strum(serialize = "FM")]
    FrequencyModulated,

    #[strum(serialize = "PM")]
    PhaseModulated,

    #[strum(serialize = "WFM")]
    WidebandFrequencyModulated,

    #[strum(serialize = "LSB")]
    LowerSideBand,

    #[strum(serialize = "USB")]
    UpperSideBand,

    #[strum(serialize = "SSB")]
    SingleSideBand,

    // --------------------------------------------------------------------------------------------
    // Digital voice modes
    // --------------------------------------------------------------------------------------------
    #[strum(serialize = "D-STAR")]
    DStar,

    #[strum(serialize = "FreeDV")]
    FreeDV,

    #[strum(serialize = "DMR")]
    DigitalMobileRadio,

    #[strum(serialize = "Fusion")]
    SystemFusion,

    // --------------------------------------------------------------------------------------------
    // Image/television modes
    // --------------------------------------------------------------------------------------------
    #[strum(serialize = "FSTV")]
    FastScanTelevision,

    #[strum(serialize = "SSTV")]
    SlowScanTelevision,

    #[strum(serialize = "Fax")]
    Facsimile,

    // --------------------------------------------------------------------------------------------
    // Analog data modes
    // --------------------------------------------------------------------------------------------
    #[strum(serialize = "RTTY")]
    RadioTeletype,

    #[strum(serialize = "RTTY-R")]
    RadioTeletypeReverse,

    // --------------------------------------------------------------------------------------------
    // Digital data modes
    // --------------------------------------------------------------------------------------------
    #[strum(serialize = "FT8")]
    FT8,

    #[strum(serialize = "FT4")]
    FT4,

    Unknown,
}

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    DeserializeFromStr,
    SerializeDisplay,
    AsRefStr,
    Display,
    EnumIs,
    EnumString,
    EnumIter,
)]
pub enum RepeaterDuplexOffset {
    #[strum(serialize = "DUP+")]
    Plus,
    #[strum(serialize = "DUP-")]
    Minus,
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl OperatingMode {
    pub fn is_morse(&self) -> bool {
        matches!(
            self,
            Self::ContinuousWave | Self::ModulatedContinuousWave | Self::ContinuousWaveReverse
        )
    }

    pub fn is_digital(&self) -> bool {
        matches!(
            self,
            Self::DStar
                | Self::FreeDV
                | Self::DigitalMobileRadio
                | Self::SystemFusion
                | Self::FT8
                | Self::FT4
        )
    }

    pub fn is_analog(&self) -> bool {
        !self.is_digital()
    }

    pub fn is_voice(&self) -> bool {
        matches!(
            self,
            Self::AmplitudeModulated
                | Self::FrequencyModulated
                | Self::PhaseModulated
                | Self::WidebandFrequencyModulated
                | Self::LowerSideBand
                | Self::UpperSideBand
                | Self::SingleSideBand
                | Self::DStar
                | Self::FreeDV
                | Self::DigitalMobileRadio
                | Self::SystemFusion
        )
    }

    pub fn is_data(&self) -> bool {
        matches!(
            self,
            Self::RadioTeletype | Self::RadioTeletypeReverse | Self::FT8 | Self::FT4
        )
    }

    pub fn is_image(&self) -> bool {
        matches!(
            self,
            Self::FastScanTelevision | Self::SlowScanTelevision | Self::Facsimile
        )
    }
}
