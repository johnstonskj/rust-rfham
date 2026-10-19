//!
//! Provides the SQL schema and database access layer for the RF Ham QSO Log application.
//!
//! More detailed description
//!

use crate::error::LogError;
use rfham_core::callsigns::CallSign;
use rusqlite::{Connection, OpenFlags, functions::FunctionFlags};
use std::{env, env::current_dir, path::PathBuf};
use tracing::trace;
use uuid::Uuid;

// ------------------------------------------------------------------------------------------------
// Schema
// ------------------------------------------------------------------------------------------------

const DATABASE_DIR_NAME: &str = "RF Ham";
const DATABASE_FILE_NAME: &str = "rfham-qsolog.db";

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Debug)]
pub struct Database {
    conn: Connection,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Log {
    id: i64,
    public_id: Uuid,
    label: String,
    owner: CallSign,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LogEntry {
    id: Uuid,
    in_log: Uuid,
}

// ------------------------------------------------------------------------------------------------
// Public Functions
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Private Macros
// ------------------------------------------------------------------------------------------------

#[macro_use]
mod macros;

// ------------------------------------------------------------------------------------------------
// Private Types
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl Database {
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    ///
    /// Return the default path used to locate the database file.
    ///
    /// Location priority:
    ///
    /// 1. The path specified by the `RFHAM_QSOLOG_DB_PATH` environment variable.
    /// 2. The `XDG_DOCUMENTS_DIR` environment variable, if set, followed by `DATABASE_DIR_NAME`
    ///    and `DATABASE_FILE_NAME`.
    /// 3. The `HOME` environment variable, if set, followed by `Documents`, `DATABASE_DIR_NAME`
    ///    and `DATABASE_FILE_NAME`.
    /// 4. The current working directory, followed by `Documents`, `DATABASE_DIR_NAME` and
    ///    `DATABASE_FILE_NAME`.
    ///
    pub fn default_path() -> PathBuf {
        env::var("RFHAM_QSOLOG_DB_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                env::var("XDG_DOCUMENTS_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| {
                        env::var("HOME")
                            .map(PathBuf::from)
                            .unwrap_or_else(|_| current_dir().expect("No current directory?"))
                            .join("Documents")
                    })
                    .join(DATABASE_DIR_NAME)
                    .join(DATABASE_FILE_NAME)
            })
    }

    ///
    /// Returns `true` if the database file exists.
    ///
    pub fn exists() -> bool {
        Self::default_path().is_file()
    }

