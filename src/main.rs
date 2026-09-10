mod app_config;
mod calculations;
mod commands;
mod layers;
mod types;

use app_config::{Cli, Command};
use commands::{run_calc, run_fixed_costs, run_labor, run_materials, run_prices};

fn main() {
    let cli = Cli::parse_args();

    match cli.command {
        None => run_calc(&cli.calc),
        Some(Command::Calc(args)) => run_calc(&args),
        Some(Command::Prices { category }) => run_prices(category.as_deref()),
        Some(Command::Materials { category }) => run_materials(category.as_deref()),
        Some(Command::Labor) => run_labor(),
        Some(Command::FixedCosts) => run_fixed_costs(),
    }
}
