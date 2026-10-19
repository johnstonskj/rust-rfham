// This module contains a top-level struct `Cli` which uses `clap_derive` to implement the
/// Command-Line structure. A `Commands` enum contains the set of commands and their specific
/// argument structs.
///
/// All types implement `OnceCommand` to allow the simple cascade of execution.
pub(crate) mod cli;

/// Actual implementation types, if necessary, are here. These are typically structs with their
/// context set by the cli (using explicit `new` constructors) and then their implementation of
/// `OnceCommand::execute` is called.
pub(crate) mod command;

/// Initializes any/all of tracing, logging, and metrics. A top-level `init()` function performs
/// all necessary initialization.
pub(crate) mod telemetry;

use self::cli::Cli;
use clap::Parser;
use colored::Colorize;
use std::{fmt::Display, process::ExitCode};
use strum::{Display as EnumDisplay, EnumIs, EnumIter, EnumString};

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

pub trait OnceCommand {
    /// The type returned on successful execution.
    type Output;
    /// The error type returned on failure.
    type Error: std::error::Error;

    /// Executes the command, consuming self.
    fn execute(self) -> Result<Self::Output, Self::Error>;
}

pub trait OnceCommandWith {
    /// The type returned on successful execution.
    type Output;
    /// The error type returned on failure.
    type Error: std::error::Error;
    type Value: ?Sized;

    fn execute_with(self, value: Self::Value) -> Result<Self::Output, Self::Error>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliMessage {
    severity: Severity,
    message: String,
    context: Option<String>,
    notes: Vec<Note>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    content: String,
    kind: NoteKind,
}

#[derive(Clone, Debug, PartialEq, Eq, EnumDisplay, EnumIs, EnumString, EnumIter)]
pub enum Severity {
    Information,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, EnumDisplay, EnumIs, EnumString, EnumIter)]
pub enum NoteKind {
    Help,
    Note,
    #[strum(serialize = "See Also")]
    SeeAlso,
}

// ------------------------------------------------------------------------------------------------
// Main
// ------------------------------------------------------------------------------------------------

const COMMAND_NAME: &str = env!("CARGO_BIN_NAME");

// CLI functions that propogate errors _should_ use `ExitCode` to denote success/failure
// even if no explicit errors occurred.
fn main() -> ExitCode {
    let command_line = Cli::parse();

    match telemetry::init(command_line.max_level_filter()) {
        Ok(exit_code) => exit_code,
        Err(e) => {
            unhandled_error(e).print();
            return ExitCode::FAILURE;
        }
    };

    match command_line.execute() {
        Ok(exit_code) => exit_code,
        Err(e) => {
            unhandled_error(e).print();
            return ExitCode::FAILURE;
        }
    };

    ExitCode::SUCCESS
}

// ------------------------------------------------------------------------------------------------
// Public Functions
// ------------------------------------------------------------------------------------------------

pub fn unhandled_error<E: std::error::Error>(error: E) -> CliMessage {
    CliMessage::error("an unhandled error has been detected, sorry about that")
        .with_context(format!("Error {error}"))
        .with_notes([
            Note::note("if this re-occurs, please file a bug"),
            Note::see_also("https://github.com/johnstonskj/rust-rfham/issues"),
        ])
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl<T, O, E, V> OnceCommand for T
where
    E: std::error::Error,
    V: Default,
    T: OnceCommandWith<Output = O, Error = E, Value = V>,
{
    type Output = O;
    type Error = E;

    fn execute(self) -> Result<Self::Output, Self::Error> {
        Self::execute_with(self, V::default())
    }
}

// ------------------------------------------------------------------------------------------------

impl Display for CliMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (icon, severity, message) = match self.severity {
            Severity::Information => ("💡", self.severity.to_string(), self.message.to_string()),
            Severity::Warning => (
                "⚠️",
                self.severity.to_string().bold().yellow().to_string(),
                self.message.to_string(),
            ),
            Severity::Error => (
                "🛑",
                self.severity.to_string().bold().red().to_string(),
                self.message.to_string().bold().to_string(),
            ),
        };
        writeln!(f, "{} {}: {}", icon, severity, message)?;
        if let Some(context) = &self.context {
            writeln!(
                f,
                "{} {}",
                if self.notes.is_empty() {
                    "   └── 🔎"
                } else {
                    "   ├── 🔎"
                },
                context.blue()
            )?;
        }
        for (note, is_last) in self
            .notes
            .iter()
            .enumerate()
            .map(|(i, n)| (n, i == self.notes.len() - 1))
        {
            writeln!(
                f,
                "{} {}",
                if is_last {
                    "   └──"
                } else {
                    "   ├──"
                },
                format!(
                    "{}  {} {}",
                    match note.kind {
                        NoteKind::Help => "ℹ️",
                        NoteKind::Note => "🗒️",
                        NoteKind::SeeAlso => "🔗",
                    },
                    note.kind,
                    note.content
                )
                .dimmed()
            )?;
        }
        Ok(())
    }
}

impl CliMessage {
    pub fn new<S: Into<String>>(severity: Severity, message: S) -> Self {
        Self {
            severity,
            message: message.into(),
            context: Default::default(),
            notes: Default::default(),
        }
    }

    pub fn error<S: Into<String>>(message: S) -> Self {
        Self::new(Severity::Error, message)
    }

    #[allow(dead_code)]
    pub fn warning<S: Into<String>>(message: S) -> Self {
        Self::new(Severity::Warning, message)
    }

    #[allow(dead_code)]
    pub fn infomation<S: Into<String>>(message: S) -> Self {
        Self::new(Severity::Information, message)
    }

    pub fn with_context<S: Into<String>>(mut self, context: S) -> Self {
        self.context = Some(context.into());
        self
    }

    pub fn with_notes<I: IntoIterator<Item = Note>>(mut self, notes: I) -> Self {
        self.notes = notes.into_iter().collect();
        self
    }

    pub fn with_note(mut self, note: Note) -> Self {
        self.notes = vec![note];
        self
    }

    pub fn print(&self) {
        match self.severity {
            Severity::Information => println!("{self}"),
            Severity::Warning => print!("{self}"),
            Severity::Error => eprint!("{self}"),
        }
    }
}

// ------------------------------------------------------------------------------------------------

impl Note {
    pub fn new<S: Into<String>>(kind: NoteKind, content: S) -> Self {
        Self {
            kind,
            content: content.into(),
        }
    }

    pub fn help<S: Into<String>>(content: S) -> Self {
        Self::new(NoteKind::Help, content)
    }

    #[allow(clippy::self_named_constructors)]
    pub fn note<S: Into<String>>(content: S) -> Self {
        Self::new(NoteKind::Note, content)
    }

    pub fn see_also<S: Into<String>>(content: S) -> Self {
        Self::new(NoteKind::SeeAlso, content)
    }
}
