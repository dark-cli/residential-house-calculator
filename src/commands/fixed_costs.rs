use std::path::Path;

use prettytable::{format, row, Table};

use crate::commands::format_iqd;
use crate::layers::input::load_fixed_costs_config;

pub fn run_fixed_costs() {
    let fixed = load_fixed_costs_config(Path::new("data/pricing/fixed_costs.toml"))
        .expect("Failed to load fixed_costs.toml");

    println!("\n# FIXED COSTS\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Category", "Description", "Cost (IQD)"]);

    if let Some(item) = &fixed.fixed.foundation_wall {
        table.add_row(row!["Foundation wall", item.description, format_iqd(item.cost_iqd)]);
    }

    table.printstd();
    println!();
}
