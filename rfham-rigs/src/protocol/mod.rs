//!
//! Provides a protocol-specific implementation for various radio communication protocols.
//!
//! Currently, this module supports the following protocols:
//!
//! - CAT (Computer Aided Transceiver)
//! - CI-V (Icom's Computer Interface)
//!
//!

#![allow(rustdoc::private_doc_tests)]

use crate::{
    error::RigError,
    transport::{Message, Transport},
};
use core::{fmt::Debug, time::Duration};
use rfham_iri::UniversalRigName;
use std::{
    io::{ErrorKind, Read, Write},
    thread,
};
use tracing::{error, info, trace, warn};

// ------------------------------------------------------------------------------------------------
// Public Traits
// ------------------------------------------------------------------------------------------------

///
/// A command is a structure that represents a specific instruction or query sent to a connected
/// device.
///
/// A command has an identifier and zero or more arguments. The command is serialized into a
/// *message*, a byte vector, that is sent to the device.
///
pub trait Command: Debug {
    fn command_id(&self) -> &[u8];

    ///
    /// This method is called before a command is sent to a device and allows the handler to ensure
    /// the command is valid  *before* sending it to the transport layer.
    ///
    /// The intent is that, given command fields are public and therefore a client may set invalid
    /// values or combinations, the command has a chance to signal this before send. It is
    /// therefore expected that the most common form of error is `InvalidArgumentValue`, although
    /// this isn't a requirement.
    ///
    fn validate(&self) -> Result<(), RigError> {
        Ok(())
    }

    ///
    /// Almost identical to [`Self::validate`] except that it gives the command a chance to adjust
    /// the values the client provided to make them valid.
    ///
    /// How the protocol handler determines whether to call `validate` or `validate_or_fix` is
    /// not yet defined.
    ///
    fn validate_or_fix(&mut self) -> Result<(), RigError> {
        Ok(())
    }

    ///
    /// Return the complete set of arguments for this command as a byte vector.
    /// Returns `None` if the command has no arguments.
    ///
    fn argument_bytes(&self) -> Result<Option<Vec<u8>>, RigError> {
        Ok(None)
    }

    ///
    /// Convert this command to a message that can be sent to the device.
    ///
    fn to_message(&self) -> Result<Message<'_>, RigError>;
}

///
/// Some commands expect a response from the device, this trait is implemented for those commands
/// and provides the necessary methods to handle the response.
///
pub trait CommandWithResponse: Command {
    ///
    /// The type of the parsed response returned by the [`parse`] method.
    type Response: Debug;

    ///
    /// Returns the expected length of the data in the response body.
    ///
    /// If this method returns zero the protocol handcler *may* choose not to call
    /// the `parse` method.
    ///
    fn expected_response_length(&self) -> usize {
        0
    }

    ///
    /// Parse the response message from a validated [`Message`] object.
    ///
    /// This message has already been validated by the [`ResponseMessageValidator`]
    /// and has also had any protocol preamble and terminator removed.
    ///
    fn parse(&self, message: &Response<Message<'_>>) -> Result<Response<Self::Response>, RigError>;
}

pub trait ResponseMessageValidator: Debug {
    type ResponseType: Debug;

