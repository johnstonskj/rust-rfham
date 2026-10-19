//!
//! Provides ..., a one-line description
//!
//! More detailed description
//!
//! # Examples
//!
//! ```rust
//! ```
//!

use rfham_qsolog::error::LogError;
use std::process::ExitCode;
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

// ------------------------------------------------------------------------------------------------
// Public Functions
// ------------------------------------------------------------------------------------------------

pub fn init(max_log_level: LevelFilter) -> Result<ExitCode, LogError> {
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
