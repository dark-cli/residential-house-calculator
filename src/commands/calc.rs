use std::path::Path;

use crate::app_config::CalcArgs;
use crate::layers::business::{collect_elements, process_all_elements, ProcessContext};
use crate::layers::input::*;
use crate::layers::output::{render_all_details, OutputFormatter};

pub fn run_calc(args: &CalcArgs) {
    println!("House Calculator - Tender Document Generator\n");
    println!("Loading configuration files...\n");

    let bricks_config = load_bricks_config(Path::new("data/materials/bricks.toml"))
        .expect("Failed to load bricks.toml");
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


    let mut elements = collect_elements(&house_config);
    // Sort by construction order — a display-time concern, not needed for
    // the calculations themselves (each element is independent).
    elements.sort_by_key(|e| e.order());

    let ctx = ProcessContext {
        house_config: &house_config,
        slabs_config: &slabs_config,
        beams_config: &beams_config,
        stairs_config: &stairs_config,
        walls_config: &walls_config,
        bricks: &bricks_config.bricks,
        concrete_mixes_config: &concrete_mixes_config,
        materials_config: &materials_config,
        labor_rates_config: &labor_rates_config,
        fixed_costs_config: &fixed_costs_config,
        mortars_config: &mortars_config,
        selected_wall_type: args.wall_type,
    };

    let calculated_elements = process_all_elements(&ctx, &elements);
    let grand_total: f64 = calculated_elements.iter().map(|e| e.total_cost_iqd).sum();

    let total_built_area: f64 = house_config.house.floors.iter().map(|f| f.area_m2).sum();
    OutputFormatter::print_project_info(
        &house_config.house.description,
        house_config.house.total_ground_area_m2,
        house_config.house.number_of_floors,
        total_built_area,
        house_config.house.floors.first().map(|f| f.area_m2),
        grand_total,
    );

    if !args.no_logs {
        OutputFormatter::print_detailed_calcs_header();
        render_all_details(&calculated_elements, args);
    }

    OutputFormatter::print_project_summary(&calculated_elements, args, grand_total);
}