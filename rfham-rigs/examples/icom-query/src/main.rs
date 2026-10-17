//!
//! This example demonstrates how to use the `rfham-rigs` crate to query an Elecraft KX3
//! transceiver for various information, such as its ID, command mode, installed options, and VFO
//! frequencies and modes.
//!
//! It establishes a serial connection to the transceiver, sends commands, and prints the responses.
//!

use rfham_config::connections::{Connection, SerialConnection};
use rfham_rigs::{
    protocol::{
        Command, Response,
        civ::{
            CivCommand, CivMessageFormatter,
            icom::ic705::{DEFAULT_BUS_ADDRESS, ExchangeVfoAandVfoB, GetOperatingFrequency},
            new_civ_protocol,
        },
    },
    rigs::icom::ic_705::model_urn as ic_705_urn,
    transport::{Transport, pretty::ToPrettyString},
};
use std::{io::Error as IoError, process::ExitCode, str::FromStr, thread::sleep, time::Duration};
use tracing_subscriber::filter::{EnvFilter, FromEnvError, LevelFilter};

fn main() -> Result<ExitCode, IoError> {
    init_telemetry(LevelFilter::INFO).expect("Could not initialize tracing");

    let conn: Connection =
        SerialConnection::from_str("/dev/cu.usbmodem1201:115200;write-timeout=1000")
            .unwrap()
            .into();
    println!("Attempting connection: {conn}");
    let port = Transport::connect(&conn).unwrap();
    println!("Port: {port}");

    let mut civ = new_civ_protocol(port, ic_705_urn());

    // --------------------------------------------------------------------------------------------

    let command = ExchangeVfoAandVfoB::send_to(DEFAULT_BUS_ADDRESS);
    let message = command.to_message().unwrap();

    let pretty_message = CivMessageFormatter.to_pretty_string(&message);
    println!("Sending message: {}", pretty_message);

    civ.send(&command).unwrap();
    sleep(Duration::from_millis(50));

    let response = civ.receive().unwrap();
    println!("Received response: {:02X?}", response);

    match civ.send_and_receive(ExchangeVfoAandVfoB::send_to(DEFAULT_BUS_ADDRESS)) {
        Ok(Response::Ok) => println!("OK."),
        Ok(Response::TimedOut) => println!("Command timed out"),
        Err(e) => eprintln!("Error: {e}"),
    }

    // --------------------------------------------------------------------------------------------

    let command = GetOperatingFrequency::send_to(DEFAULT_BUS_ADDRESS);
    let message = command.to_message().unwrap();

    let pretty_message = CivMessageFormatter.to_pretty_string(&message);
    println!("Sending message: {}", pretty_message);

    civ.send(&command).unwrap();
    sleep(Duration::from_millis(50));

    let response = civ.receive().unwrap();
    println!("Received response: {:02X?}", response);

    // --------------------------------------------------------------------------------------------

    println!("Completed.");
    Ok(ExitCode::SUCCESS)
}

// ------------------------------------------------------------------------------------------------
// Internal Functions
// ------------------------------------------------------------------------------------------------

fn init_telemetry(max_log_level: LevelFilter) -> Result<ExitCode, FromEnvError> {
    tracing_subscriber::fmt()
        .pretty()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(max_log_level.into())
                .from_env()?,
        )
        .init();

    Ok(ExitCode::SUCCESS)
}
