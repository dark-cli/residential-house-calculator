mod types;
mod config;
mod calculator;
mod calculations;
mod app_config;
mod results_formatter;

use app_config::AppConfig;
use config::{load_bricks_config, load_walls_config, load_mortars_config, load_materials_config, load_slabs_config, load_concrete_mixes_config, load_labor_rates_config, load_beams_config, load_stairs_config, load_house_config};
use calculations::{BrickCalculations, MortarCalculations, WallMaterialsCalculations, SlabCalculations, SlabChairsCalculations, FormworkCalculations, BeamCalculations, StairsCalculations};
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

    let stairs_config = load_stairs_config(Path::new("data/stairs.toml"))
        .expect("Failed to load stairs.toml");

    let house_config = load_house_config(Path::new("data/house.toml"))
        .expect("Failed to load house.toml");

    // Get ground floor wall length for default foundation beam length
    let ground_floor_wall_length = house_config.house.floors.first()
        .and_then(|floor| floor.wall_length_m)
        .unwrap_or(60.0); // Fallback to 60m if not set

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

            // Determine slab area - use configured area or default to linked floor area
            let slab_area = if let Some(area) = slab.area_m2 {
                println!("  Area: {:.1}m² (manual override)", area);
                area
            } else {
                // Get floor index from slab config, or default based on slab type/order
                let floor_idx = slab.floor_index.unwrap_or_else(|| {
                    // Default: raft uses floor 0 (ground), others use their order
                    if slab.slab_type.as_deref() == Some("raft") { 0 } else { 0 }
                });

                let floor_area = house_config.house.floors
                    .get(floor_idx)
                    .map(|f| f.area_m2)
                    .unwrap_or(100.0);

                if slab.floor_index.is_some() {
                    println!("  Area: {:.1}m² (Floor {})", floor_area, floor_idx);
                } else {
                    println!("  ⚠ Area: {:.1}m² (using floor {} area - no manual override set)", floor_area, floor_idx);
                }
                floor_area
            };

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
                SlabChairsCalculations::calculate_complete_chair_system(slab, slab_area)
            {
                println!("\n  Support System (Chairs) for {:.1}m²:", slab_area);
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

            // Formwork calculations
            let formwork_height_m = 3.0; // Example floor-to-floor height
            let formwork_area = FormworkCalculations::formwork_area_m2(slab_area, slab.thickness_cm, formwork_height_m);

            println!("\n  Formwork/Shuttering (for {:.1}m² slab, {}m height):", slab_area, formwork_height_m);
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

            // Beam type/use case
            if let Some(beam_use) = &beam.beam_use {
                println!("  Type: {}", beam_use);
            }

            // For foundation beams, show which length is being used
            if beam.beam_use.as_deref() == Some("strip_foundation") {
                let using_length = beam.foundation_length_m.unwrap_or(ground_floor_wall_length);
                if beam.foundation_length_m.is_none() {
                    println!("  ⚠ Length: {:.1}m (using ground floor wall length - no manual override set)", using_length);
                } else {
                    println!("  Length: {:.1}m (manual override)", using_length);
                }
            }

            // Beam section info
            println!("  Section: {}mm × {}mm (Width × Height)", beam.width_mm as i32, beam.height_mm as i32);
            if let Some(total_depth) = beam.total_depth_mm {
                println!("  Total Depth: {}mm", total_depth as i32);
            }

            // Get reinforcement breakdown per meter
            let (main_weight, stirrup_weight, stirrups_count, _total_weight) = BeamCalculations::reinforcement_breakdown_per_meter(beam);

            println!("\n  Reinforcement per 1 meter:");

            // Determine if this is a foundation beam with top/bottom bars
            let mut total_main_weight = main_weight;
            let _is_foundation = if let Some(top_count) = beam.top_bars_count {
                if let (Some(top_dia), Some(bottom_count), Some(bottom_dia)) =
                    (beam.top_bar_diameter_mm, beam.bottom_bars_count, beam.bottom_bar_diameter_mm) {
                    let (top_w, bottom_w, total_main) = BeamCalculations::foundation_main_reinforcement_tonnes(
                        top_count, top_dia, bottom_count, bottom_dia
                    );
                    total_main_weight = total_main;
                    println!("    Top Bars: {} bars of {}mm diameter = {:.4} tonnes",
                        top_count as i32, top_dia as i32, top_w);
                    println!("    Bottom Bars: {} bars of {}mm diameter = {:.4} tonnes",
                        bottom_count as i32, bottom_dia as i32, bottom_w);
                    true
                } else {
                    println!("    Main Bars: {} bars of {}mm diameter = {:.4} tonnes",
                        beam.main_reinforcement.number_of_bars as i32,
                        beam.main_reinforcement.bar_diameter_mm as i32,
                        main_weight);
                    false
                }
            } else {
                println!("    Main Bars: {} bars of {}mm diameter = {:.4} tonnes",
                    beam.main_reinforcement.number_of_bars as i32,
                    beam.main_reinforcement.bar_diameter_mm as i32,
                    main_weight);
                false
            };

            println!("\n    Stirrups: {}mm diameter @ {}mm spacing",
                beam.stirrup_reinforcement.bar_diameter_mm as i32,
                beam.stirrup_reinforcement.spacing_mm as i32);
            println!("      Perimeter: {:.2}m", BeamCalculations::stirrup_perimeter_m(beam.width_mm, beam.height_mm));
            println!("      Stirrups per meter: {:.1} pieces", stirrups_count);
            println!("      Total stirrup weight: {:.4} tonnes", stirrup_weight);

            // Shrinkage reinforcement (if present)
            if let Some(shrinkage) = &beam.shrinkage_reinforcement {
                let shrinkage_weight = BeamCalculations::shrinkage_reinforcement_weight_tonnes(
                    shrinkage.bar_diameter_mm,
                    shrinkage.number_of_bars,
                );
                println!("\n    Shrinkage Reinforcement: {} bars of {}mm diameter = {:.4} tonnes",
                    shrinkage.number_of_bars as i32,
                    shrinkage.bar_diameter_mm as i32,
                    shrinkage_weight);
            }

            let total_with_shrinkage = if let Some(shrinkage) = &beam.shrinkage_reinforcement {
                let shrinkage_weight = BeamCalculations::shrinkage_reinforcement_weight_tonnes(
                    shrinkage.bar_diameter_mm,
                    shrinkage.number_of_bars,
                );
                total_main_weight + stirrup_weight + shrinkage_weight
            } else {
                total_main_weight + stirrup_weight
            };

            println!("\n    Total Steel per 1m: {:.4} tonnes", total_with_shrinkage);

            // Steel labor cost
            if let Some(steel_labor) = &labor_rates_config.steel_labor {
                let steel_labor_cost = total_with_shrinkage * steel_labor.cost_iqd_per_tonne;
                println!("    Steel Labor (per meter): {} IQD/tonne × {:.4} tonnes = {} IQD",
                    steel_labor.cost_iqd_per_tonne as i32,
                    total_with_shrinkage,
                    steel_labor_cost as i64);
            }
        }
    }

    // ===== STAIRS CALCULATIONS =====
    if !stairs_config.stairs.is_empty() {
        println!("\n\n{:=^80}", " REINFORCED CONCRETE STAIRS CALCULATIONS ");

        for stairs in &stairs_config.stairs {
            println!("\n{:─^80}", format!(" {} ({}) ", stairs.name, stairs.code));

            // Get the concrete mix
            let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
                .find(|m| m.code == stairs.concrete_mix_type)
                .unwrap_or(&concrete_mixes_config.concrete_mixes[0]);

            // Calculate stairs
            let (concrete_vol, main_bars, main_weight, trans_bars, trans_weight, total_steel) =
                StairsCalculations::complete_stairs_calculation(stairs);

            // Calculate derived dimensions
            let flight_length = StairsCalculations::flight_length_m(stairs.number_of_steps, stairs.tread_depth_cm);
            let total_rise = StairsCalculations::total_rise_m(stairs.number_of_steps, stairs.riser_height_cm);
            let inclined_length = StairsCalculations::inclined_slab_length_m(flight_length, total_rise);

            // Display info
            println!("  Dimensions:");
            println!("    Tread depth: {}cm, Riser height: {}cm", stairs.tread_depth_cm as i32, stairs.riser_height_cm as i32);
            println!("    Number of steps: {}", stairs.number_of_steps as i32);
            println!("    Flight width: {}cm", stairs.flight_width_cm as i32);
            println!("    Slab thickness: {}cm", stairs.slab_thickness_cm as i32);

            println!("\n  Calculated:");
            println!("    Horizontal length: {:.2}m", flight_length);
            println!("    Vertical rise: {:.2}m", total_rise);
            println!("    Inclined slab length: {:.2}m", inclined_length);

            println!("\n  Concrete Mix: {} - {}", concrete_mix.code, concrete_mix.name);
            println!("  Concrete Volume: {:.2} m³", concrete_vol);
            println!("  Concrete Cost: {:.2} m³ × {} IQD/m³ = {} IQD",
                concrete_vol, concrete_mix.price_iqd_per_m3 as i32,
                (concrete_vol * concrete_mix.price_iqd_per_m3) as i64);

            println!("\n  Formwork Cost (Fixed): {} IQD", stairs.formwork_cost_iqd as i64);

            println!("\n  Reinforcement Steel:");
            println!("    Main bars (along slope): {} bars × {}mm = {:.4} tonnes",
                main_bars as i32, stairs.main_reinforcement.bar_diameter_mm as i32, main_weight);
            println!("    Transverse bars (cross): {} bars × {}mm = {:.4} tonnes",
                trans_bars as i32, stairs.transverse_reinforcement.bar_diameter_mm as i32, trans_weight);
            println!("    Total Steel: {:.4} tonnes", total_steel);

            // Steel labor cost
            if let Some(steel_labor) = &labor_rates_config.steel_labor {
                let steel_labor_cost = total_steel * steel_labor.cost_iqd_per_tonne;
                println!("    Steel Labor: {} IQD/tonne × {:.4} tonnes = {} IQD",
                    steel_labor.cost_iqd_per_tonne as i32, total_steel, steel_labor_cost as i64);
            }
        }
    }

    println!("\n\nCalculations complete!");
}
