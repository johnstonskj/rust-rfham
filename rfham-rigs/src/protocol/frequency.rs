//!
//! Frequency representation for the Rig Control protocols.
//!

use crate::error::RigError;
use core::{fmt::Display, iter, str::FromStr};
use serde::{Deserialize, Serialize};

// ------------------------------------------------------------------------------------------------
// Public Traits
// ------------------------------------------------------------------------------------------------

///
/// In general protocols commands treat frequency values as unsigned integers in Hertz, there are no
/// fractional component.
///
/// This type translates to/from the `rfham_core::Frequency` type, which is a  floating-point value
/// in Hertz, loosing any fractional precision.
///
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize,
)]
pub struct Frequency(u64);

///
/// There are some protocol commands that treat frequency values as signed integers in Hertz,
/// similar to the unsigned [`Frequency`] type, but with a sign bit.
///
/// One significant difference between [`SignedFrequency`] and the underlying [`i64`] is that the
/// sign indicator is *always* expressed in the serialized form even for positive values.
///
/// Additionally, the Elecraft protocol allows a space character `' '` to be used as a sign
/// indicator for positive values, which is not supported by the implementation of `FromStr`.
///
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize,
)]
pub struct SignedFrequency(i64);

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl Display for Frequency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let as_string = self.0.to_string();
        let digits = as_string.len();
        if f.alternate() {
            if digits > 12 {
                // THz
                write!(
                    f,
                    "{}.{}.{}.{}.{}",
                    &as_string[..digits - 12],
                    &as_string[digits - 12..digits - 9],
                    &as_string[digits - 9..digits - 6],
                    &as_string[digits - 6..digits - 3],
                    &as_string[digits - 3..]
                )
            } else if digits > 9 {
                // GHz
                write!(
                    f,
                    "{}.{}.{}.{}",
                    &as_string[..digits - 9],
                    &as_string[digits - 9..digits - 6],
                    &as_string[digits - 6..digits - 3],
                    &as_string[digits - 3..]
                )
            } else if digits > 6 {
                // MHz
                write!(
                    f,
                    "{}.{}.{}",
                    &as_string[..digits - 6],
                    &as_string[digits - 6..digits - 3],
                    &as_string[digits - 3..]
                )
            } else if digits > 3 {
                // kHz
                write!(
                    f,
                    "{}.{}",
                    &as_string[..digits - 3],
                    &as_string[digits - 3..]
                )
            } else {
                // Hz
                write!(f, "{}", as_string)
            }
        } else {
            write!(f, "{}", as_string)
        }
    }
}

impl From<rfham_core::Frequency> for Frequency {
    fn from(frequency: rfham_core::Frequency) -> Self {
        let hertz = frequency.as_hertz();
        Self(hertz as u64)
    }
}

impl From<Frequency> for rfham_core::Frequency {
    fn from(frequency: Frequency) -> Self {
        rfham_core::Frequency::hertz(frequency.0 as f64)
    }
}

impl From<u64> for Frequency {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<&u64> for Frequency {
    fn from(value: &u64) -> Self {
        Self(*value)
    }
}

impl From<u32> for Frequency {
    fn from(value: u32) -> Self {
        Self(value as u64)
    }
}

impl From<&u32> for Frequency {
    fn from(value: &u32) -> Self {
        Self(*value as u64)
    }
}

impl From<u16> for Frequency {
    fn from(value: u16) -> Self {
        Self(value as u64)
    }
}

impl From<&u16> for Frequency {
    fn from(value: &u16) -> Self {
        Self(*value as u64)
    }
}

impl From<u8> for Frequency {
    fn from(value: u8) -> Self {
        Self(value as u64)
    }
}

impl From<&u8> for Frequency {
    fn from(value: &u8) -> Self {
        Self(*value as u64)
    }
}

impl From<Frequency> for u64 {
    fn from(frequency: Frequency) -> u64 {
        frequency.0
    }
}

impl FromStr for Frequency {
    type Err = RigError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = u64::from_str(s).map_err(|e| RigError::ParseFrequency {
            value: s.to_string(),
            error: e,
        })?;
        Ok(Self(value))
    }
}

impl TryFrom<&[u8]> for Frequency {
    type Error = RigError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let string = crate::protocol::cat::common::string_from_ascii(value)?;
        let frequency = u64::from_str(&string).map_err(|e| RigError::ParseFrequency {
            value: string,
            error: e,
        })?;
        Ok(Self(frequency))
    }
}

impl From<Frequency> for Vec<u8> {
    fn from(frequency: Frequency) -> Vec<u8> {
        format!("{:011}", frequency.0).into_bytes()
    }
}

