use crate::{
    error::CliError,
};
use clicmd::{
    CliWithSubCommands, CommandFactory, ExternalSubCommand, OnceCommandWith, CompletionSubCommand, 
    clap::Subcommand
};
use std::process::ExitCode;

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

type Cli = CliWithSubCommands<Commands>;

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Show or calculate antenna details.
    #[command(subcommand)]
    Antenna(AntennaCommands),

    /// Output a formatted band plan for a given country.
    #[command(subcommand)]
    BandPlan(BandPlanCommands),

    /// Callsign commands.
    #[command(subcommand)]
    CallSign(CallSignCommands),

    /// Generate command completions for a number of shells.
    Completions(CompletionSubCommand),

    /// Show, or initialize, or edit, the current configuration.
    #[command(subcommand)]
    Config(ConfigCommands),

    /// Rig Connection test/scripting.
    #[command(subcommand)]
    Connect(ConnectionCommands),

    #[command(external_subcommand)]
    External(#[arg(num_args = 1..)] Vec<String>),
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl OnceCommandWith for Commands {
    type Output = ExitCode;
    type Error = CliError;
    type Value = Globals;

    fn execute_with(self, globals: Globals) -> Result<Self::Output, Self::Error> {
        match self {
            Self::Antenna(cmds) => cmds.execute(),
            Self::BandPlan(cmds) => cmds.execute(),
            Self::CallSign(cmds) => cmds.execute(),
            Self::Config(cmds) => cmds.execute(),
            Self::Connect(cmds) => cmds.execute(),
            // One-shot commands.
            Self::Completions(cmd) => cmd.execute_once_with(<Cli as CommandFactory>::command()),
            Self::External(args) => ExternalSubCommand::from(args).execute_once_with("got".into())?,
        }
        Ok(ExitCode::SUCCESS)
    }
}

// ------------------------------------------------------------------------------------------------
// Sub-Modules
// ------------------------------------------------------------------------------------------------

mod antennas;
use antennas::AntennaCommands;
mod bands;
use bands::BandPlanCommands;
mod callsign;
use callsign::CallSignCommands;
mod config;
use config::ConfigCommands;
mod connect;
use connect::ConnectionCommands;
