mod types;
mod config;
mod calculator;
mod calculations;
mod app_config;
mod results_formatter;

use app_config::AppConfig;
use config::{load_slabs_config, load_concrete_mixes_config, load_labor_rates_config, load_beams_config, load_stairs_config, load_house_config};
use calculations::{SlabCalculations, BeamCalculations, StairsCalculations};
use std::path::Path;

#[derive(Debug, Clone)]
struct CalculatedElement {
    tag: String,
    element_type: String,
    quantity: f64,
    unit: String,
    total_cost_iqd: f64,
}

fn calculate_perimeter_from_area(area_m2: f64) -> f64 {
    // For 2:1 aspect ratio: perimeter = 6 * sqrt(area/2)
    6.0 * (area_m2 / 2.0).sqrt()
}

fn main() {
    println!("House Calculator - Tender Document Generator\n");

    let config = AppConfig::new();

    // Load configuration files
    println!("Loading configuration files...\n");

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

    let mut calculated_elements = Vec::new();

    // ===== PROCESS SLABS =====
    for slab_element in &house_config.house.elements.slabs {
        // Find template
        let slab_template = slabs_config.slabs.iter()
            .find(|s| s.tag == slab_element.template_ref)
            .expect(&format!("Slab template '{}' not found", slab_element.template_ref));

        // Determine area
        let slab_area = if let Some(floor_idx) = slab_element.floor_index {
            house_config.house.floors
                .get(floor_idx)
                .map(|f| f.area_m2)
                .unwrap_or_else(|| {
                    eprintln!("⚠ Floor index {} not found for slab '{}', using 100m²", floor_idx, slab_element.tag);
                    100.0
                })
        } else {
            100.0 // Fallback
        };

        // Calculate costs
        let concrete_volume = (slab_area / 1000.0) * slab_template.thickness_cm;
        let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
            .find(|m| m.code == slab_template.concrete_mix_type)
            .expect(&format!("Concrete mix '{}' not found", slab_template.concrete_mix_type));

        let concrete_cost = concrete_volume * concrete_mix.price_iqd_per_m3;

        // Steel reinforcement
        let steel_weight = SlabCalculations::total_steel_weight_tonnes(slab_template, slab_area);
        let steel_cost = if let Some(steel_labor) = &labor_rates_config.steel_labor {
            steel_weight * steel_labor.cost_iqd_per_tonne
        } else {
            0.0
        };

        // Formwork
        let formwork_area = slab_area + (slab_template.thickness_cm / 100.0) * 3.0;
        let formwork_cost = if let Some(formwork_labor) = &labor_rates_config.formwork_labor {
            formwork_area * formwork_labor.cost_iqd_per_m2
        } else {
            0.0
        };

        let total_cost = concrete_cost + steel_cost + formwork_cost;

        calculated_elements.push(CalculatedElement {
            tag: slab_element.tag.clone(),
            element_type: "Slab".to_string(),
            quantity: slab_area,
            unit: "m²".to_string(),
            total_cost_iqd: total_cost,
        });
    }

    // ===== PROCESS BEAMS =====
    for beam_element in &house_config.house.elements.beams {
        // Find template
        let beam_template = beams_config.beams.iter()
            .find(|b| b.code == beam_element.template_ref)
            .expect(&format!("Beam template '{}' not found", beam_element.template_ref));

        // Determine length
        let beam_length = if let Some(length) = beam_element.length_m {
            length
        } else if let Some(floor_idx) = beam_element.floor_index {
            house_config.house.floors
                .get(floor_idx)
                .and_then(|f| f.wall_length_m)
                .unwrap_or_else(|| {
                    // Calculate from area
                    house_config.house.floors
                        .get(floor_idx)
                        .map(|f| calculate_perimeter_from_area(f.area_m2))
                        .unwrap_or(100.0)
                })
        } else {
            100.0 // Fallback
        };

        // Calculate costs
        let (top_weight, bottom_weight, foundation_weight) =
            if let (Some(top_count), Some(top_dia), Some(bottom_count), Some(bottom_dia)) =
                (beam_template.top_bars_count, beam_template.top_bar_diameter_mm,
                 beam_template.bottom_bars_count, beam_template.bottom_bar_diameter_mm) {
                BeamCalculations::foundation_main_reinforcement_tonnes(top_count, top_dia, bottom_count, bottom_dia)
            } else {
                (0.0, 0.0, 0.0)
            };

        let total_foundation_steel = foundation_weight * beam_length;

        let shrinkage_weight = beam_template.shrinkage_reinforcement
            .as_ref()
            .map(|s| BeamCalculations::shrinkage_reinforcement_weight_tonnes(s.bar_diameter_mm, s.number_of_bars) * beam_length)
            .unwrap_or(0.0);

        let total_steel = total_foundation_steel + shrinkage_weight;
        let steel_cost = if let Some(steel_labor) = &labor_rates_config.steel_labor {
            total_steel * steel_labor.cost_iqd_per_tonne
        } else {
            0.0
        };

        let total_cost = steel_cost; // Simplified - add formwork if needed

        calculated_elements.push(CalculatedElement {
            tag: beam_element.tag.clone(),
            element_type: "Beam".to_string(),
            quantity: beam_length,
            unit: "m".to_string(),
            total_cost_iqd: total_cost,
        });
    }

    // ===== PROCESS STAIRS =====
    for stairs_element in &house_config.house.elements.stairs {
        // Find template
        let stairs_template = stairs_config.stairs.iter()
            .find(|s| s.code == stairs_element.template_ref)
            .expect(&format!("Stairs template '{}' not found", stairs_element.template_ref));

        // Calculate concrete volume
        let flight_length_m = StairsCalculations::flight_length_m(
            stairs_template.number_of_steps,
            stairs_template.tread_depth_cm,
        );
        let total_rise_m = StairsCalculations::total_rise_m(
            stairs_template.number_of_steps,
            stairs_template.riser_height_cm,
        );
        let inclined_length_m = StairsCalculations::inclined_slab_length_m(flight_length_m, total_rise_m);

        let concrete_volume = StairsCalculations::concrete_volume_m3(
            inclined_length_m,
            stairs_template.flight_width_cm / 100.0,
            stairs_template.slab_thickness_cm,
            stairs_template.tread_depth_cm,
            stairs_template.riser_height_cm,
            stairs_template.number_of_steps,
        );

        let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
            .find(|m| m.code == stairs_template.concrete_mix_type)
            .expect(&format!("Concrete mix '{}' not found", stairs_template.concrete_mix_type));

        let concrete_cost = concrete_volume * concrete_mix.price_iqd_per_m3;

        // Steel reinforcement
        let main_steel_weight = (stairs_template.main_reinforcement.bar_diameter_mm.powi(2) / 162.0) *
            (stairs_template.number_of_steps / 100.0);
        let transverse_steel_weight = (stairs_template.transverse_reinforcement.bar_diameter_mm.powi(2) / 162.0) *
            (stairs_template.number_of_steps / 100.0);
        let total_steel = main_steel_weight + transverse_steel_weight;

        let steel_cost = if let Some(steel_labor) = &labor_rates_config.steel_labor {
            total_steel * steel_labor.cost_iqd_per_tonne
        } else {
            0.0
        };

        let formwork_cost = stairs_template.formwork_cost_iqd;

        let total_cost = concrete_cost + steel_cost + formwork_cost;

        calculated_elements.push(CalculatedElement {
            tag: stairs_element.tag.clone(),
            element_type: "Stairs".to_string(),
            quantity: 1.0,
            unit: "Flight".to_string(),
            total_cost_iqd: total_cost,
        });
    }

    // ===== PROCESS WALLS =====
    for wall_element in &house_config.house.elements.walls {
        // Determine wall length based on type
        let wall_length = if let Some(length) = wall_element.wall_length_m {
            length
        } else if wall_element.wall_type == "floor_walls" {
            if let Some(floor_idx) = wall_element.floor_index {
                house_config.house.floors
                    .get(floor_idx)
                    .and_then(|f| f.wall_length_m)
                    .unwrap_or_else(|| {
                        house_config.house.floors
                            .get(floor_idx)
                            .map(|f| calculate_perimeter_from_area(f.area_m2))
                            .unwrap_or(100.0)
                    })
            } else {
                100.0
            }
        } else if wall_element.wall_type == "garden_wall" && wall_element.wall_length_m.is_none() {
            // 30% of ground floor perimeter
            let ground_floor = house_config.house.floors.first().unwrap();
            calculate_perimeter_from_area(ground_floor.area_m2) * 0.3
        } else if wall_element.wall_type == "foundation_wall" {
            if let Some(floor_idx) = wall_element.floor_index {
                house_config.house.floors
                    .get(floor_idx)
                    .map(|f| {
                        f.wall_length_m.unwrap_or_else(|| calculate_perimeter_from_area(f.area_m2))
                    })
                    .unwrap_or(100.0)
            } else {
                100.0
            }
        } else {
            wall_element.wall_length_m.unwrap_or(100.0)
        };

        // For now, wall cost is simplified (would need brick config)
        let wall_volume = wall_length * wall_element.wall_height_m * 0.25; // Assuming 25cm thickness
        let estimated_cost = wall_volume * 130000.0; // Rough estimate per m³

        calculated_elements.push(CalculatedElement {
            tag: wall_element.tag.clone(),
            element_type: format!("Wall ({})", wall_element.wall_type),
            quantity: wall_length,
            unit: "m".to_string(),
            total_cost_iqd: estimated_cost,
        });
    }

    // ===== DISPLAY SUMMARY TABLE =====
    println!("\n{:=^120}", " PROJECT SUMMARY ");
    println!("{:<20} {:<20} {:<15} {:<15} {:<20}", "Element", "Type", "Quantity", "Unit", "Total Cost (IQD)");
    println!("{}", "─".repeat(120));

    let mut grand_total = 0.0;
    for element in &calculated_elements {
        println!("{:<20} {:<20} {:<15.2} {:<15} {:>20}",
            element.tag, element.element_type, element.quantity, element.unit,
            format!("{:.0}", element.total_cost_iqd));
        grand_total += element.total_cost_iqd;
    }

    println!("{}", "─".repeat(120));
    println!("{:<20} {:<20} {:<15} {:<15} {:>20}", "", "GRAND TOTAL", "", "", format!("{:.0}", grand_total));
    println!();
}
