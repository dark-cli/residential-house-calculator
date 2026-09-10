use std::path::Path;

use prettytable::{format, row, Table};

use crate::commands::format_iqd;
use crate::layers::input::load_labor_rates_config;
use crate::types::LaborRate;

fn rate_display(rate: &Option<LaborRate>) -> (String, String) {
    match rate {
        Some(r) => {
            if let Some(v) = r.cost_iqd_per_tonne {
                (format_iqd(v), "IQD/tonne".to_string())
            } else if let Some(v) = r.cost_iqd_per_m3 {
                (format_iqd(v), "IQD/m³".to_string())
            } else if let Some(v) = r.cost_iqd_per_m2 {
                (format_iqd(v), "IQD/m²".to_string())
            } else {
                ("-".to_string(), "-".to_string())
            }
        }
        None => ("-".to_string(), "-".to_string()),
    }
}

pub fn run_labor() {
    let labor = load_labor_rates_config(Path::new("data/pricing/labor_rates.toml"))
        .expect("Failed to load labor_rates.toml");

    println!("\n# LABOR RATES\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Category", "Rate", "Unit"]);

    let categories = [
        ("Steel reinforcement", &labor.labor.steel),
        ("Concrete", &labor.labor.concrete),
        ("Formwork", &labor.labor.formwork),
        ("Brick laying", &labor.labor.brick),
        ("Mortar", &labor.labor.mortar),
    ];

    for (name, rate) in &categories {
        let (rate_str, unit) = rate_display(rate);
        table.add_row(row![name, rate_str, unit]);
    }

    table.printstd();
    println!();
}
