//!
//! Provides ..., a one-line description
//!
//! More detailed description
//!
//! # Examples
//!

use crate::OnceCommand;
use colored::Colorize;
use rfham_qsolog::{config::StorageProvider, error::LogError, storage::sql::Database};
use std::{collections::HashMap, process::ExitCode};

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DumpDatabase {
    pub provider: StorageProvider,
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl OnceCommand for DumpDatabase {
    type Output = ExitCode;
    type Error = LogError;

    fn execute(self) -> Result<Self::Output, Self::Error> {
        let db = Database::open().expect("Failed to open database");

        let mut all_logs = db
            .connection()
            .prepare("SELECT * FROM logs")
            .expect("Failed to prepare query");
        let mut rows = all_logs.query([]).expect("Failed to execute query");

        while let Some(row) = rows.next().expect("Failed to fetch row") {
            let external_id: String = row.get("external_id").expect("Failed to get external_id");
            let created: String = row.get("created").expect("Failed to get created");
            let label: String = row.get("label").expect("Failed to get label");
            let default_station_id: i64 = row.get("default_station_id").unwrap_or_default();
            let default_station_location_id: i64 =
                row.get("default_station_location_id").unwrap_or_default();

            header_1(&format!("Log: {}", label));
            let mut log_fields: HashMap<&str, String> = HashMap::new();

            if let Some(purpose) = row.get::<&str, String>("purpose").ok() {
                log_fields.insert("Purpose", purpose);
            }
            log_fields.insert("Created", format!("{created} ({external_id})"));

            let mut station_query = db
                .connection()
                .prepare("SELECT * FROM stations WHERE id = ?1")
                .expect("Failed to prepare query");
            station_query
                .query_one([default_station_id], |row| {
                    log_fields.insert(
                        "Station callsign",
                        row.get::<&str, String>("callsign").unwrap_or_default(),
                    );
                    log_fields.insert(
                        "Operator Name",
                        row.get::<&str, String>("name").unwrap_or_default(),
                    );
                    if let Some(notes) = row.get::<&str, String>("notes").ok() {
                        log_fields.insert("Notes", notes);
                    }
                    Ok(())
                })
                .expect("Failed to execute query");

            let mut location_query = db
                .connection()
                .prepare("SELECT * FROM station_locations WHERE id = ?1")
                .expect("Failed to prepare query");
            location_query
                .query_one([default_station_location_id], |row| {
                    log_fields.insert(
                        "Location Kind",
                        row.get::<&str, String>("kind").unwrap_or_default(),
                    );
                    if let Some(locator_grid) = row.get::<&str, String>("locator_grid").ok() {
                        log_fields.insert("Locator grid", locator_grid);
                    }
                    if let Some(street) = row.get::<&str, String>("street").ok() {
                        log_fields.insert("Street", street);
                    }
                    if let Some(street_line_2) = row.get::<&str, String>("street_line_2").ok() {
                        log_fields.insert("Street Line 2", street_line_2);
                    }
                    if let Some(city) = row.get::<&str, String>("city").ok() {
                        log_fields.insert("City", city);
                    }
                    if let Some(county_or_district) =
                        row.get::<&str, String>("county_or_district").ok()
                    {
                        log_fields.insert("County/District", county_or_district);
                    }
                    if let Some(state_or_province) =
                        row.get::<&str, String>("state_or_province").ok()
                    {
                        log_fields.insert("State/Province", state_or_province);
                    }
                    if let Some(postal_code) = row.get::<&str, String>("postal_code").ok() {
                        log_fields.insert("Postal Code", postal_code);
                    }
                    if let Some(country) = row.get::<&str, String>("country").ok() {
                        log_fields.insert("Country", country);
                    }
                    if let Some(tz_offset) = row.get::<&str, i64>("tz_offset").ok() {
                        log_fields.insert(
                            "TZ Offset",
                            format!("{:+02}:{:02}", tz_offset / 60, (tz_offset % 60).abs()),
                        );
                    }
                    if let Some(notes) = row.get::<&str, String>("notes").ok() {
                        log_fields.insert("Notes", notes);
                    }
                    Ok(())
                })
                .expect("Failed to execute query");
            group_of_fields(log_fields);

            header_2("Log Entries");

            let mut entries = db
                .connection()
                .prepare("SELECT * FROM entries WHERE in_log = ?1")
                .expect("Failed to prepare query");
            let mut entry_rows = entries
                .query([default_station_id])
                .expect("Failed to execute query");

            while let Some(entry_row) = entry_rows.next().expect("Failed to fetch entry row") {
                let created: String = entry_row.get("created").expect("Failed to get created");
                let started: Option<String> =
                    entry_row.get("started").expect("Failed to get started");
                let ended: Option<String> = entry_row.get("ended").expect("Failed to get ended");
                let frequency: Option<i64> =
                    entry_row.get("frequency").expect("Failed to get frequency");
                let band: Option<i64> = entry_row
                    .get("allocation_band")
                    .expect("Failed to get band");
                let mode: Option<String> = entry_row.get("mode").expect("Failed to get mode");
                let rst_received: Option<String> = entry_row
                    .get("recv_signal_report")
                    .expect("Failed to get recv_signal_report");
                let rst_sent: Option<String> = entry_row
                    .get("txmt_signal_report")
                    .expect("Failed to get txmt_signal_report");

                // lookup your location?
                // look up station
                // lookup station location
                // lookup competition

                println!(
                    "| {:<19} | {:<19} | {:<19} | {:<10} | {:<10} | {:<10} | {:<8} | {:<8}",
                    "Created".bold(),
                    "Started".bold(),
                    "Ended".bold(),
                    "Frequency".bold(),
                    "Band".bold(),
                    "Mode".bold(),
                    "▼RST".bold(),
                    "▲RST".bold()
                );
                println!(
                    "|-{:-<19}-|-{:-<19}-|-{:-<19}-|-{:-<10}-|-{:-<10}-|-{:-<10}-|-{:-<8}-|-{:-<8}-|",
                    "", "", "", "", "", "", "", ""
                );
                println!(
                    "| {:<19} | {:<19} | {:<19} | {:<10} | {:<10} | {:<10} | {:<8} | {:<8} |",
                    created,
                    started.unwrap_or_default(),
                    ended.unwrap_or_default(),
                    frequency.unwrap_or_default(),
                    band.unwrap_or_default(),
                    mode.unwrap_or_default(),
                    rst_received.unwrap_or_default(),
                    rst_sent.unwrap_or_default()
                );
            }
        }

        Ok(ExitCode::SUCCESS)
    }
}

// ------------------------------------------------------------------------------------------------
// Private Functions
// ------------------------------------------------------------------------------------------------

#[inline(always)]
fn blank_line() {
    println!()
}

#[inline(always)]
fn header_1<S: AsRef<str>>(text: S) {
    header(text, "#")
}

#[inline(always)]
fn header_2<S: AsRef<str>>(text: S) {
    header(text, "##")
}

#[inline(always)]
fn header<S: AsRef<str>>(text: S, depth: &str) {
    blank_line();
    println!("{} {}", depth.dimmed(), text.as_ref().bold().underline());
    blank_line();
}

#[inline(always)]
fn label_width<S: AsRef<str>>(labels: impl Iterator<Item = S>) -> usize {
    labels
        .map(|s: S| s.as_ref().len())
        .max()
        .unwrap_or_default()
}

#[inline(always)]
fn group_of_fields(fields: HashMap<&str, String>) {
    let label_width = label_width(fields.keys());

    for (label, value) in fields {
        group_field(label_width, label, value);
    }
}

#[inline(always)]
fn group_field<L: AsRef<str>, V: AsRef<str>>(label_width: usize, label: L, value: V) {
    field(format!("{:>label_width$}", label.as_ref()), value)
}

#[inline(always)]
fn field<L: AsRef<str>, V: AsRef<str>>(label: L, value: V) {
    println!("{}: {}", label.as_ref().bold(), value.as_ref());
}
