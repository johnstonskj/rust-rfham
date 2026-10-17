//!
//! This module provides implementations of the various CAT protocols for various transceivers and
//! amplifiers, including Elecraft, Kenwood, Yaesu and others.
//!
//! CAT is a serial protocol, primarily using ASCII text commands, with one or more characters for
//! the command identifier, followed by optional arguments, and terminated with a semicolon (`;`).
//! Beyond that and some very basic *similar commands*, the protocol is largely vendor-, and in many
//! cases model-, specific.
//!
//! # Modules
//!
//! The modules `elecraft`, `kenwood`, and `yaesu` **are** the public API and implementations
//! of the CAT protocol for the respective vendors/families. Each of these modules contains
//! sub-modules based on model families or other logical groupings.
//!
//! The module `common` contains validation, parsing, and formatting functions used
//! by the various CAT command implementations, and is also *not*considered part of the public API.
//!

use crate::{
    error::RigError,
    protocol::{Command, CommandWithResponse, Protocol, Response, ResponseMessageValidator},
    transport::{Message, Transport},
};
use core::{fmt::Debug, time::Duration};
use rfham_iri::UniversalRigName;
use tracing::{error, info};

// ------------------------------------------------------------------------------------------------
// Public Functions
// ------------------------------------------------------------------------------------------------

pub fn new_cat_protocol(port: Transport, rig_name: UniversalRigName) -> Protocol {
    Protocol::new(port, rig_name, Box::new(CatMessageValidator))
        .with_message_terminator(vec![b';'])
        .with_read_partial_delay(Duration::from_millis(100))
        .with_post_write_delay(Duration::from_millis(150))
}

// ------------------------------------------------------------------------------------------------
// Private Types
// ------------------------------------------------------------------------------------------------

#[derive(Debug)]
struct CatMessageValidator;

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl ResponseMessageValidator for CatMessageValidator {
    type ResponseType = Message<'_>;

    fn validate(
        &self,
        cat: &Protocol,
        message: Vec<u8>,
    ) -> Result<Response<Message<'_>>, RigError> {
        let last_sent = cat.last_message_sent();
        if message == last_sent {
            info!("CAT decode received echo of last message sent.");
            Ok(Response::Echo)
        } else if message == &[b'?'] {
            error!("CAT decode received state or syntax error response");
            Err(RigError::ProtocolBadCommand)
        } else if message == &[b'E'] {
            error!("CAT decode received communication error response");
            Err(RigError::ProtocolCommunicationError)
        } else if message == &[b'O'] {
            error!("CAT decode received overflow error response");
            Err(RigError::ProtocolBufferOverflow)
        } else {
            info!("CAT decode received some other message: {:02X?}", message);
            Ok(Response::Reply(Message::from(message)))
        }
    }
}

// ------------------------------------------------------------------------------------------------
// Sub-Modules
// ------------------------------------------------------------------------------------------------

#[macro_use]
mod macros;

pub mod common;

#[cfg(feature = "elecraft")]
pub mod elecraft;

#[cfg(feature = "kenwood")]
pub mod kenwood;

#[cfg(feature = "yaesu")]
pub mod yaesu;
