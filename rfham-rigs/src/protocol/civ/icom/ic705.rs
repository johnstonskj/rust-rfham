//!
//! Provides ..., a one-line description
//!
//! More detailed description
//!
//! # Examples
//!
//! ```rust
//! ```
//!

use core::str::FromStr;

use crate::protocol::{
    Frequency, Response,
    civ::{BcdString, BusAddress},
};

// ------------------------------------------------------------------------------------------------
// Public Macros
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

pub const DEFAULT_BUS_ADDRESS: BusAddress = BusAddress::new(0xA4);

define_civ_command!(
    "Send the frequency data (transceive)." => SendTransceiveFrequency {
        frequency: Frequency
    }
);

define_civ_command!(
    "Send the mode data (transceive)." => SendTransceiveMode {
        mode: OperatingModeAndFilter
    }
);

define_command_struct!(
    "Operating Mode.
    
Filter setting, can be skipped with command 01 (`SendTransceiveFrequency`)` and `SetOperatingMode`.
In that case, “FIL1” is selected with command 01 and the default filter setting of the operating
mode is automatically selected with command 06." => OperatingModeAndFilter {
        mode: OperatingMode,
        filter: Option<FilterSetting>
    }
);

impl Default for OperatingModeAndFilter {
    fn default() -> Self {
        Self {
            mode: OperatingMode::Fm,
            filter: None,
        }
    }
}

define_command_enum!(
    "IC-705 Operating modes" => OperatingMode {
        "Lower Sideband" => Lsb = 0,
        "Upper Sideband" => Usb = 1,
        "Amplitude Modulation" => Am = 2,
        "Continuous Wave" => Cw = 3,
        "Radio Teletype" => Rtty = 4,
        "Frequency Modulation" => Fm = 5,
        "Wideband FM" => Wfm = 6,
        "Reverse CW" => CwR = 7,
        "Reverse Teletype" => RttyR = 8,
        "Digital Voice" => Dv = 17
    }
);

define_command_enum!(
    "IC-705 Filter settings" => FilterSetting {
        "FIL1" => Fil1 = 1,
        "FIL2" => Fil2 = 2,
        "FIL3" => Fil3 = 3
    }
);

// ------------------------------------------------------------------------------------------------

define_civ_command!("Read the band edge frequencies." => GetBandEdgeFrequencies);

// ------------------------------------------------------------------------------------------------

define_civ_command!("Read the operating frequency." => GetOperatingFrequency);

define_civ_command!(
    "Set the operating frequency." => SetOperatingFrequency {
        frequency: Frequency
    }
);

// ------------------------------------------------------------------------------------------------

define_civ_command!("Read the operating mode." => GetOperatingMode);

define_civ_command!(
    "Set the operating mode." => SetOperatingMode {
        mode: OperatingModeAndFilter
    }
);

// ------------------------------------------------------------------------------------------------

define_civ_command!(
    "Select VFO A." => SelectVfoA
);

define_civ_command!(
    "Select VFO B." => SelectVfoB
);

define_civ_command!(
    "Equalize VFO A and VFO B.
    
When the split frequency operation is OFF in the Memory mode or the Call channel mode,
“FA” (NG) is returned." => EqualizeVfoAandVfoB
);

define_civ_command!(
    "Exchange VFO A and VFO B.
    
When the split frequency operation is OFF in the Memory mode or the Call channel mode,
“FA” (NG) is returned." => ExchangeVfoAandVfoB
);

// ------------------------------------------------------------------------------------------------

define_civ_command!(
    "Select the Memory channel.
    
Value: `0000`-`0099`; call channels:

- `0000` (`144C1`),
- `0001` (`144C2`),
- `0002` (`430C1`),
- `0003` (`430C2`)" => SelectMemoryChannel {
        channel: u16
    }
);

define_civ_command!(
    "Select the Memory group.
    
Value: `0000`-`0099`; call channel group: `0100`." => SelectMemoryGroup {
        group: u16
    }
);

// ------------------------------------------------------------------------------------------------

define_civ_command!(
    "Write VFO settings to memory." => WriteVfoToMemory {
        group: u16
    }
);

// ------------------------------------------------------------------------------------------------

define_civ_command!(
    "Copy memory values to VFO." => CopyMemoryToVfo {
        group: u16
    }
);

// ------------------------------------------------------------------------------------------------

define_civ_command!(
    "Clear memory settings." => ClearMemory {
        group: u16
    }
);

// ------------------------------------------------------------------------------------------------

define_civ_command!(
    "Read frequency offset." => GetFrequencyOffset
);

define_civ_command!(
    "Send frequency offset." => SetFrequencyOffset {
        set: Frequency
    }
);

// ------------------------------------------------------------------------------------------------

define_civ_command!(
    "Cancel the scan." => CancelScan
);

define_civ_command!(
    "Start a Programmed/memory scan." => StartProgrammedMemoryScan
);

define_civ_command!(
    "Start a Programmed scan." => StartProgrammedScan
);

define_civ_command!(
    "Start a ∂F scan." => StartDeltaFrequencyScan
);

define_civ_command!(
    "Start a Fine Programmed scan." => StartFineProgrammedScan
);

define_civ_command!(
    "Start a Fine ∂F scan." => StartFineDeltaFrequencyScan
);

define_civ_command!(
    "Start a Memory scan." => StartMemoryScan
);

define_civ_command!(
    "Start a Select Memory scan." => StartSelectMemoryScan
);

define_civ_command!(
    "Start a Mode Select scan." => StartModeSelectScan
);

// ------------------------------------------------------------------------------------------------
// Public Function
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

impl_civ_command!(
    SendTransceiveFrequency => 0x00
);

impl_civ_command!(
    SendTransceiveMode => 0x01
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    GetBandEdgeFrequencies => 0x02
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    GetOperatingFrequency => 0x03
);
impl_civ_command_with_response!(
    GetOperatingFrequency => 0x03, |bytes| {
        let bcd = BcdString::from_bytes(bytes)?;
        Ok(Response::Reply(Frequency::from_str(&bcd.decode_to_string())?))
    } => Frequency
);

impl_civ_command!(
    SetOperatingFrequency => 0x05 with Some |cmd: &SetOperatingFrequency| {
    BcdString::from(cmd.frequency).into_bytes()
});

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    GetOperatingMode => 0x04
);

impl_civ_command!(
    SetOperatingMode => 0x06
    with Some |cmd: &SetOperatingMode| {
        if let Some(filter) = &cmd.mode.filter {
            vec![cmd.mode.mode as u8, *filter as u8]
        } else {
            vec![cmd.mode.mode as u8]
        }
});

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    SelectVfoA => 0x07:0x00
);

impl_civ_command!(
    SelectVfoB => 0x07:0x01
);

impl_civ_command!(
    EqualizeVfoAandVfoB => 0x07:0xA0
);

impl_civ_command!(
    ExchangeVfoAandVfoB => 0x07:0xB0
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    SelectMemoryChannel => 0x08
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    SelectMemoryGroup => 0x08:0xA0
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    WriteVfoToMemory => 0x09
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    CopyMemoryToVfo => 0x0A
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    ClearMemory => 0x0B
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    GetFrequencyOffset => 0x0C
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    SetFrequencyOffset => 0x0D
);

// ------------------------------------------------------------------------------------------------

impl_civ_command!(
    CancelScan => 0xE:0x00
);

impl_civ_command!(
    StartProgrammedMemoryScan => 0xE:0x01
);

impl_civ_command!(
    StartProgrammedScan => 0xE:0x02
);

impl_civ_command!(
    StartDeltaFrequencyScan => 0xE:0x03
);

impl_civ_command!(
    StartFineProgrammedScan => 0xE:0x12
);

impl_civ_command!(
    StartFineDeltaFrequencyScan => 0xE:0x13
);

impl_civ_command!(
    StartMemoryScan => 0xE:0x22
);

impl_civ_command!(
    StartSelectMemoryScan => 0xE:0x23
);

impl_civ_command!(
    StartModeSelectScan => 0xE:0x24
);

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

    use crate::{
        OperatingMode,
        protocol::{
            Filter, Frequency,
            civ::{
                CivCommand, Command, IC_705_DEFAULT_ADDRESS,
                ic705::{
                    GetOperatingFrequency, GetVfoOperatingMode, OperatingModeData,
                    SetOperatingFrequency, SetVfoOperatingMode,
                },
            },
        },
    };

    #[test]
    fn test_get_operating_frequency() {
        assert_eq!(
            "[FE, FE, A4, E0, 03, FD]".to_string(),
            format!(
                "{:02X?}",
                GetOperatingFrequency::send_to(IC_705_DEFAULT_ADDRESS)
                    .to_message()
                    .unwrap()
            )
        );
    }

    #[test]
    fn test_set_operating_frequency() {
        assert_eq!(
            "[FE, FE, A4, E0, 05, 00, 00, 00, 50, 14, FD]".to_string(),
            format!(
                "{:02X?}",
                SetOperatingFrequency {
                    to_address: IC_705_DEFAULT_ADDRESS,
                    frequency: Frequency::from(145_000_000),
                }
                .to_message()
                .unwrap()
            )
        );
    }

    #[test]
    fn test_get_vfo_operating_mode() {
        assert_eq!(
            "[FE, FE, A4, E0, 04, FD]".to_string(),
            format!(
                "{:02X?}",
                GetVfoOperatingMode::send_to(IC_705_DEFAULT_ADDRESS,)
                    .to_message()
                    .unwrap()
            )
        );
    }

    #[test]
    fn test_set_vfo_operating_mode() {
        assert_eq!(
            "[FE, FE, A4, E0, 06, 06, 01, FD]".to_string(),
            format!(
                "{:02X?}",
                SetVfoOperatingMode {
                    to_address: IC_705_DEFAULT_ADDRESS,
                    mode: OperatingModeData {
                        mode: OperatingMode::new_wideband_frequency_modulated(),
                        filter: Some(Filter::One),
                    },
                }
                .to_message()
                .unwrap()
            )
        );
    }
}