    ///
    /// Creates the database file if it does not exist and returns a `Database` instance.
    ///
    /// # Errors
    ///
    /// Returns a `LogError` if the database file cannot be created or if there is an error
    /// defining the necessary SQLite functions or executing DDL statements.
    ///
    pub fn create() -> Result<Self, LogError> {
        let conn = Connection::open_with_flags(
            Self::default_path(),
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_URI
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|e| LogError::SqlConnection(Self::default_path().clone(), e))?;

        //
        // Creates the SQLite scalar function `generate_random_uuid` which returns a new UUID v7 as
        // a string.
        //
        conn.create_scalar_function(
            "gen_random_uuid",
            0,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            |_| Ok(Uuid::now_v7().to_string()),
        )
        .map_err(|e| LogError::SqlDefinition("SCALAR FUNCTION gen_random_uuid".to_string(), e))?;

        //
        // Creates the SQLite scalar function `regexp` which allows using regular expressions in
        // SQL queries and more importantly in check constraints.
        //
        // ```sql
        // CREATE TABLE example (
        //     version TEXT CHECK (version REGEXP '^[0-9]+(\\.[0-9]+(\\.[0-9]+)?)?$')
        // )
        // ```
        //
        conn.create_scalar_function(
            "regexp",
            2,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            |ctx| {
                let pattern: String = ctx.get::<String>(0)?;
                let column_value: String = ctx.get::<String>(1)?;
                trace!("sqlite function 'regexp' pattern: {pattern}, column_value: {column_value}");
                let re = regex::Regex::new(&pattern)
                    .map_err(|e| rusqlite::Error::UserFunctionError(Box::new(e)))?;
                Ok(re.is_match(&column_value))
            },
        )
        .map_err(|e| LogError::SqlDefinition("SCALAR FUNCTION regexp".to_string(), e))?;

        ddl!(
            conn,
            create_table!(version_info(
                row!(meta created),
                row!(meta modified),
                row!(semver schema_version not_null),
                row!(text extensions)
            ))
        );

        ddl!(
            conn,
            create_trigger!(
                meta modified on version_info
            )
        );

        dml!(
            conn,
            version_info insert (
                schema_version => "1.0"
            )
        );

        ddl!(
            conn,
            create_table!(users(
                row!(primary_key),
                row!(external_key),
                row!(meta created),
                row!(meta modified),
                row!(callsign userid not_null)
            ))
        );

        ddl!(
            conn,
            create_index!(unique idx_users_external_key on users (
                external_id
            ))
        );

        ddl!(
            conn,
            create_index!(unique idx_users_userid on users (
                userid
            ))
        );

        ddl!(
            conn,
            create_table!(logs(
                row!(primary_key),
                row!(external_key),
                row!(meta created),
                row!(text purpose),
                row!(label label not_null),
                row!(integer default_station_id not_null),
                row!(integer default_station_location_id not_null),
                row!(text notes),
                row!(foreign_key default_station_id => stations : id),
                row!(foreign_key default_station_location_id => station_locations : id)
            ))
        );

        ddl!(
            conn,
            create_index!(unique idx_logs_external_key on logs (
                external_id
            ))
        );

        ddl!(
            conn,
            create_table!(entries(
                row!(primary_key),
                row!(integer in_log not_null),
                row!(external_key),
                row!(meta created),
                row!(timestamp started),
                row!(timestamp ended),
                row!(integer station_id not_null),
                row!(integer station_location_id not_null),
                row!(callsign club_callsign),
                row!(integer competition_id),
                row!(integer frequency not_null),
                row!(decimal allocation_band not_null),
                row!(text mode not_null),
                row!(text recv_signal_report not_null),
                row!(text txmt_signal_report not_null),
                row!(text notes),
                row!(foreign_key in_log => logs : id),
                row!(foreign_key station_id => stations : id),
                row!(foreign_key station_location_id => station_locations : id),
                row!(foreign_key competition_id => competitions : id)
            ))
        );

        ddl!(
            conn,
            create_index!(unique idx_entries_in_log on entries (
                id, in_log
            ))
        );
        ddl!(
            conn,
            create_index!(unique idx_entries_external_key on entries (
                external_id
            ))
        );
        ddl!(
            conn,
            create_index!(unique idx_entries_station_id on entries (
                station_id
            ))
        );
        ddl!(
            conn,
            create_index!(unique idx_entries_station_location_id on entries (
                station_location_id
            ))
        );
        ddl!(
            conn,
            create_index!(unique idx_entries_band on entries (
                allocation_band
            ))
        );
        ddl!(
            conn,
            create_index!(unique idx_entries_mode on entries (
                mode
            ))
        );

        ddl!(
            conn,
            create_table!(stations(
                row!(primary_key),
                row!(meta created),
                row!(callsign callsign not_null),
                row!(label name not_null),
                row!(text notes)
            ))
        );

        ddl!(
            conn,
            create_index!(unique idx_stations_callsign on stations (
                callsign
            ))
        );

        // TO-ADD: itu_region, itu_zone, dx_zone
        ddl!(
            conn,
            create_table!(station_locations(
                row!(primary_key),
                row!(integer station_id not_null),
                row!(meta created),
                row!(text kind not_null),
                row!(grid locator_grid),
                row!(integer elevation),
                row!(text street),
                row!(text street_line_2),
                row!(text city),
                row!(text county_or_district),
                row!(text state_or_province),
                row!(text postal_code),
                row!(text country),
                row!(integer tz_offset),
                row!(integer itu_zone in 1 to 3),
                row!(text notes),
                row!(foreign_key station_id => stations : id)
            ))
        );

        ddl!(
            conn,
            create_index!(idx_stations_grid on station_locations (
                locator_grid
            ))
        );
        ddl!(
            conn,
            create_index!(idx_stations_state_or_province on station_locations (
                state_or_province
            ))
        );
        ddl!(
            conn,
            create_index!(idx_stations_country on station_locations (
                country
            ))
        );

        ddl!(
            conn,
            create_table!(competitions(
                row!(primary_key),
                row!(meta created),
                row!(text kind not_null),
                row!(text notes)
            ))
        );

        ddl!(
            conn,
            create_table!(tag_groups(
                row!(primary_key),
                row!(meta created),
                row!(label label not_null)
            ))
        );

        let activity_group = dml!(
            conn,
            tag_groups insert (
                label => "Activities"
            )
        );

        ddl!(
            conn,
            create_table!(tags(
                row!(primary_key),
                row!(meta created),
                row!(integer in_group),
                row!(text tag not_null),
                row!(label display not_null),
                row!(text font_icon),
                row!(foreign_key in_group => tag_groups : id)
            ))
        );

        ddl!(
            conn,
            create_index!(unique idx_tags_tag on tags (
                tag
            ))
        );

        ddl!(
            conn,
            create_index!(idx_tags_group_tag on tags (
                in_group, tag
            ))
        );

        dml!(
            conn,
            tags insert (
                in_group => activity_group,
                tag => "POTA",
                display => "Parks on the Air (POTA) activities",
                font_icon => "🏞️"
            )
        );

        dml!(
            conn,
            tags insert (
                in_group => activity_group,
                tag => "SOTA",
                display => "Summits on the Air (SOTA) activities",
                font_icon => "⛰️"
            )
        );

        dml!(
            conn,
            tags insert (
                in_group => activity_group,
                tag => "IOTA",
                display => "Islands in the Air (IOTA) activities",
                font_icon => "🏝️"
            )
        );

        dml!(
            conn,
            tags insert (
                in_group => activity_group,
                tag => "Field—Day",
                display => "ARRL Field Day"
            )
        );

        Ok(Self { conn })
    }

    ///
    /// Opens an existing database file and returns a `Database` instance.
    ///
    /// # Errors
    ///
    /// Returns a `LogError` if the database file cannot be opened.
    ///
    pub fn open() -> Result<Self, LogError> {
        Ok(Self {
            conn: Connection::open_with_flags(
                Self::default_path(),
                OpenFlags::SQLITE_OPEN_READ_WRITE
                    | OpenFlags::SQLITE_OPEN_URI
                    | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )
            .map_err(|e| LogError::SqlConnection(Self::default_path().clone(), e))?,
        })
    }
}

// ------------------------------------------------------------------------------------------------
// Private Functions
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// Sub-Modules
// ------------------------------------------------------------------------------------------------
