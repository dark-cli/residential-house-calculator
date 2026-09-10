mod types;
mod calculator;
mod calculations;
mod app_config;
mod results_formatter;
mod markdown_formatter;
mod layers;

use app_config::AppConfig;
use layers::business::{collect_ordered_elements, print_all_details, process_all_elements, ProcessContext};
use layers::input::*;
use layers::output::OutputFormatter;
use std::path::Path;

fn main() {
    println!("House Calculator - Tender Document Generator\n");

    let config = AppConfig::new();

    // ===== LAYER 1: INPUT - Load configuration files =====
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

    // Merge brick pricing data with brick properties
    let mut bricks = bricks_config.bricks;
    let brick_prices = brick_prices_config.brick.unwrap_or_default();
    for brick in &mut bricks {
        if let Some(price) = brick_prices.get(&brick.tag) {
            brick.price_iqd = price.unit_price_iqd;
            brick.bricks_per_unit = price.bricks_per_unit;
            brick.workers_price_iqd_per_m3 = price.worker_cost_iqd_per_m3;
        }
    }

    // ===== LAYER 2: BUSINESS - Process all elements =====
    let ordered_elements = collect_ordered_elements(&house_config);
    let ctx = ProcessContext {
        house_config: &house_config,
        slabs_config: &slabs_config,
        beams_config: &beams_config,
        stairs_config: &stairs_config,
        walls_config: &walls_config,
        bricks: &bricks,
        concrete_mixes_config: &concrete_mixes_config,
        materials_config: &materials_config,
        labor_rates_config: &labor_rates_config,
        fixed_costs_config: &fixed_costs_config,
        mortars_config: &mortars_config,
        selected_wall_type: config.wall_type,
    };

    let calculated_elements = process_all_elements(&ctx, &ordered_elements);
    let grand_total: f64 = calculated_elements.iter().map(|e| e.total_cost_iqd).sum();

    // ===== LAYER 3: OUTPUT - Display results =====
    let total_built_area: f64 = house_config.house.floors.iter().map(|f| f.area_m2).sum();
    OutputFormatter::print_project_info(
        &house_config.house.description,
        house_config.house.total_ground_area_m2,
        house_config.house.number_of_floors,
        total_built_area,
        house_config.house.floors.first().map(|f| f.area_m2),
        grand_total,
    );

    if !config.no_logs {
        OutputFormatter::print_detailed_calcs_header();
        print_all_details(&ctx, &ordered_elements);
    }

    OutputFormatter::print_project_summary(&calculated_elements, &config, grand_total);
}
