//!
//! Provides a protocol-specific implementation for various radio communication protocols.
//!
//! Currently, this module supports the following protocols:
//!
//! - CAT (Computer Aided Transceiver)
//! - CI-V (Icom's Computer Interface)
//!
//!

use smallvec::SmallVec;
use crate::error::RigError;

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

pub const MESSAGE_INTERNAL_BUFFER_LENGTH: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Message(Box<smallvec::SmallVec<[u8; MESSAGE_INTERNAL_BUFFER_LENGTH]>>);

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl std::fmt::Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            write!(
                f,
                "Message [{}]",
                self.as_bytes()
                    .iter()
                    .map(|b| if b.is_ascii_graphic() {
                        format!(" {}", *b as char)
                    } else {
                        format!("{:02X?}", b)
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        } else {
            write!(f, "Message {:02X?}", self.as_bytes())
        }
    }
}

impl From<smallvec::SmallVec<[u8; MESSAGE_INTERNAL_BUFFER_LENGTH]>> for Message {
    fn from(sv: smallvec::SmallVec<[u8; MESSAGE_INTERNAL_BUFFER_LENGTH]>) -> Self {
        Message(Box::new(sv))
    }
}

impl From<Vec<u8>> for Message {
    fn from(vec: Vec<u8>) -> Self {
        Message(Box::new(smallvec::SmallVec::from_vec(vec)))
    }
}

impl From<&[u8]> for Message {
    fn from(slice: &[u8]) -> Self {
        Message(Box::new(smallvec::SmallVec::from_slice(slice)))
    }
}

impl From<&Message> for Vec<u8> {
    fn from(message: &Message) -> Self {
        message.0.to_vec()
    }
}

impl PartialEq<&[u8]> for Message {
    fn eq(&self, other: &&[u8]) -> bool {
        self.as_bytes() == *other
    }
}

impl PartialEq<[u8]> for Message {
    fn eq(&self, other: &[u8]) -> bool {
        self.as_bytes() == other
    }
}

impl<const N: usize> PartialEq<[u8; N]> for Message {
    fn eq(&self, other: &[u8; N]) -> bool {
        self.as_bytes() == other
    }
}

impl PartialEq<Vec<u8>> for Message {
    fn eq(&self, other: &Vec<u8>) -> bool {
        self.as_bytes() == other.as_slice()
    }
}

impl AsRef<[u8]> for Message {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl Default for Message {
    fn default() -> Self {
        Message(Box::new(SmallVec::default()))
    }
}

impl Message {
    ///
    /// Construct a new message with the specified length, initialized with zeros.
    ///
    pub fn with_capacity(n: usize) -> Self {
        Message(Box::new(SmallVec::with_capacity(n)))
    }

    ///
    /// Return the underlying byte slice of the message.
    ///
    pub fn as_bytes(&self) -> &[u8] {
        &self.0.as_slice()
    }

    ///
    /// Return the underlying byte slice of the message converted to ASCII bytes.
    ///
    pub fn as_ascii_digits(&self) -> Result<Vec<u8>, RigError> {
        self.as_bytes().iter().map(|b| {
            if b.is_ascii_digit() {
                Ok(*b - b'0')
            } else {
                Err(RigError::InvalidAsciiByte { byte: *b })
            }
        }).collect()
    }

    ///
    /// Return the length of the underlying byte slice of the message.
    ///
    pub fn len(&self) -> usize {
        self.0.len()
    }

    ///
    /// Return `true` if the underlying byte slice of the message is empty.
    ///
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    ///
    /// Return the underlying data as a small vector of bytes.
    ///
    pub fn to_vec(&self) -> SmallVec<[u8; MESSAGE_INTERNAL_BUFFER_LENGTH]> {
        *self.0.clone()
    }
}
