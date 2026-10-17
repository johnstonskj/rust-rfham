//!
//! Bus address representation for the CIV protocol.
//!

use serde::{Deserialize, Serialize};

use crate::error::RigError;

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct BusAddress(u8);

// ------------------------------------------------------------------------------------------------
// Implementations ❯ BusAddress
// ------------------------------------------------------------------------------------------------

impl From<BusAddress> for u8 {
    fn from(address: BusAddress) -> u8 {
        address.0
    }
}

impl TryFrom<u8> for BusAddress {
    type Error = RigError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if value == Self::BROADCAST_ADDR {
            Err(RigError::InvalidBusAddress { value })
        } else {
            Ok(Self(value))
        }
    }
}

impl Default for BusAddress {
    fn default() -> Self {
        Self::new(BusAddress::DEFAULT_ADDR)
    }
}

impl BusAddress {
    const BROADCAST_ADDR: u8 = 0x00;
    const CONTROLLER_ADDR: u8 = 0xE0;
    const DEFAULT_ADDR: u8 = 0xFF;

    ///
    /// Construct a new `BusAddress` with the given address.
    ///
    /// # Panics
    ///
    /// Panics if the address is the broadcast address.
    ///
    pub const fn new(address: u8) -> Self {
        debug_assert!(address != Self::BROADCAST_ADDR);
        Self(address)
    }

    ///
    /// Construct a new `BusAddress` representing the broadcast address.
    ///
    /// The broadcast address is used to send messages to all devices on the bus.
    ///
    #[inline(always)]
    pub const fn broadcast() -> Self {
        Self(Self::BROADCAST_ADDR)
    }

    ///
    /// Construct a new `BusAddress` representing the controller address.
    ///
    /// The controller address is used to send messages from the controller,
    /// typically an app or other software component controlling a radio.
    ///
    #[inline(always)]
    pub const fn controller() -> Self {
        Self(Self::CONTROLLER_ADDR)
    }

    ///
    /// Returns `true` if the address is the broadcast address, `false` otherwise.
    ///
    #[inline(always)]
    pub const fn is_broadcast(&self) -> bool {
        self.0 == Self::BROADCAST_ADDR
    }

    ///
    /// Returns `true` if the address is the controller address, `false` otherwise.
    ///
    #[inline(always)]
    pub const fn is_controller(&self) -> bool {
        self.0 == Self::CONTROLLER_ADDR
    }

    #[inline(always)]
    pub const fn to_u8(&self) -> u8 {
        self.0
    }
}
