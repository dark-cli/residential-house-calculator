mod types;
mod config;
mod calculator;
mod calculations;
mod app_config;
mod results_formatter;

use app_config::AppConfig;
use config::{load_bricks_config, load_walls_config, load_mortars_config, load_materials_config, load_slabs_config, load_concrete_mixes_config, load_labor_rates_config, load_beams_config};
use calculations::{BrickCalculations, MortarCalculations, WallMaterialsCalculations, SlabCalculations, SlabChairsCalculations, FormworkCalculations, BeamCalculations};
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

    let concrete_mixes_config = load_concrete_mixes_config(Path::new("data/concrete_mixes.toml"))
        .expect("Failed to load concrete_mixes.toml");

    let labor_rates_config = load_labor_rates_config(Path::new("data/labor_rates.toml"))
        .expect("Failed to load labor_rates.toml");

    let beams_config = load_beams_config(Path::new("data/beams.toml"))
        .expect("Failed to load beams.toml");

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

            // Find and display concrete mix info
            let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
                .find(|m| m.code == slab.concrete_mix_type)
                .unwrap_or(&concrete_mixes_config.concrete_mixes[0]);
            println!("  Concrete Mix: {} - {}", concrete_mix.code, concrete_mix.name);
            println!("  Concrete Price: {} IQD/m³", concrete_mix.price_iqd_per_m3);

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

            // Formwork calculations (example: 100m² slab, 3m height)
            let slab_area = 100.0; // Example area for testing
            let formwork_height_m = 3.0; // Example floor-to-floor height
            let formwork_area = FormworkCalculations::formwork_area_m2(slab_area, slab.thickness_cm, formwork_height_m);

            println!("\n  Formwork/Shuttering (for {}m² slab, {}m height):", slab_area, formwork_height_m);
            println!("    Formwork Area: {:.2} m²", formwork_area);

            if let Some(formwork_labor) = &labor_rates_config.formwork_labor {
                let formwork_labor_cost = FormworkCalculations::formwork_labor_cost_iqd(formwork_area, formwork_labor.cost_iqd_per_m2);
                println!("    Labor Cost: {} IQD/m² × {:.2} m² = {} IQD",
                    formwork_labor.cost_iqd_per_m2 as i32,
                    formwork_area,
                    formwork_labor_cost as i64);
            }

            // Steel labor costs
            if let Some(steel_labor) = &labor_rates_config.steel_labor {
                if !layers.is_empty() {
                    let steel_weight = SlabCalculations::total_steel_weight_tonnes(slab, slab_area);
                    let steel_labor_cost = steel_weight * steel_labor.cost_iqd_per_tonne;
                    println!("\n  Steel Labor (Reinforcement Placement):");
                    println!("    Steel Weight: {:.2} tonnes", steel_weight);
                    println!("    Labor Cost: {} IQD/tonne × {:.2} tonnes = {} IQD",
                        steel_labor.cost_iqd_per_tonne as i32,
                        steel_weight,
                        steel_labor_cost as i64);
                }
            }
        }
    }

    // ===== BEAM CALCULATIONS =====
    if !beams_config.beams.is_empty() {
        println!("\n\n{:=^80}", " REINFORCED CONCRETE BEAM CALCULATIONS ");

        for beam in &beams_config.beams {
            println!("\n{:─^80}", format!(" {} ({}) ", beam.name, beam.code));

            // Beam section info
            println!("  Section: {}mm × {}mm (Width × Height)", beam.width_mm as i32, beam.height_mm as i32);

            // Get reinforcement breakdown per meter
            let (main_weight, stirrup_weight, stirrups_count, total_weight) = BeamCalculations::reinforcement_breakdown_per_meter(beam);

            println!("\n  Reinforcement per 1 meter:");
            println!("    Main Bars: {} bars of {}mm diameter = {:.4} tonnes",
                beam.main_reinforcement.number_of_bars as i32,
                beam.main_reinforcement.bar_diameter_mm as i32,
                main_weight);

            println!("\n    Stirrups: {}mm diameter @ {}mm spacing",
                beam.stirrup_reinforcement.bar_diameter_mm as i32,
                beam.stirrup_reinforcement.spacing_mm as i32);
            println!("      Perimeter: {:.2}m", BeamCalculations::stirrup_perimeter_m(beam.width_mm, beam.height_mm));
            println!("      Stirrups per meter: {:.1} pieces", stirrups_count);
            println!("      Total stirrup weight: {:.4} tonnes", stirrup_weight);

            println!("\n    Total Steel per 1m: {:.4} tonnes", total_weight);

            // Steel labor cost
            if let Some(steel_labor) = &labor_rates_config.steel_labor {
                let steel_labor_cost = total_weight * steel_labor.cost_iqd_per_tonne;
                println!("    Steel Labor (per meter): {} IQD/tonne × {:.4} tonnes = {} IQD",
                    steel_labor.cost_iqd_per_tonne as i32,
                    total_weight,
                    steel_labor_cost as i64);
            }
        }
    }

    println!("\n\nCalculations complete!");
}
