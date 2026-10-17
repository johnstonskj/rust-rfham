//!
//! Pretty-printing utilities for CIV protocol messages.
//!

use colored::Colorize;
use core::fmt::Display;

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MessageDirection {
    Broadcast,
    Send,
    Receive,
    ReceiveEcho,
}

pub trait ToPrettyString {
    const MESSAGE_NAME: &str = "Message";
    const MESSAGE_FRAME_PAIR: [char; 2] = ['⟨', '⟩'];
    const MESSAGE_DATA_PAIR: [char; 2] = ['[', ']'];

    fn to_pretty_string<'a, M: AsRef<[u8]>>(&self, message: M) -> String;
    fn to_pretty_dir_string<'a, M: AsRef<[u8]>>(
        &self,
        dir: MessageDirection,
        message: M,
    ) -> String {
        format!("{} {}", dir, self.to_pretty_string(message))
    }

    fn open_data_bytes(&self) -> String {
        Self::MESSAGE_DATA_PAIR[0]
            .to_string()
            .bold()
            .green()
            .to_string()
    }

    fn close_data_bytes(&self) -> String {
        Self::MESSAGE_DATA_PAIR[1]
            .to_string()
            .bold()
            .green()
            .to_string()
    }

    fn all_data_bytes(&self, bytes: &[u8]) -> String {
        if bytes.is_empty() {
            format!("{}{}", self.open_data_bytes(), self.close_data_bytes())
        } else {
            format!(
                "{} {} {}",
                self.open_data_bytes(),
                self.data_bytes(bytes),
                self.close_data_bytes()
            )
        }
    }

    fn data_bytes(&self, bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| format!("{:02X}", b).green().to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn data_field_separator(&self) -> String {
        "│".bold().red().to_string()
    }

    fn all_control_data_bytes(&self, bytes: &[u8]) -> String {
        if bytes.is_empty() {
            format!("{}{}", self.open_data_bytes(), self.close_data_bytes())
        } else {
            format!(
                "{} {} {}",
                self.open_data_bytes(),
                self.control_data_bytes(bytes),
                self.close_data_bytes()
            )
        }
    }

    fn control_data_bytes(&self, bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| format!("{:02X}", b).red().to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn control_field_separator(&self) -> String {
        "│".bold().red().to_string()
    }

    fn open_frame(&self) -> String {
        Self::MESSAGE_FRAME_PAIR[0]
            .to_string()
            .bold()
            .blue()
            .to_string()
    }

    fn close_frame(&self) -> String {
        Self::MESSAGE_FRAME_PAIR[1]
            .to_string()
            .bold()
            .blue()
            .to_string()
    }

    fn message_preamble(&self, bytes: &[u8]) -> String {
        format!("{} {}", self.open_frame(), self.protocol_frame_bytes(bytes),)
    }

    fn protocol_frame_bytes(&self, bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| format!("{:02X}", b).dimmed().yellow().to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn protocol_envelope_bytes(&self, bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| format!("{:02X}", b).blue().to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn message_terminator(&self, bytes: &[u8]) -> String {
        format!(
            "{} {}",
            self.protocol_frame_bytes(bytes),
            self.close_frame()
        )
    }
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl Display for MessageDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            match self {
                MessageDirection::Broadcast => "BROADCAST",
                MessageDirection::Send => "SEND",
                MessageDirection::Receive => "RECV",
                MessageDirection::ReceiveEcho => "ECHO",
            }
        } else {
            match self {
                MessageDirection::Broadcast => "⇶",
                MessageDirection::Send => "→",
                MessageDirection::Receive => "←",
                MessageDirection::ReceiveEcho => "⥄",
            }
        }
        .fmt(f)
    }
}
