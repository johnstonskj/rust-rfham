//!
//! BCD (Binary-Coded Decimal) string representation for the CIV protocol.
//!

use crate::{
    error::{RigError, invalid_bcd_digit},
    protocol::frequency::Frequency,
};
use core::{fmt::Display, iter, str::FromStr};
use serde::{Deserialize, Serialize};

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct BcdString(Vec<u8>);

// ------------------------------------------------------------------------------------------------
// Implementations ❯ BcdString
// ------------------------------------------------------------------------------------------------

impl Display for BcdString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            write!(f, "BCD {{ {} }}", self.decode_to_string())
        } else {
            write!(f, "{:02X?}", self.0)
        }
    }
}

impl FromStr for BcdString {
    type Err = RigError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::encode_str(s)
    }
}

impl TryFrom<Vec<u8>> for BcdString {
    type Error = RigError;

    fn try_from(in_bytes: Vec<u8>) -> Result<Self, Self::Error> {
        Self::encode(&in_bytes)
    }
}

impl From<Frequency> for BcdString {
    fn from(value: Frequency) -> Self {
        BcdString::encode_padded(&value.to_ascii_bytes(), 10).unwrap()
    }
}

impl BcdString {
    pub fn from_bytes<V: Into<Vec<u8>>>(in_bytes: V) -> Result<Self, RigError> {
        Ok(Self(in_bytes.into()))
    }
    pub fn encode_str<S>(s: S) -> Result<Self, RigError>
    where
        S: AsRef<str>,
    {
        let s = s.as_ref();
        assert!(
            s.chars().all(|c| c.is_ascii_digit()),
            "Input string must be ASCII digits only"
        );
        Self::encode(&s.chars().map(|c| c as u8 - b'0').collect::<Vec<_>>())
    }

    pub fn encode(in_bytes: &[u8]) -> Result<Self, RigError> {
        Self::encode_padded(in_bytes, 0)
    }

    pub fn encode_padded(in_bytes: &[u8], min_width: usize) -> Result<Self, RigError> {
        let input_len = in_bytes.len();
        let input_pad = input_len % 2;

        let trailing_zeros = min_width.saturating_sub(input_len);
        let trailing_zero_pad = trailing_zeros % 2;

        let bytes_count = (input_len + input_pad + trailing_zeros + trailing_zero_pad) / 2;
        let mut out_bytes = Vec::with_capacity(bytes_count);

        for i in (0..=(input_len + input_pad)).rev().step_by(2).skip(1) {
            let low_byte = in_bytes[i];
            let high_byte = if i == input_len - 1 {
                0x00
            } else {
                in_bytes[i + 1]
            };
            if low_byte > 0x09 {
                return Err(invalid_bcd_digit(low_byte));
            }
            if high_byte > 0x09 {
                return Err(invalid_bcd_digit(high_byte));
            }
            out_bytes.push(low_byte << 4 | high_byte);
        }

        out_bytes.extend(iter::repeat_n(0x00, trailing_zeros / 2));
        Ok(BcdString(out_bytes))
    }

    #[inline(always)]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    #[inline(always)]
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }

    pub fn decode(&self) -> Vec<u8> {
        self.0
            .iter()
            .flat_map(|d| [d & 0xF0 >> 4, d & 0x0F])
            .rev()
            .collect()
    }

    #[inline(always)]
    pub fn decode_to_string(&self) -> String {
        self.decode().iter().map(|d| (d + b'0') as char).collect()
    }
}

// ------------------------------------------------------------------------------------------------
// Unit Tests
// ------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {

    use super::BcdString;
    use crate::protocol::Frequency;
    use std::str::FromStr;

    #[test]
    fn test_bcd_encode_even() {
        assert_eq!(
            BcdString::try_from(vec![0x01, 0x02, 0x03, 0x04])
                .unwrap()
                .into_bytes(),
            vec![0x34, 0x12]
        );
    }

    #[test]
    fn test_bcd_encode_odd() {
        assert_eq!(
            BcdString::try_from(vec![0x01, 0x02, 0x03])
                .unwrap()
                .into_bytes(),
            vec![0x30, 0x12]
        );
    }

    #[test]
    fn test_bcd_encode_str_even() {
        assert_eq!(
            BcdString::from_str("1234").unwrap().into_bytes(),
            vec![0x34, 0x12]
        );
    }

    #[test]
    fn test_bcd_encode_str_odd() {
        assert_eq!(
            BcdString::from_str("123").unwrap().into_bytes(),
            vec![0x30, 0x12]
        );
    }

    #[test]
    fn test_bcd_encode_str_not_digit() {
        BcdString::from_str("x")
            .expect_err("Should fail because 'x' does not convert to a BCD digit");
    }

    #[test]
    fn test_bcd_encode_byte_not_digit() {
        BcdString::try_from(vec![0x0A]).expect_err("Should fail because 0x0A is not a BCD digit");
    }

    #[test]
    fn test_frequency_to_bytes() {
        let frequency = Frequency::from(14_175_000);
        let bytes = BcdString::from(frequency).into_bytes();
        assert_eq!(bytes, [0x00, 0x50, 0x17, 0x14, 0x00]);
    }
}
