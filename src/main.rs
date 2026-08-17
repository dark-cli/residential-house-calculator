mod types;
mod config;
mod calculator;
mod calculations;
mod app_config;
mod results_formatter;

use app_config::AppConfig;
use config::{load_bricks_config, load_walls_config, load_mortars_config, load_materials_config, load_slabs_config};
use calculations::{BrickCalculations, MortarCalculations, WallMaterialsCalculations, SlabCalculations, SlabChairsCalculations};
use results_formatter::ResultsFormatter;
use std::path::Path;

fn main() {
    println!("House Calculator - Tender Document Generator\n");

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

    let slabs_config = load_slabs_config(Path::new("data/slabs.toml"))
        .expect("Failed to load slabs.toml");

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

    // ===== SLAB CALCULATIONS =====
    if !slabs_config.slabs.is_empty() {
        println!("\n\n{:=^80}", " REINFORCED CONCRETE SLAB CALCULATIONS ");

        for slab in &slabs_config.slabs {
            println!("\n{:─^80}", format!(" {} ({}) ", slab.name, slab.tag));

            // Slab basic info
            println!("  Thickness: {}cm", slab.thickness_cm);

            // Get layers and calculate reinforcement steel
            let layers = slab.get_layers();
            if !layers.is_empty() {
                let slab_area = 100.0; // Example: 100 m² for testing
                let steel_weight = SlabCalculations::total_steel_weight_tonnes(slab, slab_area);
                let breakdown = SlabCalculations::steel_breakdown(slab, slab_area);

                println!("  Number of layers: {}", layers.len());
                println!("  \n  Reinforcement Steel (for {}m² slab):", slab_area);

                for (layer_idx, direction, diameter, spacing, bars, weight) in breakdown {
                    println!("    Layer {} - {} Direction: {}mm diameter @ {}cm spacing = {:.1} bars/m, {:.3} tonnes",
                        layer_idx + 1, direction, diameter as i32, spacing as i32, bars, weight);
                }
                println!("  Total Steel: {:.2} tonnes", steel_weight);
            }

            // Calculate chairs if configured
            if let Some((concrete_qty, concrete_weight, spacer_qty, spacer_weight, total_weight, weight_per_m2)) =
                SlabChairsCalculations::calculate_complete_chair_system(slab, 100.0)
            {
                println!("\n  Support System (Chairs) for 100m²:");
                println!("    Concrete Chairs (Bottom Support):");
                println!("      Quantity: {} pieces @ {}mm height, {}kg each",
                    concrete_qty as i32, slab.concrete_chairs.as_ref().unwrap().height_mm as i32,
                    slab.concrete_chairs.as_ref().unwrap().weight_per_chair_kg);
                println!("      Total Weight: {:.0} kg", concrete_weight);

                println!("\n    Spacer Chairs (Layer Separator):");
                if let Some(spacer_config) = &slab.spacer_chairs {
                    println!("      {} - {}", spacer_qty as i32, spacer_config.bend_height_mm as i32);
                    println!("      Quantity: {} pieces ({}mm rod, {}m length)",
                        spacer_qty as i32, spacer_config.rod_diameter_mm as i32, spacer_config.rod_length_m);
                    println!("      Total Weight: {:.1} kg", spacer_weight);
                }

                println!("\n    Total Support System: {:.0} kg ({:.2} kg/m²)", total_weight, weight_per_m2);
            }
        }
    }

    println!("\n\nCalculations complete!");
}
