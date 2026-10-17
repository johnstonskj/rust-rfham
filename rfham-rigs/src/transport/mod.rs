//!
//! Provides the lowest layer abstractions for serial and IP communication.
//!
//! The abstractions are simple, and minimal:
//!
//! - [`Message`]; a type-safe wrapper around a byte buffer.
//! - [`Transport`]; a trait defining the interface for transport connections. Transport
//!   implementations are responsible for managing the underlying connection and implementing the
//!   standard `Read` and `Write` traits.
//!   - [`Statistics`]; a trait defining the interface for transport statistics.
//! - [`connect`] ; a function that establishes a transport connection based on the provided
//!   configuration.
//!
//!
//! # Example
//!
//! The following example demonstrates how to establish a transport connection using a serial
//! connection. The connection configuration is parsed from a string representation, commonly
//! provided as a command-line argument or environment variable.
//!
//! ```rust,no_run
//! use rfham_config::connections::{Connection, SerialConnection};
//! use rfham_rigs::transport::connect;
//!
//! let conn: Connection = SerialConnection::from_str(
//!     "/dev/cu.usbserial-A10KMJZB:38400;stop-bits=Two",
//! ).unwrap().into();
//!
//! let transport = rfham_rigs::transport::connect(&conn).unwrap();
//! println!("Transport connected ({transport:?})");
//! ```
//!
//! The following example demonstrates how to send a message using the current transport connection.
//! The message is constructed using the `Message::new` method, from a byte string and corresponds
//! to the CAT no-op command. Generally clients use the [`protocol`](crate::protocol) layer for
//! constructing and parsing protocol-specific messages.
//!
//! ```rust,no_run
//! # fn get_current_transport() -> impl Transport {
//! #     unimplemented!()
//! # }
//! use rfham_rigs::transport::message::Message;
//! let message = Message::new(b";"); // Common CAT 'No-op' command.
//! println!("Sending: {message:#}"); // "Sending: Message [ ;]"
//!
//! let transport = get_current_transport();
//! transport.write_message(&message).unwrap();
//! ```
//!
//! # Logging
//!
//! Note that each transport will log it's statistic periodically based on a configured count.
//! The count is based on the number of successful operations, every *n* messages sent or
//! received an *info* level log record is emitted with the transport identifier and statistics.
//! This count can be configured via the `RFHAM_LOG_TRANSPORT_STATS_COUNT` environment variable,
//! otherwise it's default is 100.
//!
//! ```text
//! 2026-09-23T16:16:15Z [INFO] statistics /dev/cu.usbserial-A10KMJZB:38400, 4, 42, 0, 0, 6, 83, 0, 0
//! ```
//!

use crate::error::RigError;
use rfham_config::connections::{
    Connection, Host, IpConnection, SerialConnection, SerialPortIdentity,
};
use rfham_iri::UniversalRigName;
use serial2::{SerialPort, Settings};
use std::{
    env,
    fmt::{Debug, Display},
    io::{Error as IoError, ErrorKind, Read, Write},
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    path::PathBuf,
    thread::sleep,
    time::Duration,
};
use strum::{EnumIs, EnumTryAs};
use tracing::{info, trace};

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

///
/// This is the interface provided by the transport layer for communication with connected devices.
///
/// The transport implements `Read` and `Write` traits so clients can perform standard I/O
/// operations directly against it, although the higher-level message functions are preferred.
///
#[derive(Debug)]
pub struct Transport {
    conn: ConnectedTransportKind,
    label: String,
    stats: Stats,
}

pub trait Statistics {
    ///
    /// Number of messages successfully sent.
    ///
    fn messages_sent(&self) -> u64;
    ///
    /// Number of bytes successfully sent.
    ///
    fn bytes_sent(&self) -> u64;
    ///
    /// Number of write timeouts encountered.
    ///
    fn write_timeouts(&self) -> u64;
    ///
    /// Number of write errors encountered.
    ///
    fn write_errors(&self) -> u64;
    ///
    /// Number of messages successfully received.
    ///
    fn messages_received(&self) -> u64;
    ///
    /// Number of bytes successfully received.
    ///
    fn bytes_received(&self) -> u64;
    ///
    /// Number of read timeouts encountered.
    ///
    fn read_timeouts(&self) -> u64;
    ///
    /// Number of read errors encountered.
    ///
    fn read_errors(&self) -> u64;