    ///
    /// Called by the [`Protocol::receive`](#method.receive) method to decode
    /// a message buffer into an optional [`Message`] object.
    ///
    /// Specifically, the implementation should follow the rules:
    ///
    /// 1. If the message is a protocol-specific success message, return `Ok(None)`.
    /// 2. If the message is a protocol-specific error message, return `Err(RigError)`,
    ///    translating to the appropriate `RigError` variant.
    /// 3. If the message is an echo of a previously sent command, it should be ignored
    ///    and `Ok(None)` returned.
    /// 4. If the message is a valid message response, it should be returned as
    ///    `Ok(Some(Message))`.
    /// 5. If the message cannot be decoded, `Err(RigError)` should be returned.
    ///
    /// **Note**: the byte slice provided has already had any protocol-specific framing
    /// (preamble and terminator) removed.
    ///
    fn validate(
        &self,
        protocol: &Protocol,
        frame: Vec<u8>,
    ) -> Result<Response<Self::ResponseType>, RigError>;
}

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Debug)]
pub struct Protocol {
    // ========== connected rig ==========
    rig_name: UniversalRigName,
    // ========== transport connection ==========
    port: Transport,
    // ========== protocol timing configuration ==========
    post_write_delay: Duration,
    read_partial_delay: Duration,
    // ========== protocol state management ==========
    last_message_sent: Vec<u8>,
    last_message_received: Vec<u8>,
    // ========== protocol-specific components ==========
    message_preamble: Vec<u8>,
    message_terminator: Vec<u8>,
    minimum_message_length: usize,
    validator: Box<dyn ResponseMessageValidator>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Response<T> {
    Ok,
    Echo,
    Reply(T),
    TimedOut,
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

const NO_DELAY: Duration = Duration::from_millis(0);

impl Protocol {
    pub fn new(
        port: Transport,
        rig_name: UniversalRigName,
        validator: Box<dyn ResponseMessageValidator<ResponseType = Message<'_>>>,
    ) -> Self {
        info!("CivWrapper::new(..., {rig_name:?})");
        assert!(rig_name.is_rig(), "UniversalRigName must be a rig name");
        Self {
            rig_name,
            port,
            post_write_delay: Duration::from_millis(0),
            read_partial_delay: Duration::from_millis(0),
            last_message_sent: Vec::new(),
            last_message_received: Vec::new(),
            message_preamble: Vec::new(),
            message_terminator: Vec::new(),
            minimum_message_length: 0,
            validator,
        }
    }

    pub fn with_post_write_delay(mut self, delay: Duration) -> Self {
        self.post_write_delay = delay;
        self
    }

    pub fn with_read_partial_delay(mut self, delay: Duration) -> Self {
        self.read_partial_delay = delay;
        self
    }

    pub fn with_message_preamble(mut self, preamble: Vec<u8>) -> Self {
        self.message_preamble = preamble;
        self
    }

    pub fn with_message_terminator(mut self, terminator: Vec<u8>) -> Self {
        self.message_terminator = terminator;
        self
    }

    pub fn with_minimum_message_length(mut self, length: usize) -> Self {
        self.minimum_message_length = length;
        self
    }

    ///
    /// First send a message using the [`send`](#tymethod.send) method, and if this succeeds, return
    /// the value of the [`receive`](#tymethod.receive) method. This method also uses the type
    /// signature to also convert from the lower-level method's return type of `Vec<u8>` to a
    /// response object that implements [`CommandWithResponse`].
    ///
    pub fn send_and_receive<C>(&mut self, command: C) -> Result<Response<C::Response>, RigError>
    where
        C: Command + CommandWithResponse,
    {
        trace!("ProtocolHandler::send_and_receive({command:?})");

        command.validate()?;

        self.send(&command)?;
        match self.receive() {
            Err(e) => Err(e),
            Ok(Response::Reply(response)) => Ok(Response::Reply(command.parse(&response)?)),
            Ok(Response::Echo) => Ok(Response::Echo),
            Ok(Response::TimedOut) => Ok(Response::TimedOut),
            Err(e) => Err(e),
        }
    }

    ///
    /// Send the command provided.
    ///
    pub fn send<C>(&mut self, command: &C) -> Result<(), RigError>
    where
        C: Command,
    {
        info!(
            "ProtocolHandler::send({command:?}) with post_write_delay: {:?}",
            self.post_write_delay()
        );
        let message = command.to_message()?;

        let message_buffer: Vec<u8> = self
            .message_preamble()
            .iter()
            .copied()
            .chain(message.as_bytes().iter().copied())
            .chain(self.message_terminator().iter().copied())
            .collect();

        info!("ProtocolHandler::sending {message_buffer:02X?}");
        self.port.write_all(&message_buffer)?;

        self.last_message_sent = message.to_vec();

        if self.post_write_delay() > NO_DELAY {
            thread::sleep(self.post_write_delay());
        }

        Ok(())
    }

    ///
    /// Attempt to receive a message. If successful it returns a [`Message`] object wrapped in `Some`.
    ///
    pub fn receive<'a>(&mut self) -> Result<Response<Message<'a>>, RigError> {
        trace!(
            "ProtocolHandler::receive() with read_partial_delay: {:?}",
            self.read_partial_delay
        );
        let mut response = [0u8; 64];
        let mut total_length = 0;
        let preamble_length = self.message_preamble().len();
        let terminator_length = self.message_terminator().len();
        let min_response_length =
            preamble_length + self.minimum_message_length() + terminator_length;

        loop {
            match self.port.read(&mut response[total_length..]) {
                Ok(length) if (total_length + length) >= min_response_length => {
                    info!(
                        "ProtocolHandler::receive: read {length} (total: {}) bytes => {:02X?}",
                        total_length + length,
                        &response[total_length..total_length + length]
                    );
                    total_length += length;
                    if !response[..total_length].starts_with(self.message_preamble()) {
                        error!("ProtocolHandler::receive: received message with invalid preamble",);
                        return Err(RigError::InvalidProtocolFraming);
                    }
                    if !response[..total_length].ends_with(self.message_terminator()) {
                        error!(
                            "ProtocolHandler::receive: received message with invalid terminator",
                        );
                        return Err(RigError::InvalidProtocolFraming);
                    }
                    break;
                }
                Ok(_) => {
                    warn!("ProtocolHandler::receive read 0 bytes, retrying");
                }
                Err(e) if e.kind() == ErrorKind::TimedOut => {
                    info!("ProtocolHandler::receive timed out");
                    return Ok(Response::TimedOut);
                }
                Err(e) => {
                    error!("ProtocolHandler::receive encountered a read error: {:?}", e);
                    return Err(e.into());
                }
            }
            if self.read_partial_delay > NO_DELAY {
                thread::sleep(self.read_partial_delay);
            }
        }

        info!("ProtocolHandler::receive; calling protocol-specific validator",);
        self.validator.validate(
            self,
            response[preamble_length..total_length - terminator_length].to_vec(),
        )
    }

    ///
    /// Return any bytes used as a preamble, or protocol identifier before the command id.
    ///
    pub const fn message_preamble(&self) -> &[u8] {
        self.message_preamble.as_slice()
    }

    ///
    /// Return any bytes used as a terminator after the command and its arguments.
    ///
    pub const fn message_terminator(&self) -> &[u8] {
        self.message_terminator.as_slice()
    }

    ///
    /// Return the minimum length of a valid message for this protocol, excluding any
    /// protocol preamble or terminator bytes.
    ///
    pub const fn minimum_message_length(&self) -> usize {
        self.minimum_message_length
    }

    ///
    /// Return the underlying connection this handler reads and writes to.
    ///
    pub const fn port(&mut self) -> &mut Transport {
        &mut self.port
    }

    ///
    /// Return the name of the currently connected rig.
    ///
    pub const fn rig_name(&self) -> &UniversalRigName {
        &self.rig_name
    }

    ///
    /// Return the delay duration to wait after a partial read, assuming that the
    /// radio is busy; this tends to be a small duration in the tens of milliseconds.
    ///
    pub const fn read_partial_delay(&self) -> Duration {
        self.read_partial_delay
    }

    ///
    /// Return the delay duration to wait after writing a message, assuming that the
    /// radio will take time to process the message before responding; this tends to
    /// be a small duration in the tens of milliseconds.
    ///
    pub const fn post_write_delay(&self) -> Duration {
        self.post_write_delay
    }

    ///
    /// Return the last message sent by this protocol handler, without framing bytes.
    ///
    pub const fn last_message_sent(&self) -> &[u8] {
        self.last_message_sent.as_slice()
    }

    ///
    /// Return the last message received by this protocol handler, without framing bytes.
    ///
    pub const fn last_message_received(&self) -> &[u8] {
        self.last_message_received.as_slice()
    }
}

// ------------------------------------------------------------------------------------------------
// Sub-Modules
// ------------------------------------------------------------------------------------------------

#[macro_use]
mod macros;

pub mod frequency;
pub use frequency::{Frequency, SignedFrequency};

#[cfg(feature = "proto-cat")]
pub mod cat;

#[cfg(feature = "proto-civ")]
pub mod civ;
