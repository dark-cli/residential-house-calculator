mod types;
mod config;
mod calculator;
mod calculations;
mod app_config;
mod results_formatter;
mod markdown_formatter;

use app_config::AppConfig;
use config::{load_slabs_config, load_concrete_mixes_config, load_labor_rates_config, load_beams_config, load_stairs_config, load_house_config, load_bricks_config, load_walls_config, load_mortars_config, load_materials_config, load_fixed_costs_config, load_brick_prices_config, load_constants_config};
use calculations::{SlabCalculations, BeamCalculations, StairsCalculations, BrickCalculations, WallMaterialsCalculations, MortarCalculations};
use std::path::Path;

#[derive(Debug, Clone)]
struct CalculatedElement {
    tag: String,
    element_type: String,
    quantity: f64,
    unit: String,
    total_cost_iqd: f64,
    phase: Option<String>,
}

#[derive(Debug, Clone)]
enum ProjectElement {
    Slab(types::SlabElement),
    Beam(types::BeamElement),
    Stairs(types::StairsElement),
    Wall(types::WallElement),
}

fn calculate_perimeter_from_area(area_m2: f64) -> f64 {
    // For 2:1 aspect ratio rectangle: P = 6√(A/2)
    // Single perimeter around building footprint
    6.0 * (area_m2 / 2.0).sqrt()
}

fn get_floor_wall_length(floor: &types::FloorConfig) -> f64 {
    // Floor wall length = 2 × Perimeter (for estimation mode)
    // Or use exact perimeter_m if set (for plans mode)
    if let Some(exact_length) = floor.perimeter_m {
        exact_length
    } else {
        // Estimation: 2 × perimeter
        2.0 * calculate_perimeter_from_area(floor.area_m2)
    }
}

fn get_strip_foundation_length(floor: &types::FloorConfig) -> f64 {
    // Strip foundation length = Floor wall length (2P) + extras for bending and lap
    // Defaults to ground floor wall length unless explicitly set
    // Corner bends: 4 corners × 1.0m = 4.0m
    // Lap/anchorage: 2.0m
    if let Some(exact_length) = floor.perimeter_m {
        exact_length
    } else {
        // Estimation: floor wall length (2P) + extras for corners and lap
        let floor_wall_length = get_floor_wall_length(floor);
        let corner_bends = 4.0 * 1.0;  // 4 corners × 1.0m each
        let lap_overlap = 2.0;         // Lap/anchorage overlap
        floor_wall_length + corner_bends + lap_overlap
    }
}

fn format_number_with_spaces(num: f64) -> String {
    let formatted = format!("{:.0}", num);
    let mut result = String::new();
    let mut count = 0;

    for ch in formatted.chars().rev() {
        if count > 0 && count % 3 == 0 {
            result.insert(0, ' ');
        }
        result.insert(0, ch);
        count += 1;
    }

    result
}