    ///
    /// Return a snapshot of the transport's statistics as an array of `u64` values.
    ///
    /// This allows a client to quickly capture the current state of the transport's statistics
    /// without having to individually query each statistic. It also allows for metrics to be easily
    /// logged or transmitted for analysis.
    ///
    /// The order of the values in the array is: `messages_sent`, `bytes_sent`, `write_timeouts`,
    /// `write_errors`, `messages_received`, `bytes_received`, `read_timeouts`, `read_errors`.
    ///
    fn snapshot(&self) -> [u64; 8];
}

// ------------------------------------------------------------------------------------------------
// Private Types
// ------------------------------------------------------------------------------------------------

#[derive(Debug, EnumIs, EnumTryAs)]
enum ConnectedTransportKind {
    Serial { port: SerialPort },
    Ip { stream: TcpStream },
}

#[derive(Copy, Clone, Debug, Default)]
struct Stats {
    read: OperationStats,
    write: OperationStats,
}

#[derive(Copy, Clone, Debug, Default)]
struct OperationStats {
    messages: u64,
    bytes: u64,
    timeouts: u64,
    errors: u64,
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

const DEFAULT_SERIAL_TIMEOUT: Duration = Duration::from_millis(1000);
const DEFAULT_IP_CONNECT_TIMEOUT: Duration = Duration::new(10, 0);

const LOG_TRANSPORT_STATS_COUNT: u64 = 100;

// ------------------------------------------------------------------------------------------------

impl Display for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transport")
            .field(
                "kind",
                &match &self.conn {
                    ConnectedTransportKind::Serial { port: _ } => "Serial",
                    ConnectedTransportKind::Ip { stream: _ } => "Ip",
                },
            )
            .field("label", &self.label)
            .finish()
    }
}

impl Read for Transport {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match &mut self.conn {
            ConnectedTransportKind::Serial { port } => match port.read(buf) {
                Ok(bytes_read) => {
                    self.stats.read.messages += 1;
                    self.stats.read.bytes += bytes_read as u64;
                    self.log_statistics();
                    Ok(bytes_read)
                }
                Err(e) if e.kind() == ErrorKind::TimedOut => {
                    self.stats.read.timeouts += 1;
                    Err(e)
                }
                Err(e) => {
                    self.stats.read.errors += 1;
                    Err(e)
                }
            },
            ConnectedTransportKind::Ip { stream } => match stream.read(buf) {
                Ok(bytes_read) => {
                    self.stats.read.messages += 1;
                    self.stats.read.bytes += bytes_read as u64;
                    self.log_statistics();
                    Ok(bytes_read)
                }
                Err(e) if e.kind() == ErrorKind::TimedOut => {
                    self.stats.read.timeouts += 1;
                    Err(e)
                }
                Err(e) => {
                    self.stats.read.errors += 1;
                    Err(e)
                }
            },
        }
    }
}

impl Write for Transport {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match &mut self.conn {
            ConnectedTransportKind::Serial { port } => match port.write(buf) {
                Ok(bytes_written) => {
                    self.stats.write.messages += 1;
                    self.stats.write.bytes += bytes_written as u64;
                    self.log_statistics();
                    Ok(bytes_written)
                }
                Err(e) if e.kind() == ErrorKind::TimedOut => {
                    self.stats.write.timeouts += 1;
                    Err(e)
                }
                Err(e) => {
                    self.stats.write.errors += 1;
                    Err(e)
                }
            },
            ConnectedTransportKind::Ip { stream } => match stream.write(buf) {
                Ok(bytes_written) => {
                    self.stats.write.messages += 1;
                    self.stats.write.bytes += bytes_written as u64;
                    self.log_statistics();
                    Ok(bytes_written)
                }
                Err(e) if e.kind() == ErrorKind::TimedOut => {
                    self.stats.write.timeouts += 1;
                    Err(e)
                }
                Err(e) => {
                    self.stats.write.errors += 1;
                    Err(e)
                }
            },
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match &mut self.conn {
            ConnectedTransportKind::Serial { port } => port.flush(),
            ConnectedTransportKind::Ip { stream } => stream.flush(),
        }
    }
}

