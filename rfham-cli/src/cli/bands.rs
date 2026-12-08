use crate::{
    command::bands::{ListBandPlans, ShowBandPlan, ShowItuAllocations},
    error::CliError,
};
use clicmd::{CommandOnce, clap::{Args, Subcommand}};
use rfham_config::load_global_config;
use rfham_core::countries::CountryCode;
use rfham_itu::allocations::AllocationBand;
use std::process::ExitCode;
use tracing::instrument;

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Debug, Subcommand)]
pub enum BandPlanCommands {
    /// List currently known band plans by country.
    List,
    /// Show the ITU band allocations for each region.
    Itu,
    /// Show a given country's band plan.
    Show(CmdShowBandPlan),
}

#[derive(Debug, Args)]
#[command(arg_required_else_help = true)]
pub struct CmdShowBandPlan {
    /// Show only this band
    #[arg(short = 'b', long, requires = "country")]
    band: Vec<AllocationBand>,

    // TODO: add a license option to show only band data for a given license class.
    /// Show the band plan for this country
    #[arg(env = "RFHAM_COUNTRY")]
    country: CountryCode,
}

// ------------------------------------------------------------------------------------------------
// Implementations
// ------------------------------------------------------------------------------------------------

impl CommandOnce for BandPlanCommands {
    type Output = ExitCode;
    type Error = CliError;

    fn execute_once(self) -> Result<Self::Output, Self::Error> {
        match self {
            Self::List => ListBandPlans.execute(),
            Self::Itu => ShowItuAllocations.execute(),
            Self::Show(cmd_show_band_plan) => cmd_show_band_plan.execute(),
        }
    }
}

impl CommandOnce for CmdShowBandPlan {
    type Output = ExitCode;
    type Error = CliError;

    #[instrument(name = "bandplan_show")]
    fn execute_once(self) -> Result<Self::Output, Self::Error> {
        load_global_config()?;
        ShowBandPlan::new(self.country, self.band).execute()
    }
}
