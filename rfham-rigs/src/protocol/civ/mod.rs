//!
//! This module provides implementations of the various CI-V protocol variants for Icom
//! and Xiegu transceivers.
//!

use crate::{
    error::RigError,
    protocol::{Command, Message, Protocol, Response, ResponseMessageValidator},
    transport::{Transport, pretty::ToPrettyString},
};
use core::time::Duration;
use rfham_iri::UniversalRigName;
use tracing::{error, info, trace};

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

pub const MAYBE_TWO_BYTE_COMMAND_IDS: [u8; 3] = [0x07, 0x08, 0x0F];
pub const TWO_BYTE_COMMAND_IDS: [u8; 19] = [
    0x0E, 0x13, 0x14, 0x15, 0x16, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23,
    0x24, 0x27, 0x28,
];

pub trait CivCommand: Command + Default {
    ///
    /// Construct a new command targeting the specified bus address.
    ///
    fn send_to(address: BusAddress) -> Self;

    ///
    /// Construct a new command targeting the broadcast address.
    /// See [`BusAddress::broadcast`].
    ///
    fn broadcast() -> Self;

    ///
    /// Return the bus address this command is being sent to.
    ///
    fn send_to_address(&self) -> BusAddress;

    ///
    /// Return the bus address this command is being sent from.
    /// By default the command is sent from the controller address.
    /// See [`BusAddress::controller`].
    ///
    fn send_from_address(&self) -> BusAddress;

    ///
    /// Set the bus address this command is being sent from.
    /// By default the command is sent from the controller address.
    /// See [`BusAddress::controller`].
    ///
    fn set_send_from_address(&mut self, address: BusAddress);
}

#[derive(Debug)]
pub struct CivMessageFormatter;

// ------------------------------------------------------------------------------------------------
// Private Protocol Constants
// ------------------------------------------------------------------------------------------------

/// Minimum length of a CIV message WITHOUT framing bytes: to-address, from-address, and command-id.
const MESSAGE_MIN_LENGTH: usize = 3;

/// Index of the "to" address byte in a CIV message WITHOUT framing bytes.
const MESSAGE_IDX_TO_ADDRESS: usize = 0;

/// Index of the "from" address byte in a CIV message WITHOUT framing bytes.
const MESSAGE_IDX_FROM_ADDRESS: usize = 1;

/// Index of the "command ID" byte in a CIV message WITHOUT framing bytes.
const MESSAGE_IDX_COMMAND_ID: usize = 3;

/// Index of the "sub-command ID" byte in a CIV message WITHOUT framing bytes.
const MESSAGE_IDX_SUB_COMMAND_ID: usize = 4;

const MESSAGE_PREAMBLE_BYTE: u8 = 0xFE;
const MESSAGE_TERMINATOR_BYTE: u8 = 0xFD;
const MESSAGE_OK_BYTE: u8 = 0xFB;
const MESSAGE_NG_BYTE: u8 = 0xFA;

// ------------------------------------------------------------------------------------------------
// Public Functions
// ------------------------------------------------------------------------------------------------

///
/// Return a complete "OK" response message for the given radio address.
///
#[inline(always)]
pub const fn civ_response_ok(radio_address: BusAddress) -> [u8; 3] {
    [
        BusAddress::controller().to_u8(),
        radio_address.to_u8(),
        MESSAGE_OK_BYTE,
    ]
}

///
/// Return a complete "NG" (Not Good) response message for the given radio address.
///
#[inline(always)]
pub const fn civ_response_ng(radio_address: BusAddress) -> [u8; 3] {
    [
        BusAddress::controller().to_u8(),
        radio_address.to_u8(),
        MESSAGE_NG_BYTE,
    ]
}

pub fn new_civ_protocol(port: Transport, rig_name: UniversalRigName) -> Protocol {
    Protocol::new(port, rig_name, Box::new(CivMessageValidator))
        .with_message_preamble(vec![MESSAGE_PREAMBLE_BYTE, MESSAGE_PREAMBLE_BYTE])
        .with_message_terminator(vec![MESSAGE_TERMINATOR_BYTE])
        .with_minimum_message_length(MESSAGE_MIN_LENGTH)
        .with_read_partial_delay(Duration::from_millis(10))
        .with_post_write_delay(Duration::from_millis(50))
}

// ------------------------------------------------------------------------------------------------
// Private Types
// ------------------------------------------------------------------------------------------------