impl Transport {
    ///
    /// Connect, and return, a transport described in a [`Connection`] object.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rfham_rigs::transport::connect;
    /// use rfham_config::connections::{BaudRate, Connection, SerialConnection};
    ///
    /// let connection: Connection = Connection::Serial(
    ///     SerialConnection::new(
    ///         "/dev/ttyUSB0",
    ///         BaudRate::Bd38400
    ///     )
    /// );
    /// let transport = connect(&connection);
    /// ```
    ///
    pub fn connect(config: &Connection) -> Result<Transport, RigError> {
        Ok(Transport::new(
            ConnectedTransportKind::connect(config)?,
            match config {
                Connection::Serial(conn) => format!(
                    "{}:{}",
                    match conn.port() {
                        SerialPortIdentity::Path(path) => path.display().to_string(),
                        SerialPortIdentity::Probe(urn) => urn.to_string(),
                    },
                    conn.baud_rate()
                ),
                Connection::Ip(conn) => match conn.host() {
                    Host::HostName(name) => format!("{}:{}", name, conn.port()),
                    Host::Address(addr) => format!("{}:{}", addr, conn.port()),
                },
            },
        ))
    }

    fn new(conn: ConnectedTransportKind, label: String) -> Self {
        Self {
            conn,
            label,
            stats: Default::default(),
        }
    }

    ///
    /// Writes a message to the transport.
    ///
    /// This method takes a reference to a `Message` and writes its bytes to the underlying
    /// transport. It uses the `Write` trait's `write_all` method to ensure the entire message is
    /// written, and then flushes the transport.
    ///
    pub fn write_message(&mut self, message: &message::Message<'_>) -> std::io::Result<()> {
        println!(
            "Transport::write_message sending message: {:02X?}",
            message.as_bytes()
        );
        self.write_all(message.as_bytes())?;
        self.flush()
    }

    pub fn read_all(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let expected = buf.len();
        let mut total_read = 0;
        while total_read < expected {
            match self.conn.read(&mut buf[total_read..]) {
                Ok(0) => break,
                Ok(n) => total_read += n,
                Err(e) if e.kind() == ErrorKind::TimedOut => {
                    self.stats.read.timeouts += 1;
                    return Err(e);
                }
                Err(e) => {
                    self.stats.read.errors += 1;
                    return Err(e);
                }
            }
        }
        self.stats.read.bytes += total_read as u64;
        self.stats.read.messages += 1;
        self.log_statistics();
        Ok(total_read)
    }

    ///
    /// Return a reference to the transport's statistics.
    ///
    /// This allows clients to query various metrics about the transport's usage, such as the
    /// number of commands sent, bytes transmitted, and any errors or timeouts encountered.
    ///
    pub fn statistics(&self) -> impl Statistics {
        self.stats
    }

    fn log_statistics(&self) {
        let log_trace_count = env::var("RFHAM_LOG_TRANSPORT_STATS_COUNT")
            .map(|v| v.parse::<u64>().unwrap_or(LOG_TRANSPORT_STATS_COUNT))
            .unwrap_or(LOG_TRANSPORT_STATS_COUNT);
        if (self.stats.read.messages + self.stats.write.messages).is_multiple_of(log_trace_count) {
            info!(
                "statistics {}, {}",
                self.label,
                self.stats
                    .snapshot()
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
}

// ------------------------------------------------------------------------------------------------

impl Read for ConnectedTransportKind {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Serial { port } => port.read(buf),
            Self::Ip { stream } => stream.read(buf),
        }
    }
}

impl Write for ConnectedTransportKind {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Serial { port } => port.write(buf),
            Self::Ip { stream } => stream.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Serial { port } => port.flush(),
            Self::Ip { stream } => stream.flush(),
        }
    }
}

impl ConnectedTransportKind {
    fn connect(connection: &Connection) -> Result<Self, RigError> {
        Ok(match connection {
            Connection::Serial(conn) => {
                let port = to_serial_port(conn)?;
                Self::Serial { port }
            }
            Connection::Ip(conn) => {
                if let Some(addr) = to_socket_address(conn)? {
                    let timeout = conn.connect_timeout().unwrap_or(DEFAULT_IP_CONNECT_TIMEOUT);
                    let stream = TcpStream::connect_timeout(&addr, timeout)?;
                    stream.set_read_timeout(conn.read_timeout())?;
                    stream.set_write_timeout(conn.write_timeout())?;
                    // stream.set_keepalive(true)? #[feature()] nightly
                    Self::Ip { stream }
                } else {
                    return Err(log_rig_error!(SocketAddress => socket_addr: conn.to_string()));
                }
            }
        })
    }
}

