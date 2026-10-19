use crate::{
    COMMAND_NAME, OnceCommand, OnceCommandWith,
    command::{CreateDatabase, DumpDatabase, GenerateCompletions},
};
use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use colorchoice::ColorChoice;
use colorchoice_clap::Color;
use rfham_core::{callsigns::CallSign, countries::CountryCode};
use rfham_qsolog::{config::StorageProvider, error::LogError, storage::sql::Database};
use std::{path::PathBuf, process::ExitCode};
use strum::{Display as EnumDisplay, EnumIs, EnumString};
use tracing::{instrument, level_filters::LevelFilter, trace};

// ------------------------------------------------------------------------------------------------
// Public Types ❯ Top-Level CLI
// ------------------------------------------------------------------------------------------------

#[derive(Debug, Parser)]
#[command(name = COMMAND_NAME)]
#[command(about = "Rusty Ham CLI for QSO logging", long_about = None)]
pub struct Cli {
    /// Increase logging verbosity by one level per occurance.
    #[arg(
        long,
        short = 'v',
        action = ArgAction::Count,
        global = true,
    )]
    verbose: u8,

    /// Decrease logging verbosity by one level per occurance.
    #[arg(
        long,
        short = 'q',
        action = ArgAction::Count,
        global = true,
        conflicts_with = "verbose",
    )]
    quiet: u8,

    #[command(flatten)]
    color: Color,

    #[command(subcommand)]
    command: Commands,
}

// ------------------------------------------------------------------------------------------------
// Public Types ❯ Top-Level Commands
// ------------------------------------------------------------------------------------------------

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Create a new database.
    ///
    /// Currently this tool only supports single-user SQLite database backends.
    Create(CreateDatabaseCommand),

    /// Dump all database contents as a markdown formatted file to stdout.
    ///
    /// Currently this tool only supports single-user SQLite database backends.
    Dump(DumpDatabaseCommand),

    /// Import contacts from a file.
    Import(ImportContactsCommand),

    /// Export contacts to a file.
    Export(ExportContactsCommand),

    /// Run the QSO server.
    ///
    /// The server provides a RESTful API for the database of logs as well as event integration.
    Serve(RunServerCommand),

    // Query()

    // Tui()
    /// Generate command completions for a number of shells.
    Completions {
        /// Shell to generate completions for (defaults to $SHELL).
        shell: Option<Shell>,
    },
}

// ------------------------------------------------------------------------------------------------
// Public Types ❯ Individual Commands
// ------------------------------------------------------------------------------------------------

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct CreateDatabaseCommand {
    /// Primary callsign of the owning operator, also used as the user id of the database owner.
    #[arg(short = 'c', long)]
    callsign: CallSign,

    /// Name of the database owner.
    #[arg(short = 'n', long)]
    name: bool,

    /// The country code the owning operator is based in.
    #[arg(short = 'c', long, env = "RFHAM_COUNTRY")]
    country: CountryCode,

    /// Run in interactive mode.
    ///
    /// This will prompt for additional information and options creating a more useful
    /// initial database.
    #[arg(short = 'i', long)]
    interactive: bool,

    /// File path to contact database; this file must NOT exist.
    #[arg(short = 'd', long)]
    database_file: Option<PathBuf>,
}

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct DumpDatabaseCommand {
    /// File path to contact database; this file MUST exist.
    #[arg(short = 'd', long)]
    database_file: Option<PathBuf>,
}

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct ImportContactsCommand {
    /// File path to contact database; this file MUST exist.
    #[arg(short = 'd', long)]
    database_file: Option<PathBuf>,

    /// Format of the file to import.
    #[arg(short = 'f', long, default_value_t = ExternalContactFormat::Adif)]
    file_format: ExternalContactFormat,

    /// File to import
    file: PathBuf,
}

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct ExportContactsCommand {
    /// File path to contact database; this file MUST exist.
    #[arg(short = 'd', long)]
    database_file: Option<PathBuf>,

    /// Format of the file to export.
    #[arg(short = 'f', long, default_value_t = ExternalContactFormat::Adif)]
    file_format: ExternalContactFormat,

    /// File to export to
    file: PathBuf,
}

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct RunServerCommand {
    /// File path for TOML config file.
    #[arg(short = 'c', long)]
    config_file: Option<PathBuf>,

    /// Show the monitor TUI.
    #[arg(short = 'm', long)]
    monitor: bool,
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    ValueEnum,
    EnumDisplay,
    EnumIs,
    EnumString,
)]
pub enum ExternalContactFormat {
    #[default]
    Adif,
}

// ------------------------------------------------------------------------------------------------
// Private Types
// ------------------------------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct Globals {
    #[allow(unused)]
    verbose_arg_count: u8,
    #[allow(unused)]
    quiet_arg_count: u8,
    #[allow(unused)]
    color_choice: ColorChoice,
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl OnceCommand for Cli {
    type Output = ExitCode;
    type Error = LogError;

    #[instrument(name = "cli")]
    fn execute(self) -> Result<Self::Output, Self::Error> {
        trace!("Setting color globals to `{:?}`", self.color.as_choice());
        self.color.write_global();
        match self.color.as_choice() {
            ColorChoice::Always | ColorChoice::AlwaysAnsi => colored::control::set_override(true),
            ColorChoice::Never => colored::control::set_override(false),
            ColorChoice::Auto => {}
        }
        self.command.execute_with(Globals {
            verbose_arg_count: self.verbose,
            quiet_arg_count: self.quiet,
            color_choice: self.color.as_choice(),
        })
    }
}

impl Cli {
    pub fn max_level_filter(&self) -> LevelFilter {
        const DEFAULT_LEVEL_ERROR: u8 = 1;
        let offset = self.verbose as i16 - self.quiet as i16;
        match i16::from(DEFAULT_LEVEL_ERROR).saturating_add(offset) {
            i16::MIN..=0 => LevelFilter::OFF,
            1 => LevelFilter::ERROR,
            2 => LevelFilter::WARN,
            3 => LevelFilter::INFO,
            4 => LevelFilter::DEBUG,
            5..=i16::MAX => LevelFilter::TRACE,
        }
    }
}

impl OnceCommandWith for Commands {
    type Output = ExitCode;
    type Error = LogError;
    type Value = Globals;

    fn execute_with(self, _globals: Globals) -> Result<Self::Output, Self::Error> {
        match self {
            Self::Create(cmd) => CreateDatabase {
                provider: StorageProvider::Sqlite(
                    cmd.database_file
                        .map(|p| p.clone())
                        .unwrap_or_else(|| Database::default_path()),
                ),
                interactive: cmd.interactive,
            }
            .execute(),
            Self::Dump(cmd) => DumpDatabase {
                provider: StorageProvider::Sqlite(
                    cmd.database_file
                        .map(|p| p.clone())
                        .unwrap_or_else(|| Database::default_path()),
                ),
            }
            .execute(),
            Self::Import(_cmd) => {
                unimplemented!()
            }
            Self::Export(_cmd) => {
                unimplemented!()
            }
            Self::Serve(_cmd) => {
                unimplemented!()
            }
            Self::Completions { shell } => GenerateCompletions::new(shell).execute(),
        }
    }
}