fn main() {
    println!("House Calculator - Tender Document Generator\n");

    let config = AppConfig::new();

    // Load configuration files
    println!("Loading configuration files...\n");

    let bricks_config = load_bricks_config(Path::new("data/materials/bricks.toml"))
        .expect("Failed to load bricks.toml");

    let brick_prices_config = load_brick_prices_config(Path::new("data/pricing/prices.toml"))
        .expect("Failed to load prices.toml");

    let _constants_config = load_constants_config(Path::new("data/calculations/constants.toml"))
        .expect("Failed to load constants.toml");

    let walls_config = load_walls_config(Path::new("data/components/walls.toml"))
        .expect("Failed to load walls.toml");

    let mortars_config = load_mortars_config(Path::new("data/materials/mortars.toml"))
        .expect("Failed to load mortars.toml");

    let materials_config = load_materials_config(Path::new("data/materials/materials.toml"))
        .expect("Failed to load materials.toml");

    let slabs_config = load_slabs_config(Path::new("data/components/slabs.toml"))
        .expect("Failed to load slabs.toml");

    let concrete_mixes_config = load_concrete_mixes_config(Path::new("data/materials/concrete_mixes.toml"))
        .expect("Failed to load concrete_mixes.toml");

    let labor_rates_config = load_labor_rates_config(Path::new("data/pricing/labor_rates.toml"))
        .expect("Failed to load labor_rates.toml");

    let beams_config = load_beams_config(Path::new("data/components/beams.toml"))
        .expect("Failed to load beams.toml");

    let stairs_config = load_stairs_config(Path::new("data/components/stairs.toml"))
        .expect("Failed to load stairs.toml");

    let fixed_costs_config = load_fixed_costs_config(Path::new("data/pricing/fixed_costs.toml"))
        .expect("Failed to load fixed_costs.toml");

    let house_config = load_house_config(Path::new("data/project/house.toml"))
        .expect("Failed to load house.toml");

    // Display project information
    if !config.no_logs {
        println!("\n================================================================================");
        println!("# PROJECT INFORMATION");
        println!("================================================================================");
        println!("\n**Project Name:** {}", house_config.house.description);
        println!("**Total Ground Area:** {:.1} m²", house_config.house.total_ground_area_m2);
        println!("**Number of Floors:** {}", house_config.house.floors.len());
        println!("\n**Floors:**");
        for (idx, floor) in house_config.house.floors.iter().enumerate() {
            println!("  {}. {} ({:.1} m²) - Height: {:.2}m",
                idx + 1, floor.name, floor.area_m2, floor.masonry_height_m);
        }
        println!("\n**Elements to Calculate:**");
        println!("  - Slabs: {}", house_config.house.elements.slabs.len());
        println!("  - Beams: {}", house_config.house.elements.beams.len());
        println!("  - Stairs: {}", house_config.house.elements.stairs.len());
        println!("  - Walls: {}", house_config.house.elements.walls.len());
        println!("\n================================================================================\n");
    }

    // Merge brick pricing data with brick properties
    let mut bricks = bricks_config.bricks;
    let brick_prices = brick_prices_config.brick.unwrap_or_default();

    for brick in &mut bricks {
        if let Some(price) = brick_prices.get(&brick.tag) {
            brick.price_iqd = price.unit_price_iqd;
            brick.bricks_per_unit = price.bricks_per_unit;
            // damage_percentage is now loaded directly from bricks.toml
            brick.workers_price_iqd_per_m3 = price.worker_cost_iqd_per_m3;
        }
    }

    let mut calculated_elements = Vec::new();

    // ===== COLLECT ALL ELEMENTS WITH THEIR ORDER =====
    let mut ordered_elements: Vec<(usize, ProjectElement)> = Vec::new();

    // Collect slabs
    for slab_element in &house_config.house.elements.slabs {
        let order = slab_element.order.unwrap_or(999);
        ordered_elements.push((order, ProjectElement::Slab(slab_element.clone())));
    }

    // Collect beams
    for beam_element in &house_config.house.elements.beams {
        let order = beam_element.order.unwrap_or(999);
        ordered_elements.push((order, ProjectElement::Beam(beam_element.clone())));
    }

    // Collect stairs
    for stairs_element in &house_config.house.elements.stairs {
        let order = stairs_element.order.unwrap_or(999);
        ordered_elements.push((order, ProjectElement::Stairs(stairs_element.clone())));
    }

    // Collect walls
    for wall_element in &house_config.house.elements.walls {
        let order = wall_element.order.unwrap_or(999);
        ordered_elements.push((order, ProjectElement::Wall(wall_element.clone())));
    }

    // Sort by order
    ordered_elements.sort_by_key(|(order, _)| *order);

    // Keep a copy for detailed calculations later
    let ordered_elements_for_details = ordered_elements.clone();

    // ===== PROCESS ELEMENTS IN ORDER =====
    // Load shared configs for walls (needed by all wall processing)
    let default_mortar = mortars_config.mortars.first()
        .expect("No mortar types found in configuration");
    let cement = materials_config.cement().first()
        .expect("No cement types found in materials");
    let sand = materials_config.sand().first()
        .expect("No sand types found in materials");
    let selected_wall = walls_config.walls.iter()
        .find(|w| w.wall_type == config.wall_type)
        .expect("Wall type not found in configuration");

    for (_order, element) in ordered_elements {
        match element {
            ProjectElement::Slab(slab_element) => {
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
                let concrete_volume = slab_area * (slab_template.thickness_cm / 100.0);
                let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
                    .find(|m| m.code == slab_template.concrete_mix_type)
                    .expect(&format!("Concrete mix '{}' not found", slab_template.concrete_mix_type));

                let concrete_cost = concrete_volume * concrete_mix.price_iqd_per_m3;

                // Steel reinforcement
                let steel_weight = SlabCalculations::total_steel_weight_tonnes(slab_template, slab_area);
                let steel_material = materials_config.steel().first()
                    .expect("No steel types found in materials");
                let steel_material_cost = steel_material.price_iqd;
                let steel_labor_cost = labor_rates_config.get_steel_labor_cost();
                let steel_total_per_tonne = steel_material_cost + steel_labor_cost;
                let steel_cost = steel_weight * steel_total_per_tonne;

                // Formwork
                let formwork_area = if slab_template.is_raft() {
                    // Raft foundation: formwork on sides only (perimeter × thickness)
                    if let Some(floor_idx) = slab_element.floor_index {
                        let perimeter = house_config.house.floors
                            .get(floor_idx)
                            .map(|f| get_floor_wall_length(f))
                            .unwrap_or(100.0);
                        perimeter * (slab_template.thickness_cm / 100.0)
                    } else {
                        0.0
                    }
                } else {
                    // Regular slab: full area formwork
                    slab_area + (slab_template.thickness_cm / 100.0) * 3.0
                };
                let formwork_cost = formwork_area * labor_rates_config.get_formwork_labor_cost();

                let total_cost = concrete_cost + steel_cost + formwork_cost;

                calculated_elements.push(CalculatedElement {
                    tag: slab_element.tag.clone(),
                    element_type: "Slab".to_string(),
                    quantity: concrete_volume,
                    unit: "m³".to_string(),
                    total_cost_iqd: total_cost,
                    phase: slab_element.phase.clone(),
                });
            }

            ProjectElement::Beam(beam_element) => {
                // Find template
                let beam_template = beams_config.beams.iter()
                    .find(|b| b.code == beam_element.template_ref)
                    .expect(&format!("Beam template '{}' not found", beam_element.template_ref));

                // Determine length - REQUIRED (error if missing)
                let beam_length = if let Some(length) = beam_element.length_m {
                    length
                } else if let Some(floor_idx) = beam_element.floor_index {
                    let floor = house_config.house.floors
                        .get(floor_idx)
                        .expect(&format!("Cannot determine length for beam '{}': floor index {} not found", beam_element.tag, floor_idx));

                    if beam_template.is_strip_foundation() {
                        // Strip foundation: perimeter + extras for bending and lap
                        get_strip_foundation_length(floor)
                    } else {
                        // Wall beam: 2 × perimeter
                        get_floor_wall_length(floor)
                    }
                } else {
                    panic!("Beam '{}' ({}) must have either length_m or floor_index specified", beam_element.tag, beam_template.code);
                };

                // Calculate based on beam type
                let (total_steel_tonnes, _cost_breakdown) = if beam_template.is_wall_beam() {
                    // WALL BEAM CALCULATION
                    // Formula: (Main bars weight + Stirrups weight + Shrinkage weight) × Length

                    let main_weight_per_m = BeamCalculations::main_reinforcement_weight_tonnes(
                        beam_template.main_reinforcement.bar_diameter_mm,
                        beam_template.main_reinforcement.number_of_bars
                    );

                    let stirrup_weight_per_m = BeamCalculations::stirrups_per_meter(beam_template.stirrup_reinforcement.spacing_mm)
                        * BeamCalculations::single_stirrup_weight_tonnes(
                            beam_template.stirrup_reinforcement.bar_diameter_mm,
                            BeamCalculations::stirrup_perimeter_m(beam_template.width_mm as f64, beam_template.height_mm as f64)
                        );

                    let shrinkage_weight_per_m = beam_template.shrinkage_reinforcement
                        .as_ref()
                        .map(|s| BeamCalculations::shrinkage_reinforcement_weight_tonnes(s.bar_diameter_mm, s.number_of_bars))
                        .unwrap_or(0.0);

                    let total_per_m = main_weight_per_m + stirrup_weight_per_m + shrinkage_weight_per_m;
                    let total = total_per_m * beam_length;

                    let breakdown = format!(
                        "Main: {:.4}t/m × {}m = {:.4}t | Stirrups: {:.4}t/m | Shrinkage: {:.4}t/m | Total: {:.4}t",
                        main_weight_per_m, beam_length, main_weight_per_m * beam_length, stirrup_weight_per_m, shrinkage_weight_per_m, total
                    );

                    (total, breakdown)
                } else {
                    // STRIP FOUNDATION CALCULATION
                    // Formula: (Top bars weight + Bottom bars weight + Stirrups weight) × Length

                    let top_count = beam_template.top_bars_count
                        .expect(&format!("Beam '{}': top_bars_count required for strip foundation", beam_element.tag));
                    let top_dia = beam_template.top_bar_diameter_mm
                        .expect(&format!("Beam '{}': top_bar_diameter_mm required for strip foundation", beam_element.tag));
                    let bottom_count = beam_template.bottom_bars_count
                        .expect(&format!("Beam '{}': bottom_bars_count required for strip foundation", beam_element.tag));
                    let bottom_dia = beam_template.bottom_bar_diameter_mm
                        .expect(&format!("Beam '{}': bottom_bar_diameter_mm required for strip foundation", beam_element.tag));

                    let (_top_w, _bottom_w, main_per_m) = BeamCalculations::foundation_main_reinforcement_tonnes(top_count, top_dia, bottom_count, bottom_dia);

                    // Add stirrups (secondary reinforcement)
                    let stirrup_weight_per_m = BeamCalculations::stirrups_per_meter(beam_template.stirrup_reinforcement.spacing_mm)
                        * BeamCalculations::single_stirrup_weight_tonnes(
                            beam_template.stirrup_reinforcement.bar_diameter_mm,
                            BeamCalculations::stirrup_perimeter_m(beam_template.width_mm as f64, beam_template.height_mm as f64)
                        );

                    let total_per_m = main_per_m + stirrup_weight_per_m;
                    let total = total_per_m * beam_length;

                    let breakdown = format!(
                        "Top: {}×{}mm, Bottom: {}×{}mm, Stirrups: {}mm@{}mm | Per meter: {:.4}t | Total ({}m): {:.4}t",
                        top_count as i32, top_dia as i32, bottom_count as i32, bottom_dia as i32,
                        beam_template.stirrup_reinforcement.bar_diameter_mm as i32, beam_template.stirrup_reinforcement.spacing_mm as i32,
                        total_per_m, beam_length, total
                    );

                    (total, breakdown)
                };

                // Steel cost (material + labor)
                let steel_material = materials_config.steel().iter()
                    .find(|m| m.tag == beam_template.steel_type)
                    .expect(&format!("Steel type '{}' not found in materials", beam_template.steel_type));

                let steel_material_cost = steel_material.price_iqd;
                let steel_labor_cost = labor_rates_config.get_steel_labor_cost();
                let steel_total_per_tonne = steel_material_cost + steel_labor_cost;
                let steel_cost = total_steel_tonnes * steel_total_per_tonne;

                // Concrete cost
                let concrete_volume_m3 = (beam_template.width_mm as f64 / 1000.0) *
                                          (beam_template.height_mm as f64 / 1000.0) *
                                          beam_length;
                let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
                    .find(|m| m.code == beam_template.concrete_mix_type)
                    .expect(&format!("Concrete mix '{}' not found", beam_template.concrete_mix_type));
                let concrete_cost = concrete_volume_m3 * concrete_mix.price_iqd_per_m3;

                // Formwork cost
                // Wall beam: (2 × height + width) × length (all sides exposed)
                // Strip foundation: 2 × height × length (base on ground, only vertical sides)
                let formwork_area_m2 = if beam_template.is_strip_foundation() {
                    // Foundation: only vertical sides (base is on ground)
                    2.0 * (beam_template.height_mm as f64 / 1000.0) * beam_length
                } else {
                    // Wall beam: all sides exposed
                    (2.0 * (beam_template.height_mm as f64 / 1000.0) +
                     (beam_template.width_mm as f64 / 1000.0)) * beam_length
                };
                let formwork_cost = formwork_area_m2 * labor_rates_config.get_formwork_labor_cost();

                let total_cost = concrete_cost + steel_cost + formwork_cost;

                calculated_elements.push(CalculatedElement {
                    tag: beam_element.tag.clone(),
                    element_type: "Beam".to_string(),
                    quantity: concrete_volume_m3,
                    unit: "m³".to_string(),
                    total_cost_iqd: total_cost,
                    phase: beam_element.phase.clone(),
                });
            }

            ProjectElement::Stairs(stairs_element) => {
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

                let steel_cost = total_steel * labor_rates_config.get_steel_labor_cost();

                let formwork_cost = stairs_template.formwork_cost_iqd;

                let total_cost = concrete_cost + steel_cost + formwork_cost;

                calculated_elements.push(CalculatedElement {
                    tag: stairs_element.tag.clone(),
                    element_type: "Stairs".to_string(),
                    quantity: concrete_volume,
                    unit: "m³".to_string(),
                    total_cost_iqd: total_cost,
                    phase: stairs_element.phase.clone(),
                });
            }

            ProjectElement::Wall(wall_element) => {
                // Find brick type for this wall
                let wall_brick = bricks.iter()
                    .find(|b| b.tag == wall_element.brick_type)
                    .expect(&format!("Brick type '{}' not found for wall '{}'", wall_element.brick_type, wall_element.tag));

                // Determine wall length based on type
                let wall_length = if let Some(length) = wall_element.wall_length_m {
                    length
                } else if wall_element.wall_type == "floor_walls" {
                    // Floor walls use perimeter of their floor
                    if let Some(floor_idx) = wall_element.floor_index {
                        house_config.house.floors
                            .get(floor_idx)
                            .map(|f| get_floor_wall_length(f))
                            .expect(&format!("Wall '{}': floor index {} not found", wall_element.tag, floor_idx))
                    } else {
                        panic!("Wall '{}': floor_walls type requires floor_index", wall_element.tag);
                    }
                } else if wall_element.wall_type == "garden_wall" && wall_element.wall_length_m.is_none() {
                    // 30% of ground floor perimeter
                    let ground_floor = house_config.house.floors.first()
                        .expect("No floors configured");
                    get_floor_wall_length(ground_floor) * 0.3
                } else if wall_element.wall_type == "foundation_wall" {
                    // Foundation uses perimeter of its floor (same as floor walls - stacked)
                    if let Some(floor_idx) = wall_element.floor_index {
                        house_config.house.floors
                            .get(floor_idx)
                            .map(|f| get_floor_wall_length(f))
                            .expect(&format!("Wall '{}': floor index {} not found", wall_element.tag, floor_idx))
                    } else {
                        panic!("Wall '{}': foundation_wall type requires floor_index", wall_element.tag);
                    }
                } else if wall_element.wall_type == "double" && wall_element.floor_index.is_some() {
                    // Double wall (roof or perimeter) uses floor perimeter when floor_index is specified
                    if let Some(floor_idx) = wall_element.floor_index {
                        house_config.house.floors
                            .get(floor_idx)
                            .map(|f| get_floor_wall_length(f))
                            .expect(&format!("Wall '{}': floor index {} not found", wall_element.tag, floor_idx))
                    } else {
                        panic!("Wall '{}': double wall type requires floor_index or explicit wall_length_m", wall_element.tag);
                    }
                } else {
                    wall_element.wall_length_m.unwrap_or_else(|| {
                        panic!("Wall '{}': must have wall_length_m set or have a default type", wall_element.tag);
                    })
                };

                // Calculate wall volume and costs
                let wall_volume_m3 = wall_length * wall_element.masonry_height_m * (selected_wall.thickness_cm.unwrap_or(25.0) / 100.0);

                // Calculate brick cost
                let brick_material_cost = BrickCalculations::material_cost_per_m3_iqd(wall_brick, selected_wall);
                let brick_labor_cost = wall_brick.workers_price_iqd_per_m3;

                // Calculate mortar cost
                let mortar_volume = WallMaterialsCalculations::mortar_volume_per_m3(wall_brick, selected_wall);
                let mortar_cost = MortarCalculations::material_cost_iqd(default_mortar, cement, sand, mortar_volume);

                // Total cost per m³
                let cost_per_m3 = brick_material_cost + brick_labor_cost + mortar_cost;
                let mut total_cost = wall_volume_m3 * cost_per_m3;

                // Add foundation wall extras if this is a foundation wall
                if wall_element.tag == "foundation_wall" {
                    total_cost += fixed_costs_config.get_foundation_wall_cost();
                }

                calculated_elements.push(CalculatedElement {
                    tag: wall_element.tag.clone(),
                    element_type: "Wall".to_string(),
                    quantity: wall_volume_m3,
                    unit: "m³".to_string(),
                    total_cost_iqd: total_cost,
                    phase: wall_element.phase.clone(),
                });
            }
        }
    }

    // ===== DISPLAY DETAILED CALCULATIONS IN CONSTRUCTION ORDER =====
    if !config.no_logs {
        println!("\n# DETAILED CALCULATIONS (Construction Order)\n");
    }

    if !config.no_logs {
        for (_order, element) in &ordered_elements_for_details {
        match element {
            ProjectElement::Beam(beam_element) => {
        let beam_template = beams_config.beams.iter()
            .find(|b| b.code == beam_element.template_ref)
            .unwrap();

        let beam_length = if let Some(length) = beam_element.length_m {
            length
        } else if let Some(floor_idx) = beam_element.floor_index {
            house_config.house.floors
                .get(floor_idx)
                .map(|f| {
                    if beam_template.is_strip_foundation() {
                        get_strip_foundation_length(f)
                    } else {
                        get_floor_wall_length(f)
                    }
                })
                .unwrap_or(0.0)
        } else {
            0.0
        };

        if beam_template.is_wall_beam() {
            let main_weight_per_m = BeamCalculations::main_reinforcement_weight_tonnes(
                beam_template.main_reinforcement.bar_diameter_mm,
                beam_template.main_reinforcement.number_of_bars
            );

            let stirrup_weight_per_m = BeamCalculations::stirrups_per_meter(beam_template.stirrup_reinforcement.spacing_mm)
                * BeamCalculations::single_stirrup_weight_tonnes(
                    beam_template.stirrup_reinforcement.bar_diameter_mm,
                    BeamCalculations::stirrup_perimeter_m(beam_template.width_mm as f64, beam_template.height_mm as f64)
                );

            let shrinkage_weight_per_m = beam_template.shrinkage_reinforcement
                .as_ref()
                .map(|s| BeamCalculations::shrinkage_reinforcement_weight_tonnes(s.bar_diameter_mm, s.number_of_bars))
                .unwrap_or(0.0);

            println!("\n# {} - {}\n", beam_element.tag, beam_template.name);
            println!("  Materials: Concrete ({}), Steel ({})", beam_template.concrete_mix_type, beam_template.steel_type);
            println!("  Dimensions: {}mm × {}mm (Width × Height)", beam_template.width_mm as i32, beam_template.height_mm as i32);
            println!("  Length: {:.2}m\n", beam_length);

            println!("**1. MAIN REINFORCEMENT (Longitudinal bars)**\n");
            println!("     Bars: {} × {}mm diameter", beam_template.main_reinforcement.number_of_bars as i32, beam_template.main_reinforcement.bar_diameter_mm as i32);
            println!("     Formula: (D² / 162) × number_of_bars");
            println!("     Per meter: ({:.1}² / 162) × {} = {:.6} tonnes/m", beam_template.main_reinforcement.bar_diameter_mm, beam_template.main_reinforcement.number_of_bars as i32, main_weight_per_m);
            println!("     Total: {:.6} × {:.2}m = {:.4} tonnes\n", main_weight_per_m, beam_length, main_weight_per_m * beam_length);

            println!("**2. STIRRUPS (Transverse reinforcement)**\n");
            println!("     Diameter: {}mm, Spacing: {}mm", beam_template.stirrup_reinforcement.bar_diameter_mm as i32, beam_template.stirrup_reinforcement.spacing_mm as i32);
            let stirrups_per_m = BeamCalculations::stirrups_per_meter(beam_template.stirrup_reinforcement.spacing_mm);
            let base_perimeter = 2.0 * (beam_template.width_mm as f64 + beam_template.height_mm as f64) / 1000.0;
            let stirrup_perim = BeamCalculations::stirrup_perimeter_m(beam_template.width_mm as f64, beam_template.height_mm as f64);
            println!("     Stirrups per meter: 1000 / {} = {:.2}", beam_template.stirrup_reinforcement.spacing_mm as i32, stirrups_per_m);
            println!("     Base perimeter: 2 × ({} + {}) = {:.2}m", beam_template.width_mm as i32, beam_template.height_mm as i32, base_perimeter);
            println!("     Adjusted perimeter (×1.15): {:.2}m × 1.15 = {:.2}m", base_perimeter, stirrup_perim);
            println!("     Per meter: {:.2} × {:.6} = {:.6} tonnes/m", stirrups_per_m, BeamCalculations::single_stirrup_weight_tonnes(beam_template.stirrup_reinforcement.bar_diameter_mm, stirrup_perim), stirrup_weight_per_m);
            println!("     Total: {:.6} × {:.2}m = {:.4} tonnes\n", stirrup_weight_per_m, beam_length, stirrup_weight_per_m * beam_length);

            if let Some(shrinkage) = &beam_template.shrinkage_reinforcement {
                println!("**3. SHRINKAGE REINFORCEMENT (Additional bars)**\n");
                println!("     Bars: {} × {}mm diameter", shrinkage.number_of_bars as i32, shrinkage.bar_diameter_mm as i32);
                println!("     Per meter: ({:.1}² / 162) × {} = {:.6} tonnes/m", shrinkage.bar_diameter_mm, shrinkage.number_of_bars as i32, shrinkage_weight_per_m);
                println!("     Total: {:.6} × {:.2}m = {:.4} tonnes\n", shrinkage_weight_per_m, beam_length, shrinkage_weight_per_m * beam_length);
            }

            let total_per_m = main_weight_per_m + stirrup_weight_per_m + shrinkage_weight_per_m;
            let total = total_per_m * beam_length;

            let steel_material = materials_config.steel().iter()
                .find(|m| m.tag == beam_template.steel_type)
                .unwrap();
            let steel_material_rate = steel_material.price_iqd;
            let steel_labor_rate = labor_rates_config.get_steel_labor_cost();
            let steel_cost = total * (steel_material_rate + steel_labor_rate);

            // Concrete cost
            let concrete_volume_m3 = (beam_template.width_mm as f64 / 1000.0) *
                                      (beam_template.height_mm as f64 / 1000.0) *
                                      beam_length;
            let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
                .find(|m| m.code == beam_template.concrete_mix_type)
                .unwrap();
            let concrete_cost = concrete_volume_m3 * concrete_mix.price_iqd_per_m3;

            // Formwork cost
            let formwork_area_m2 = (2.0 * ((beam_template.width_mm as f64 / 1000.0) +
                                           (beam_template.height_mm as f64 / 1000.0))) *
                                   beam_length;
            let formwork_labor_rate = labor_rates_config.get_formwork_labor_cost();
            let formwork_cost = formwork_area_m2 * formwork_labor_rate;

            let total_cost = concrete_cost + steel_cost + formwork_cost;

            println!("### TOTAL STEEL WEIGHT\n");
            println!("     Per meter: {:.6} + {:.6} + {:.6} = {:.6} tonnes/m", main_weight_per_m, stirrup_weight_per_m, shrinkage_weight_per_m, total_per_m);
            println!("     Total: {:.6} × {:.2}m = {:.4} tonnes\n", total_per_m, beam_length, total);
            println!("### COST BREAKDOWN\n");
            println!("     Concrete: {:.3}m³ × {:.0} IQD/m³ = {} IQD", concrete_volume_m3, concrete_mix.price_iqd_per_m3, format_number_with_spaces(concrete_cost));
            println!("     Steel:    {:.4}t × ({:.0} material + {:.0} labor) = {} IQD", total, steel_material_rate, steel_labor_rate, format_number_with_spaces(steel_cost));
            println!("     Formwork: {:.2}m² × {:.0} IQD/m² = {} IQD", formwork_area_m2, formwork_labor_rate, format_number_with_spaces(formwork_cost));
            println!("     TOTAL: {} IQD", format_number_with_spaces(total_cost));
            println!("\n---\n");
        } else if beam_template.is_strip_foundation() {
            let top_count = beam_template.top_bars_count.unwrap_or(0.0);
            let top_dia = beam_template.top_bar_diameter_mm.unwrap_or(0.0);
            let bottom_count = beam_template.bottom_bars_count.unwrap_or(0.0);
            let bottom_dia = beam_template.bottom_bar_diameter_mm.unwrap_or(0.0);

            let (_top_w, _bottom_w, total_per_m) = BeamCalculations::foundation_main_reinforcement_tonnes(
                top_count,
                top_dia,
                bottom_count,
                bottom_dia,
            );
            let total_steel = total_per_m * beam_length;

            let concrete_volume_m3 = (beam_template.width_mm as f64 / 1000.0) *
                                      (beam_template.height_mm as f64 / 1000.0) *
                                      beam_length;
            let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
                .find(|m| m.code == beam_template.concrete_mix_type)
                .unwrap();
            let concrete_cost = concrete_volume_m3 * concrete_mix.price_iqd_per_m3;

            let formwork_area_m2 = 2.0 * (beam_template.height_mm as f64 / 1000.0) * beam_length;
            let formwork_labor_rate = labor_rates_config.get_formwork_labor_cost();
            let formwork_cost = formwork_area_m2 * formwork_labor_rate;

            let steel_material = materials_config.steel().iter()
                .find(|m| m.tag == beam_template.steel_type)
                .unwrap();
            let steel_material_rate = steel_material.price_iqd;
            let steel_labor_rate = labor_rates_config.get_steel_labor_cost();
            let steel_cost = total_steel * (steel_material_rate + steel_labor_rate);

            let total_cost = concrete_cost + steel_cost + formwork_cost;

            println!("\n# {} - {}\n", beam_element.tag, beam_template.name);
            println!("  Materials: Concrete ({}), Steel ({})", beam_template.concrete_mix_type, beam_template.steel_type);
            println!("  Dimensions: {}mm × {}mm (Width × Height)", beam_template.width_mm as i32, beam_template.height_mm as i32);
            println!("  Length: {:.2}m\n", beam_length);

            println!("### REINFORCEMENT\n");
            println!("     Top bars:    {} × {:.0}mm diameter", top_count as i32, top_dia);
            println!("     Bottom bars: {} × {:.0}mm diameter", bottom_count as i32, bottom_dia);
            println!("     Stirrups:    {:.0}mm @ {:.0}mm spacing", beam_template.stirrup_reinforcement.bar_diameter_mm, beam_template.stirrup_reinforcement.spacing_mm);

            let (top_w, bottom_w, _) = BeamCalculations::foundation_main_reinforcement_tonnes(top_count, top_dia, bottom_count, bottom_dia);
            let base_stirrup_perim = 2.0 * (beam_template.width_mm as f64 + beam_template.height_mm as f64) / 1000.0;
            let adjusted_stirrup_perim = BeamCalculations::stirrup_perimeter_m(beam_template.width_mm as f64, beam_template.height_mm as f64);
            let stirrup_wpm = BeamCalculations::stirrups_per_meter(beam_template.stirrup_reinforcement.spacing_mm)
                * BeamCalculations::single_stirrup_weight_tonnes(
                    beam_template.stirrup_reinforcement.bar_diameter_mm,
                    adjusted_stirrup_perim
                );
            let main_per_m = top_w + bottom_w;

            println!("     Top weight per meter:       {:.6} tonnes/m", top_w);
            println!("     Bottom weight per meter:    {:.6} tonnes/m", bottom_w);
            println!("     Stirrups weight per meter:  {:.6} tonnes/m (perimeter: {:.2}m base → {:.2}m adjusted ×1.15)", stirrup_wpm, base_stirrup_perim, adjusted_stirrup_perim);
            println!("     Total weight per meter:     {:.6} tonnes/m", main_per_m + stirrup_wpm);
            println!("     Total steel weight: {:.6} × {:.2}m = {:.4} tonnes\n", main_per_m + stirrup_wpm, beam_length, total_steel);

            println!("### COST BREAKDOWN\n");
            println!("     Concrete: {:.3}m³ × {:.0} IQD/m³ = {} IQD", concrete_volume_m3, concrete_mix.price_iqd_per_m3, format_number_with_spaces(concrete_cost));
            println!("     Steel:    {:.4}t × ({:.0} material + {:.0} labor) = {} IQD", total_steel, steel_material_rate, steel_labor_rate, format_number_with_spaces(steel_cost));
            println!("     Formwork: {:.2}m² × {:.0} IQD/m² = {} IQD", formwork_area_m2, formwork_labor_rate, format_number_with_spaces(formwork_cost));
            println!("     TOTAL: {} IQD", format_number_with_spaces(total_cost));
            println!("\n---\n");
            }
            }
            ProjectElement::Slab(slab_element) => {
        let slab_template = slabs_config.slabs.iter()
            .find(|s| s.tag == slab_element.template_ref)
            .unwrap();

        let slab_area = if let Some(floor_idx) = slab_element.floor_index {
            house_config.house.floors
                .get(floor_idx)
                .map(|f| f.area_m2)
                .unwrap_or(100.0)
        } else {
            100.0
        };

        let concrete_volume = slab_area * (slab_template.thickness_cm / 100.0);
        let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
            .find(|m| m.code == slab_template.concrete_mix_type)
            .unwrap();
        let concrete_cost = concrete_volume * concrete_mix.price_iqd_per_m3;

        let steel_weight = SlabCalculations::total_steel_weight_tonnes(slab_template, slab_area);
        let steel_material = materials_config.steel().iter()
            .find(|m| m.tag == "rebar_rolled")
            .unwrap();
        let steel_material_rate = steel_material.price_iqd;
        let steel_labor_rate = labor_rates_config.get_steel_labor_cost();
        let steel_cost = steel_weight * (steel_material_rate + steel_labor_rate);

        let formwork_area = if slab_template.is_raft() {
            // Raft foundation: formwork on sides only (perimeter × thickness)
            if let Some(floor_idx) = slab_element.floor_index {
                let perimeter = house_config.house.floors
                    .get(floor_idx)
                    .map(|f| get_floor_wall_length(f))
                    .unwrap_or(100.0);
                perimeter * (slab_template.thickness_cm / 100.0)
            } else {
                0.0
            }
        } else {
            // Regular slab: full area formwork
            slab_area + (slab_template.thickness_cm / 100.0) * 3.0
        };
        let formwork_cost = formwork_area * labor_rates_config.get_formwork_labor_cost();

        let total_cost = concrete_cost + steel_cost + formwork_cost;

        println!("\n# {} - Slab\n", slab_element.tag);
        println!("  Materials: Concrete ({})", slab_template.concrete_mix_type);
        println!("  Area: {:.2}m², Thickness: {}cm", slab_area, slab_template.thickness_cm as i32);
        if let Some(bar_diameter) = slab_template.bar_diameter_mm {
            if let Some(spacing) = slab_template.spacing_cm {
                let layers = slab_template.number_of_layers.unwrap_or(2);
                println!("  Reinforcement: {}mm bars @ {}cm spacing ({} layers)",
                    bar_diameter as i32,
                    spacing as i32,
                    layers);
            }
        }
        println!("  Steel Reinforcement Weight: {:.4} tonnes\n", steel_weight);

        println!("### COST BREAKDOWN\n");
        println!("     Concrete: {:.3}m³ × {:.0} IQD/m³ = {} IQD", concrete_volume, concrete_mix.price_iqd_per_m3, format_number_with_spaces(concrete_cost));
        println!("     Steel:    {:.4}t × ({:.0} material + {:.0} labor) = {} IQD", steel_weight, steel_material_rate, steel_labor_rate, format_number_with_spaces(steel_cost));
        println!("     Formwork: {:.2}m² × {:.0} IQD/m² = {} IQD", formwork_area, labor_rates_config.get_formwork_labor_cost(), format_number_with_spaces(formwork_cost));
        println!("     TOTAL: {} IQD", format_number_with_spaces(total_cost));
        println!("\n---\n");
            }
            ProjectElement::Stairs(stairs_element) => {
        let stairs_template = stairs_config.stairs.iter()
            .find(|s| s.code == stairs_element.template_ref)
            .unwrap();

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
            .unwrap();
        let concrete_cost = concrete_volume * concrete_mix.price_iqd_per_m3;

        let main_steel_weight = (stairs_template.main_reinforcement.bar_diameter_mm.powi(2) / 162.0) *
            (stairs_template.number_of_steps / 100.0);
        let transverse_steel_weight = (stairs_template.transverse_reinforcement.bar_diameter_mm.powi(2) / 162.0) *
            (stairs_template.number_of_steps / 100.0);
        let total_steel = main_steel_weight + transverse_steel_weight;

        let steel_material = materials_config.steel().iter()
            .find(|m| m.tag == "rebar_rolled")
            .unwrap();
        let steel_material_rate = steel_material.price_iqd;
        let steel_labor_rate = labor_rates_config.get_steel_labor_cost();
        let steel_cost = total_steel * (steel_material_rate + steel_labor_rate);

        let formwork_cost = stairs_template.formwork_cost_iqd;

        let total_cost = concrete_cost + steel_cost + formwork_cost;

        println!("\n# {} - Stairs\n", stairs_element.tag);
        println!("  Materials: Concrete ({})", stairs_template.concrete_mix_type);
        println!("  Steps: {}, Tread: {}cm, Riser: {}cm, Width: {}cm",
            stairs_template.number_of_steps as i32,
            stairs_template.tread_depth_cm as i32,
            stairs_template.riser_height_cm as i32,
            stairs_template.flight_width_cm as i32);
        println!("  Concrete Volume: {:.3}m³, Steel Reinforcement Weight: {:.4}t\n", concrete_volume, total_steel);

        println!("### COST BREAKDOWN\n");
        println!("     Concrete: {:.3}m³ × {:.0} IQD/m³ = {} IQD", concrete_volume, concrete_mix.price_iqd_per_m3, format_number_with_spaces(concrete_cost));
        println!("     Steel:    {:.4}t × ({:.0} material + {:.0} labor) = {} IQD", total_steel, steel_material_rate, steel_labor_rate, format_number_with_spaces(steel_cost));
        println!("     Formwork: Fixed cost = {} IQD", format_number_with_spaces(formwork_cost));
        println!("     TOTAL: {} IQD", format_number_with_spaces(total_cost));
        println!("\n---\n");
            }
            ProjectElement::Wall(wall_element) => {
        let wall_brick = bricks.iter()
            .find(|b| b.tag == wall_element.brick_type)
            .expect(&format!("Brick type '{}' not found", wall_element.brick_type));

        let selected_wall = walls_config.walls.iter()
            .find(|w| w.wall_type == config.wall_type)
            .expect("Wall type not found in configuration");

        let wall_length = if let Some(length) = wall_element.wall_length_m {
            length
        } else if wall_element.wall_type == "floor_walls" {
            if let Some(floor_idx) = wall_element.floor_index {
                house_config.house.floors
                    .get(floor_idx)
                    .map(|f| get_floor_wall_length(f))
                    .expect(&format!("Floor index {} not found", floor_idx))
            } else {
                panic!("Wall '{}': floor_walls type requires floor_index", wall_element.tag);
            }
        } else if wall_element.wall_type == "garden_wall" && wall_element.wall_length_m.is_none() {
            let ground_floor = house_config.house.floors.first().expect("No floors configured");
            get_floor_wall_length(ground_floor) * 0.3
        } else if wall_element.wall_type == "foundation_wall" {
            if let Some(floor_idx) = wall_element.floor_index {
                house_config.house.floors
                    .get(floor_idx)
                    .map(|f| get_floor_wall_length(f))
                    .expect(&format!("Floor index {} not found", floor_idx))
            } else {
                panic!("Wall '{}': foundation_wall type requires floor_index", wall_element.tag);
            }
        } else if wall_element.wall_type == "double" && wall_element.floor_index.is_some() {
            if let Some(floor_idx) = wall_element.floor_index {
                house_config.house.floors
                    .get(floor_idx)
                    .map(|f| get_floor_wall_length(f))
                    .expect(&format!("Floor index {} not found", floor_idx))
            } else {
                panic!("Wall '{}': double wall type requires floor_index or explicit wall_length_m", wall_element.tag);
            }
        } else {
            wall_element.wall_length_m.unwrap_or_else(|| {
                panic!("Wall '{}': must have wall_length_m set or have a default type", wall_element.tag);
            })
        };

        let wall_volume_m3 = wall_length * wall_element.masonry_height_m * (selected_wall.thickness_cm.unwrap_or(25.0) / 100.0);

        let brick_material_cost = BrickCalculations::material_cost_per_m3_iqd(wall_brick, selected_wall);
        let brick_labor_cost = wall_brick.workers_price_iqd_per_m3;

        let mortar_volume = WallMaterialsCalculations::mortar_volume_per_m3(wall_brick, selected_wall);
        let mortar_cost = MortarCalculations::material_cost_iqd(default_mortar, cement, sand, mortar_volume);

        let cost_per_m3 = brick_material_cost + brick_labor_cost + mortar_cost;
        let mut total_cost = wall_volume_m3 * cost_per_m3;

        // Add foundation wall extras if this is a foundation wall
        let mut foundation_extras_cost = 0.0;
        if wall_element.tag == "foundation_wall" {
            foundation_extras_cost = fixed_costs_config.get_foundation_wall_cost();
            total_cost += foundation_extras_cost;
        }

        println!("\n# {} - wall\n", wall_element.tag);
        println!("  Materials: Bricks ({}), Mortar (standard)", wall_element.brick_type);
        println!("  Length: {:.2}m, Masonry Height: {:.2}m, Thickness: {:.0}cm", wall_length, wall_element.masonry_height_m, selected_wall.thickness_cm.unwrap_or(25.0));
        println!("  Volume: Length {:.2}m × Height {:.2}m × Thickness {:.2}m = {:.3}m³\n", wall_length, wall_element.masonry_height_m, selected_wall.thickness_cm.unwrap_or(25.0) / 100.0, wall_volume_m3);

        println!("### COST BREAKDOWN (per m³)\n");
        println!("     Bricks material:  {:.0} IQD/m³", brick_material_cost);
        println!("     Bricks labor:     {:.0} IQD/m³", brick_labor_cost);
        println!("     Mortar material:  {:.0} IQD/m³", mortar_cost);
        println!("     Total per m³:     {:.0} IQD/m³", cost_per_m3);
        println!();
        println!("### TOTAL COST\n");
        println!("     {:.3}m³ × {:.0} IQD/m³ = {} IQD", wall_volume_m3, cost_per_m3, format_number_with_spaces(wall_volume_m3 * cost_per_m3));
        if foundation_extras_cost > 0.0 {
            println!("     Extras (concrete cube + plaster + water isolation): {} IQD", format_number_with_spaces(foundation_extras_cost));
        }
        println!("     SUBTOTAL: {} IQD", format_number_with_spaces(total_cost));
        println!("\n---\n");
                }
        }
        }
    }

    // ===== DISPLAY SUMMARY TABLE =====
    println!("\n================================================================================");
    println!("# PROJECT SUMMARY");
    println!("================================================================================\n");
    println!("**Project:** {}", house_config.house.description);
    println!("**Total Area:** {:.1} m²", house_config.house.total_ground_area_m2);
    println!("**Floors:** {}", house_config.house.floors.len());
    println!("**Currency:** IQD (Iraqi Dinars)\n");

    // Group elements by phase while preserving order
    let mut phases: Vec<(String, Vec<&CalculatedElement>)> = Vec::new();
    let mut grand_total = 0.0;

    for element in &calculated_elements {
        // Apply section filter (by tag)
        if let Some(ref section) = config.section {
            if element.tag != *section {
                continue;
            }
        }

        // Apply phase filter
        if let Some(ref phase) = config.phase {
            if element.phase.as_ref().map(|p| p.as_str()) != Some(phase.as_str()) {
                continue;
            }
        }

        let phase_key = element.phase.clone().unwrap_or_else(|| "Other".to_string());
        if let Some(pos) = phases.iter().position(|(p, _)| p == &phase_key) {
            phases[pos].1.push(element);
        } else {
            phases.push((phase_key, vec![element]));
        }
        grand_total += element.total_cost_iqd;
    }

    // Print table by phase
    for (phase, elements) in phases {
        println!("**{}**\n", phase);
        println!("| Element | Type | Qty | Unit | Cost (IQD) |");
        println!("|---------|------|-----|------|------------|");

        let mut phase_total = 0.0;
        for element in elements {
            println!("| {} | {} | {:.0} | {} | {} |",
                element.tag,
                element.element_type,
                element.quantity,
                element.unit,
                format_number_with_spaces(element.total_cost_iqd)
            );
            phase_total += element.total_cost_iqd;
        }
        println!("| | **Subtotal** | | | **{} IQD** |", format_number_with_spaces(phase_total));
        println!();
    }

    println!("**GRAND TOTAL: {} IQD**", format_number_with_spaces(grand_total));

    // Display final report footer
    println!("\n================================================================================");
    println!("# TENDER DOCUMENT SUMMARY");
    println!("================================================================================\n");
    println!("**Project Details:**");
    println!("  Project Name: {}", house_config.house.description);
    println!("  Total Ground Area: {:.1} m²", house_config.house.total_ground_area_m2);
    println!("  Number of Floors: {}", house_config.house.floors.len());
    println!();
    println!("**Cost Summary:**");
    println!("  Total Project Cost: {} IQD", format_number_with_spaces(grand_total));
    println!("  Cost per m²: {:.0} IQD/m²", grand_total / house_config.house.total_ground_area_m2);
    println!();
    println!("**Construction Phases:**");
    let total_elements = house_config.house.elements.slabs.len()
        + house_config.house.elements.beams.len()
        + house_config.house.elements.stairs.len()
        + house_config.house.elements.walls.len();
    println!("  Total Elements: {}", total_elements);
    println!("  - Slabs: {}", house_config.house.elements.slabs.len());
    println!("  - Beams: {}", house_config.house.elements.beams.len());
    println!("  - Stairs: {}", house_config.house.elements.stairs.len());
    println!("  - Walls: {}", house_config.house.elements.walls.len());
    println!("\n================================================================================\n");
}