// ------------------------------------------------------------------------------------------------

impl Display for Stats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stats")
            .field("read", &self.read)
            .field("write", &self.write)
            .finish()
    }
}

impl Display for OperationStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OperationStats")
            .field("messages", &self.messages)
            .field("bytes", &self.bytes)
            .field("errors", &self.errors)
            .field("timeouts", &self.timeouts)
            .finish()
    }
}

impl Statistics for Stats {
    #[inline(always)]
    fn messages_received(&self) -> u64 {
        self.read.messages
    }

    #[inline(always)]
    fn bytes_received(&self) -> u64 {
        self.read.bytes
    }

    #[inline(always)]
    fn read_errors(&self) -> u64 {
        self.read.errors
    }

    #[inline(always)]
    fn read_timeouts(&self) -> u64 {
        self.read.timeouts
    }

    #[inline(always)]
    fn messages_sent(&self) -> u64 {
        self.write.messages
    }

    #[inline(always)]
    fn bytes_sent(&self) -> u64 {
        self.write.bytes
    }

    #[inline(always)]
    fn write_errors(&self) -> u64 {
        self.write.errors
    }

    #[inline(always)]
    fn write_timeouts(&self) -> u64 {
        self.write.timeouts
    }

    #[inline(always)]
    fn snapshot(&self) -> [u64; 8] {
        [
            self.read.messages,
            self.read.bytes,
            self.read.errors,
            self.read.timeouts,
            self.write.messages,
            self.write.bytes,
            self.write.errors,
            self.write.timeouts,
        ]
    }
}

// ------------------------------------------------------------------------------------------------
// Private Functions
// ------------------------------------------------------------------------------------------------

fn to_socket_address(conn: &IpConnection) -> Result<Option<SocketAddr>, IoError> {
    match conn.host() {
        Host::HostName(name) => (name.as_str(), conn.port())
            .to_socket_addrs()
            .map(|addrs| addrs.into_iter().next()),
        Host::Address(addr) => (*addr, conn.port())
            .to_socket_addrs()
            .map(|addrs| addrs.into_iter().next()),
    }
}

#[cfg(not(feature = "tr-usb-probe"))]
fn probe_for_usb_device(_: &UniversalRigName) -> Result<PathBuf, RigError> {
    panic!("Not implemented");
}

#[cfg(feature = "tr-usb-probe")]
fn probe_for_usb_device(urn: &UniversalRigName) -> Result<PathBuf, RigError> {
    probe::probe_for_usb_device(urn)
}

fn to_serial_port(conn: &SerialConnection) -> Result<SerialPort, RigError> {
    let path = match conn.port() {
        SerialPortIdentity::Path(path) => path.clone(),
        SerialPortIdentity::Probe(urn) => probe_for_usb_device(urn)?,
    };

    let mut port = SerialPort::open(&path, |mut settings: Settings| {
        // set_raw MUST be the first configuration applied to the serial port.
        settings.set_raw();
        settings.set_baud_rate(conn.baud_rate() as u32)?;

        if let Some(char_size) = conn.char_size() {
            settings.set_char_size(char_size);
        }
        if let Some(stop_bits) = conn.stop_bits() {
            settings.set_stop_bits(stop_bits);
        }
        if let Some(parity) = conn.parity() {
            settings.set_parity(parity);
        }
        if let Some(flow_control) = conn.flow_control() {
            settings.set_flow_control(flow_control);
        }
        Ok(settings)
    })?;

    trace!("Serial port configuration: {:?}", port.get_configuration()?);

    trace!("Setting port read and write timeouts.");
    port.set_read_timeout(conn.read_timeout().unwrap_or(DEFAULT_SERIAL_TIMEOUT))?;
    port.set_write_timeout(conn.write_timeout().unwrap_or(DEFAULT_SERIAL_TIMEOUT))?;

    if conn.flow_control().is_none() {
        trace!("Flow control is not set, manually asserting DTR and RTS lines.");
        port.set_dtr(true)?;
        port.set_rts(true)?;
        trace!("Discarding port read and write buffers.");
        port.discard_buffers().ok();
        sleep(Duration::from_millis(100));
    }

    Ok(port)
}

// ------------------------------------------------------------------------------------------------
// Sub-Modules
// ------------------------------------------------------------------------------------------------

pub mod message;
pub use message::Message;

pub mod pretty;

#[cfg(feature = "tr-usb-probe")]
mod probe;
