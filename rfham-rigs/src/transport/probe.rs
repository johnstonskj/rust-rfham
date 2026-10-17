use crate::error::RigError;
use rfham_iri::UniversalRigName;
use serde::{Deserialize, Serialize};
use serialport::{SerialPortInfo, SerialPortType, available_ports};
use std::{collections::BTreeMap, path::PathBuf, sync::LazyLock};
use tracing::{error, info, trace};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
struct RegisteredDeviceInfo {
    vendor_id: u16,
    product_id: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interface: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
struct UsbRegistry {
    devices: BTreeMap<String, RegisteredDeviceInfo>,
}

static USB_REGISTRY: LazyLock<UsbRegistry> = LazyLock::new(|| {
    toml::from_str(include_str!("usb.toml")).expect("Failed to parse USB registry")
});

// ------------------------------------------------------------------------------------------------
// Public-ish Functions
// ------------------------------------------------------------------------------------------------

pub(crate) fn probe_for_usb_device(urn: &UniversalRigName) -> Result<PathBuf, RigError> {
    trace!("Probing for USB device with URN: {}", urn);
    let device_info = urn_to_vendor_and_product(urn)?;
    let port = scan_available_ports(device_info)?;
    Ok(PathBuf::from(port.port_name))
}

// ------------------------------------------------------------------------------------------------
// Private Functions
// ------------------------------------------------------------------------------------------------

const SERIAL_PORT_DEVICE_PATH_PREFIX: &str = "/dev/cu.";

fn urn_to_vendor_and_product(urn: &UniversalRigName) -> Result<RegisteredDeviceInfo, RigError> {
    match USB_REGISTRY.devices.get(&urn.to_string()) {
        Some(info) => Ok(info.clone()),
        None => {
            info!("URN {urn:#} not found in USB device registry");
            Err(RigError::UsbProbeNotPossible { urn: urn.clone() })
        }
    }
}

fn scan_available_ports(device_info: RegisteredDeviceInfo) -> Result<SerialPortInfo, RigError> {
    let ports = available_ports()?;

    for port in ports {
        if let SerialPortType::UsbPort(usb_info) = &port.port_type
            && usb_info.vid == device_info.vendor_id
            && usb_info.pid == device_info.product_id
            && usb_info.interface == device_info.interface
            && port.port_name.starts_with(SERIAL_PORT_DEVICE_PATH_PREFIX)
        {
            trace!(
                "Found USB device: VID: {:04x}, PID: {:04x}, Interface: {:?} => Manufacturer: {}, Product: {}, Serial: {}, Port name: {}",
                usb_info.vid,
                usb_info.pid,
                usb_info
                    .interface
                    .as_ref()
                    .map_or("".to_string(), |x| format!("{:02x}", *x)),
                usb_info.manufacturer.as_ref().map_or("", String::as_str),
                usb_info.product.as_ref().map_or("", String::as_str),
                usb_info.serial_number.as_ref().map_or("", String::as_str),
                port.port_name
            );
            return Ok(port);
        }
    }
    error!(
        "No matching USB device found for VID: {:04x}, PID: {:04x}, Interface: {:?}",
        device_info.vendor_id, device_info.product_id, device_info.interface
    );
    Err(RigError::UsbDeviceNotFound {
        vendor_id: device_info.vendor_id,
        product_id: device_info.product_id,
        interface: device_info.interface,
    })
}
