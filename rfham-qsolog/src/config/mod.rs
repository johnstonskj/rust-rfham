//!
//! Provides ..., a one-line description
//!
//! More detailed description
//!
//! # Examples
//!

use rfham_config::connections::{Connection, Host};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use strum::EnumIs;

// ------------------------------------------------------------------------------------------------
// Public Macros
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Config {
    api: ApiConfig,
    auth: AuthConfig,
    event: EventConfig,
    storage: StorageConfig,
    rigs: Vec<RigConfig>,
}

// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct ApiConfig {
    host: Host,
    port: u16,
    // TODO: SSL config?
}

// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct AuthConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    provider: Option<AuthProvider>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, EnumIs)]
#[serde(tag = "provider")]
#[serde(rename_all = "kebab-case")]
pub enum AuthProvider {
    Local,
}

// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct EventConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    listen: Option<EventSourceConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    broadcast: Option<EventConnection>, // TODO: SSL config?
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct EventSourceConfig {
    tag_as: String,
    connection: EventConnection,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, EnumIs)]
#[serde(tag = "type")]
#[serde(rename_all = "kebab-case")]
pub enum EventConnection {
    Ip { host: Host, port: u16 },
    Unix { path: PathBuf },
    // DBus
}

// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct StorageConfig {
    provider: StorageProvider,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, EnumIs)]
#[serde(tag = "provider")]
#[serde(rename_all = "kebab-case")]
pub enum StorageProvider {
    Sqlite { path: PathBuf },
}

// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct RigConfig {
    connect: Connection,
    usage: RigUsage,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, EnumIs)]
#[serde(rename_all = "kebab-case")]
pub enum RigUsage {
    Read,
    Write,
    ReadWrite,
}

// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct TelemetryConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    tracing: Option<TracingConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    metrics: Option<MetricsConfig>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct TracingConfig {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    filters: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    directory: Option<PathBuf>,
    interval: LogRotationInterval,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_file_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_file_size: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Deserialize, Serialize, EnumIs)]
#[serde(rename_all = "kebab-case")]
pub enum LogRotationInterval {
    Hourly,
    #[default]
    Daily,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct MetricsConfig {}

// ------------------------------------------------------------------------------------------------
// Public Functions
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Private Macros
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Private Types
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Private Functions
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Sub-Modules
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Unit Tests
// ------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use std::{net::IpAddr, str::FromStr};

    #[test]
    fn test_write_toml_config() {
        let config = Config {
            api: ApiConfig {
                host: IpAddr::from_str("127.0.0.1").unwrap().into(),
                port: 8080,
            },
            auth: AuthConfig { provider: None },
            event: EventConfig {
                listen: Some(EventSourceConfig {
                    tag_as: "N1MM".to_string(),
                    connection: EventConnection::Ip {
                        host: IpAddr::from_str("127.0.0.1").unwrap().into(),
                        port: 9901,
                    },
                }),
                broadcast: Some(EventConnection::Unix {
                    path: PathBuf::from("/tmp/qsolog-events"),
                }),
            },
            storage: StorageConfig {
                provider: StorageProvider::Sqlite {
                    path: PathBuf::from("/Users/me/Documents/qsolog/db.sql"),
                },
            },
            rigs: vec![RigConfig {
                connect: Connection::from_str(
                    "serial:/dev/cu.usbserial-A10KMJZB:38400;stop-bits=2",
                )
                .unwrap(),
                usage: RigUsage::Read,
            }],
        };
        assert_eq!(
            r#"[api]
port = 8080

[api.host]
address = "127.0.0.1"

[auth]

[event.listen]
tag-as = "N1MM"

[event.listen.connection]
type = "ip"
port = 9901

[event.listen.connection.host]
address = "127.0.0.1"

[event.broadcast]
type = "unix"
path = "/tmp/qsolog-events"

[storage.provider]
provider = "sqlite"
path = "/Users/me/Documents/qsolog/db.sql"

[[rigs]]
usage = "read"

[rigs.connect]
type = "serial"
path = "/dev/cu.usbserial-A10KMJZB"
baud-rate = "Bd38400"
stop-bits = "Two"
"#,
            toml::to_string_pretty(&config).unwrap().as_str()
        );
    }
}
