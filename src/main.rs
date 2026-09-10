use std::process::ExitCode;

use house_calculator::app_config::{Cli, Command, ShowTarget};
use house_calculator::commands::{
    run_calc, run_fixed_costs, run_labor, run_materials, run_prices, run_validate,
};

fn main() -> ExitCode {
    let cli = Cli::parse_args();

    match cli.command {
        None => run_calc(&cli.calc),
        Some(Command::Calc(args)) => run_calc(&args),
        Some(Command::Show { target }) => match target {
            ShowTarget::Prices { category } => run_prices(category.as_deref()),
            ShowTarget::Materials { category } => run_materials(category.as_deref()),
            ShowTarget::Labor => run_labor(),
            ShowTarget::FixedCosts => run_fixed_costs(),
        },
        Some(Command::Validate) => return run_validate(),
    }
    ExitCode::SUCCESS
}
