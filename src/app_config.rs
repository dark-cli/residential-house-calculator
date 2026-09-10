use clap::{Parser, Subcommand, ValueEnum};
use crate::types::WallVariant;

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    /// Pretty terminal tables with box-drawing characters
    Terminal,
    /// Markdown tables (for piping into documents)
    Markdown,
}

#[derive(Parser, Debug)]
#[command(name = "house_calculator")]
#[command(about = "Construction tender document calculator", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    #[command(flatten)]
    pub calc: CalcArgs,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Run the full construction cost calculation (default)
    Calc(CalcArgs),

    /// Show pricing, materials, labor rates, or fixed costs
    Show {
        #[command(subcommand)]
        target: ShowTarget,
    },

    /// Cross-check every config file for typos, bad references,
    /// missing required fields, etc. Exits non-zero on any problem.
    Validate,
}

#[derive(Subcommand, Debug)]
pub enum ShowTarget {
    /// Show a summary of all material prices
    Prices {
        /// Filter by category: bricks, concrete, steel, cement, sand, mortar
        #[arg(long)]
        category: Option<String>,
    },

    /// Show a summary of all materials (physical properties + prices)
    Materials {
        /// Filter by category: bricks, concrete, steel, cement, sand, mortar
        #[arg(long)]
        category: Option<String>,
    },

    /// Show labor rates
    Labor,

    /// Show fixed costs
    FixedCosts,
}

#[derive(clap::Args, Debug, Clone)]
pub struct CalcArgs {
    /// Wall type: single (12cm) or double (25cm)
    #[arg(long, value_parser = parse_wall_variant, default_value = "double")]
    pub wall_type: WallVariant,

    /// Skip detailed calculations output
    #[arg(long)]
    pub no_logs: bool,

    /// Filter by section tag
    #[arg(long)]
    pub section: Option<String>,

    /// Filter by construction phase
    #[arg(long)]
    pub phase: Option<String>,

    /// Output format for tables
    #[arg(long, value_enum, default_value_t = OutputFormat::Terminal)]
    pub format: OutputFormat,
}

fn parse_wall_variant(s: &str) -> Result<WallVariant, String> {
    match s {
        "single" => Ok(WallVariant::Single),
        "double" => Ok(WallVariant::Double),
        _ => Err(format!("Invalid wall type '{}'. Use 'single' or 'double'.", s)),
    }
}

impl Cli {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