impl Frequency {
    ///
    /// Return the underlying value as an unsigned integer representing the frequency in Hertz.
    ///
    #[inline(always)]
    pub const fn value(&self) -> u64 {
        self.0
    }

    #[inline(always)]
    pub fn to_ascii_bytes(&self) -> Vec<u8> {
        self.to_ascii_bytes_with_floor(0)
    }

    pub fn to_string_with_floor(&self, floor: usize) -> String {
        let string = self.to_string();
        if floor > 0 {
            assert!(floor <= string.len());
            (string[0..string.len() - floor]).to_string()
        } else {
            string
        }
    }

    pub fn to_ascii_bytes_with_floor(&self, floor: usize) -> Vec<u8> {
        self.to_string_with_floor(floor)
            .chars()
            .map(|c| c as u8 - b'0')
            .collect()
    }
}

// ------------------------------------------------------------------------------------------------

impl Display for SignedFrequency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.is_negative() {
            write!(f, "{}", self.0)
        } else {
            write!(f, "+{}", self.0)
        }
    }
}

impl From<rfham_core::Frequency> for SignedFrequency {
    fn from(frequency: rfham_core::Frequency) -> Self {
        let hertz = frequency.as_hertz();
        Self(hertz as i64)
    }
}

impl From<SignedFrequency> for rfham_core::Frequency {
    fn from(frequency: SignedFrequency) -> Self {
        rfham_core::Frequency::hertz(frequency.0 as f64)
    }
}

impl From<i64> for SignedFrequency {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<&i64> for SignedFrequency {
    fn from(value: &i64) -> Self {
        Self(*value)
    }
}

impl From<i32> for SignedFrequency {
    fn from(value: i32) -> Self {
        Self(value as i64)
    }
}

impl From<&i32> for SignedFrequency {
    fn from(value: &i32) -> Self {
        Self(*value as i64)
    }
}

impl From<i16> for SignedFrequency {
    fn from(value: i16) -> Self {
        Self(value as i64)
    }
}

impl From<&i16> for SignedFrequency {
    fn from(value: &i16) -> Self {
        Self(*value as i64)
    }
}

impl From<SignedFrequency> for i64 {
    fn from(frequency: SignedFrequency) -> i64 {
        frequency.0
    }
}

impl FromStr for SignedFrequency {
    type Err = RigError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Note, FromStr allows leading '+' characters.
        let value = i64::from_str(s).map_err(|e| RigError::ParseFrequency {
            value: s.to_string(),
            error: e,
        })?;
        Ok(Self(value))
    }
}

impl TryFrom<&[u8]> for SignedFrequency {
    type Error = RigError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let string = crate::protocol::cat::common::string_from_ascii(value)?;
        let frequency = i64::from_str(&string).map_err(|e| RigError::ParseFrequency {
            value: string,
            error: e,
        })?;
        Ok(Self(frequency))
    }
}

impl From<SignedFrequency> for Vec<u8> {
    fn from(frequency: SignedFrequency) -> Vec<u8> {
        format!(
            "{}{:011}",
            if frequency.0.is_negative() { '-' } else { '+' },
            frequency.0.abs()
        )
        .into_bytes()
    }
}

impl SignedFrequency {
    ///
    /// Return the underlying value as a signed integer representing the frequency in Hertz.
    ///
    #[inline(always)]
    pub const fn value(&self) -> i64 {
        self.0
    }

    #[inline(always)]
    pub const fn is_negative(&self) -> bool {
        self.0.is_negative()
    }

    #[inline(always)]
    pub const fn is_positive(&self) -> bool {
        self.0.is_positive()
    }

    #[inline(always)]
    pub const fn abs(&self) -> i64 {
        self.0.abs()
    }

    #[inline(always)]
    pub fn to_bytes(&self) -> Vec<u8> {
        self.to_bytes_with_floor(0)
    }

    pub fn to_string_with_floor(&self, floor: usize) -> String {
        let string = self.to_string();
        if floor > 0 {
            assert!(floor <= string.len());
            (string[0..string.len() - floor]).to_string()
        } else {
            string
        }
    }

    pub fn to_bytes_with_floor(&self, floor: usize) -> Vec<u8> {
        if self.is_negative() {
            iter::once(b'-')
        } else {
            iter::once(b'+')
        }
        .chain(
            self.to_string_with_floor(floor)
                .chars()
                .skip(1)
                .map(|c| c as u8 - b'0'),
        )
        .collect()
    }

    #[inline(always)]
    pub fn as_frequency(&self) -> Option<rfham_core::Frequency> {
        if self.0.is_negative() {
            None
        } else {
            Some(rfham_core::Frequency::hertz(self.0 as f64))
        }
    }
}
