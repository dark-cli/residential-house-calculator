mod types;
mod config;
mod calculator;
mod calculations;
mod app_config;
mod results_formatter;

use app_config::AppConfig;
use config::{load_bricks_config, load_walls_config, load_mortars_config, load_materials_config};
use calculations::{BrickCalculations, MortarCalculations, WallMaterialsCalculations};
use results_formatter::ResultsFormatter;
use std::path::Path;

fn main() {
    println!("House Calculator - Tender Document Generator");
    println!("حاسبة مستندات المناقصة للبناء\n");

    let config = AppConfig::new();

    // Load configuration files
    println!("Loading configuration files...\n");

    let bricks_config = load_bricks_config(Path::new("data/bricks.toml"))
        .expect("Failed to load bricks.toml");

    let walls_config = load_walls_config(Path::new("data/walls.toml"))
        .expect("Failed to load walls.toml");

    let mortars_config = load_mortars_config(Path::new("data/mortars.toml"))
        .expect("Failed to load mortars.toml");

    let materials_config = load_materials_config(Path::new("data/materials.toml"))
        .expect("Failed to load materials.toml");

    // Get the first (default) items
    let mortar = &mortars_config.mortars[0];
    let cement = materials_config.materials.iter().find(|m| m.material_type == "cement").expect("Cement not found");
    let sand = materials_config.materials.iter().find(|m| m.material_type == "sand").expect("Sand not found");

    // Select wall type based on CLI argument
    let selected_wall = walls_config.walls.iter()
        .find(|w| w.wall_type == config.wall_type)
        .expect("Wall type not found in configuration");

    let layer_count = if config.wall_type == crate::types::WallVariant::Single { "1 Layer" } else { "2 Layers" };
    println!("Selected Wall Type: {} - {}\n", selected_wall.name, layer_count);

    // Calculate for all brick types
    let mut results = Vec::new();

    for brick in &bricks_config.bricks {
        if config.should_print_steps() {
            println!("\n--- Calculating for {} ---", brick.name);
        }

        // Calculate brick metrics
        let effective_brick_price = BrickCalculations::effective_brick_price_iqd(brick);
        let brick_material_cost = BrickCalculations::material_cost_per_m3_iqd(brick, selected_wall);
        let brick_total_cost = BrickCalculations::total_cost_per_m3_iqd(brick, selected_wall);

        let mortar_volume = WallMaterialsCalculations::mortar_volume_per_m3(brick, selected_wall);
        let mortar_cost = MortarCalculations::material_cost_iqd(mortar, cement, sand, mortar_volume);
        let total_cost = brick_total_cost + mortar_cost;

        if config.should_print_steps() {
            ResultsFormatter::print_calculation_steps(&config, 1, "Effective brick price", effective_brick_price, "IQD/brick");
            ResultsFormatter::print_calculation_steps(&config, 2, "Brick material cost", brick_material_cost, "IQD/m³");
            ResultsFormatter::print_calculation_steps(&config, 3, "Mortar volume", mortar_volume, "m³");
            ResultsFormatter::print_calculation_steps(&config, 4, "Mortar cost", mortar_cost, "IQD");
        }

        // Display wall cost summary table for each brick type
        let layer_label = if config.wall_type == crate::types::WallVariant::Single { "1 Layer" } else { "2 Layers" };
        ResultsFormatter::print_wall_cost_summary(
            &config,
            &brick.name,
            &format!("{} - {}", selected_wall.name, layer_label),
            brick_material_cost,
            brick.workers_price_iqd_per_m3,
            mortar_volume,
            mortar_cost,
            total_cost,
        );

        results.push((brick.name.clone(), effective_brick_price, brick_material_cost, total_cost));
    }

    // Display comparison table
    if config.should_show_table() {
        ResultsFormatter::print_brick_types_table(&config, results);
    }

    println!("\nCalculations complete!");
}
