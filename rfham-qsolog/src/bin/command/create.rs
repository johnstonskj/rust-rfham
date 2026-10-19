//!
//! Provides ..., a one-line description
//!
//! More detailed description
//!
//! # Examples
//!
//!

use crate::OnceCommand;
use rfham_qsolog::{config::StorageProvider, error::LogError, storage::sql::Database};
use std::process::ExitCode;
use tracing::trace;

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CreateDatabase {
    pub provider: StorageProvider,
    pub interactive: bool,
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl OnceCommand for CreateDatabase {
    type Output = ExitCode;
    type Error = LogError;

    fn execute(self) -> Result<Self::Output, Self::Error> {
        trace!(
            "-- CREATE DATABASE '{}';\n",
            Database::default_path().display()
        );
        let db = Database::create().expect("Failed to create database");

        db.connection()
            .execute(
                "INSERT INTO stations (callsign, name) VALUES (?1, ?2)",
                ("K7SKJ", "Simon"),
            )
            .expect("Failed to insert default station");

        let station_id = db.connection().last_insert_rowid();

        db.connection()
            .execute("INSERT INTO users (userid) VALUES (?1)", ("K7SKJ",))
            .expect("Failed to insert default user");

        db.connection()
            .execute(
                "INSERT INTO station_locations (station_id, kind, locator_grid, city, state_or_province, country, tz_offset) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", 
                ( station_id, "Home", "CN87", "Bellevue", "Washington", "USA", -480 )
            )
            .expect("Failed to insert default station");

        let location_id = db.connection().last_insert_rowid();

        db.connection()
            .execute(
                "INSERT INTO logs (label, default_station_id, default_station_location_id) VALUES (?1, ?2, ?3)", 
                ( "My First Log", station_id, location_id )
            )
            .expect("Failed to insert first log");

        let log_id = db.connection().last_insert_rowid();

        db.connection()
            .execute(
                "INSERT INTO entries (in_log, station_id, station_location_id, frequency, allocation_band, mode, recv_signal_report, txmt_signal_report) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)", 
                ( log_id, station_id, location_id, 52525, 6, "FM", "59", "59" )
            )
            .expect("Failed to insert first log entry");

        Ok(ExitCode::SUCCESS)
    }
}
