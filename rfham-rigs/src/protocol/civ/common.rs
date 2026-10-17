use crate::error::{RigError, invalid_response_command_id};

// ------------------------------------------------------------------------------------------------
// Public Functions
// ------------------------------------------------------------------------------------------------

pub(crate) fn validate_response<'a>(
    bytes_read: &'a [u8],
    command_id: &[u8],
) -> Result<&'a [u8], RigError> {
    if !bytes_read.starts_with(command_id) {
        Err(invalid_response_command_id(command_id))
    } else {
        Ok(&bytes_read[command_id.len()..bytes_read.len() - 1])
    }
}