#[derive(Debug)]
struct CivMessageValidator;

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl ResponseMessageValidator for CivMessageValidator {

    fn validate(
        &self,
        civ: &Protocol,
        message: Message,
    ) -> Result<Response<Message>, RigError> {
        let last_sent = civ.last_message_sent();
        trace!("CIV validate: message: {message:02X?}, last-sent: {last_sent:02X?}");

        if message.as_ref()[MESSAGE_IDX_TO_ADDRESS] != last_sent.as_ref()[MESSAGE_IDX_FROM_ADDRESS]
            || message.as_ref()[MESSAGE_IDX_FROM_ADDRESS] != last_sent.as_ref()[MESSAGE_IDX_TO_ADDRESS]
        {
            error!(
                "CIV validate: received invalid bus address pair: {:02X?} vs {:02X?}",
                &message.as_ref()[MESSAGE_IDX_TO_ADDRESS..=MESSAGE_IDX_FROM_ADDRESS],
                &last_sent.as_ref()[MESSAGE_IDX_TO_ADDRESS..=MESSAGE_IDX_FROM_ADDRESS],
            );
            Err(RigError::InvalidBusAddressPair {
                to_and_from: (
                    message.as_ref()[MESSAGE_IDX_TO_ADDRESS],
                    message.as_ref()[MESSAGE_IDX_FROM_ADDRESS],
                ),
            })
        } else if message == *last_sent {
            info!("CIV validate: received echo of last message sent.");
            Ok(Response::Echo)
        } else if message == civ_response_ok(BusAddress::new(last_sent.as_ref()[MESSAGE_IDX_TO_ADDRESS])) {
            info!(
                "CIV validate: received Protocol 'OK' response: {:02X?}",
                message
            );
            Ok(Response::Ok)
        } else if message == civ_response_ng(BusAddress::new(last_sent.as_ref()[MESSAGE_IDX_TO_ADDRESS])) {
            error!(
                "CIV validate: received Protocol 'NG' response: {:02X?}",
                message
            );
            Err(RigError::ProtocolBadCommand)
        } else {
            info!(
                "CIV validate: received some other message: {:02X?}",
                message
            );
            Ok(Response::Reply(Message::from(message)))
        }
    }
}

// ------------------------------------------------------------------------------------------------

impl ToPrettyString for CivMessageFormatter {
    fn to_pretty_string<'a, M: AsRef<[u8]>>(&self, message: M) -> String {
        fn command_id_len(first: u8) -> usize {
            if TWO_BYTE_COMMAND_IDS.contains(&first) {
                2
            } else {
                1
            }
        }
        let bytes = message.as_ref();

        if bytes.starts_with(&[MESSAGE_PREAMBLE_BYTE, MESSAGE_PREAMBLE_BYTE]) {
            let command_len = command_id_len(bytes[MESSAGE_IDX_COMMAND_ID]);
            if bytes[4] == MESSAGE_OK_BYTE {
                format!(
                    "{} {} {} {} {}",
                    Self::MESSAGE_NAME,
                    self.message_preamble(&bytes[0..2]),
                    self.protocol_envelope_bytes(&bytes[2..4]),
                    self.control_data_bytes(&bytes[4..5]),
                    self.message_terminator(&bytes[5..6])
                )
            } else if bytes[4] == MESSAGE_NG_BYTE {
                format!(
                    "{} {} {} {} {}",
                    Self::MESSAGE_NAME,
                    self.message_preamble(&bytes[0..2]),
                    self.protocol_envelope_bytes(&bytes[2..4]),
                    self.control_data_bytes(&bytes[4..5]),
                    self.message_terminator(&bytes[5..6])
                )
            } else {
                format!(
                    "{} {} {} {} {}",
                    Self::MESSAGE_NAME,
                    self.message_preamble(&bytes[0..2]),
                    self.protocol_envelope_bytes(&bytes[2..4 + command_len]),
                    self.data_bytes(&bytes[4 + command_len..bytes.len() - 1]),
                    self.message_terminator(&bytes[bytes.len() - 1..])
                )
            }
        } else {
            let command_len = command_id_len(bytes[2]);
            if bytes[2] == MESSAGE_OK_BYTE {
                format!(
                    "{} {} {} {} {}",
                    Self::MESSAGE_NAME,
                    self.open_frame(),
                    self.protocol_envelope_bytes(&bytes[0..2]),
                    self.all_control_data_bytes(&bytes[2..]),
                    self.close_frame(),
                )
            } else if bytes[2] == MESSAGE_NG_BYTE {
                format!(
                    "{} {} {} {} {}",
                    Self::MESSAGE_NAME,
                    self.open_frame(),
                    self.protocol_envelope_bytes(&bytes[0..2]),
                    self.all_control_data_bytes(&bytes[2..]),
                    self.close_frame(),
                )
            } else {
                format!(
                    "{} {} {} {} {}",
                    Self::MESSAGE_NAME,
                    self.open_frame(),
                    self.protocol_envelope_bytes(&bytes[0..2 + command_len]),
                    self.all_data_bytes(&bytes[2 + command_len..]),
                    self.close_frame(),
                )
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------
// Sub-Modules
// ------------------------------------------------------------------------------------------------

#[macro_use]
mod macros;

pub mod addr;
pub use addr::BusAddress;

pub mod bcd;
pub use bcd::BcdString;

pub mod common;

#[cfg(feature = "icom")]
pub mod icom;
