use crate::calculations::{BrickCalculations, MortarCalculations, WallMaterialsCalculations};
use crate::layers::business::common::{
    CalculatedElement, format_number_with_spaces, get_floor_wall_length,
};
use crate::types::{
    BrickType, FixedCosts, HouseConfig, MaterialsProductConfig, MortarsConfig,
    WallElement, WallElementType, WallType, WallVariant, WallsConfig,
};

fn determine_wall_length(
    wall_element: &WallElement,
    house_config: &HouseConfig,
) -> f64 {
    if let Some(length) = wall_element.wall_length_m {
        return length;
    }

    match wall_element.wall_type {
        WallElementType::FloorWalls => {
            let floor_idx = wall_element.floor_index
                .expect(&format!("Wall '{}': floor_walls type requires floor_index", wall_element.tag));
            house_config.house.floors
                .get(floor_idx)
                .map(|f| get_floor_wall_length(f))
                .expect(&format!("Wall '{}': floor index {} not found", wall_element.tag, floor_idx))
        }
        WallElementType::FoundationWall => {
            let floor_idx = wall_element.floor_index
                .expect(&format!("Wall '{}': foundation_wall type requires floor_index", wall_element.tag));
            house_config.house.floors
                .get(floor_idx)
                .map(|f| get_floor_wall_length(f))
                .expect(&format!("Wall '{}': floor index {} not found", wall_element.tag, floor_idx))
        }
        WallElementType::Double => {
            let floor_idx = wall_element.floor_index
                .expect(&format!("Wall '{}': double wall type requires floor_index or explicit wall_length_m", wall_element.tag));
            house_config.house.floors
                .get(floor_idx)
                .map(|f| get_floor_wall_length(f))
                .expect(&format!("Wall '{}': floor index {} not found", wall_element.tag, floor_idx))
        }
    }
}

/// Compute the cost-per-m³ of a wall from its brick + mortar composition.
fn cost_per_m3(
    wall_element: &WallElement,
    bricks: &[BrickType],
    selected_wall: &WallType,
    mortars_config: &MortarsConfig,
    materials_config: &MaterialsProductConfig,
) -> (f64, f64, f64, f64) {
    let wall_brick = bricks.iter()
        .find(|b| b.tag == wall_element.brick_type.as_str())
        .expect(&format!("Brick type '{}' not found for wall '{}'", wall_element.brick_type, wall_element.tag));

    let mortar = mortars_config.mortar_or_default(wall_element.mortar_tag.as_deref());
    let cement = materials_config.cement_or_default(wall_element.cement_tag.as_deref());
    let sand = materials_config.sand_or_default(wall_element.sand_tag.as_deref());

    let brick_material_cost = BrickCalculations::material_cost_per_m3_iqd(wall_brick, selected_wall);
    let brick_labor_cost = wall_brick.workers_price_iqd_per_m3;

    let mortar_volume = WallMaterialsCalculations::mortar_volume_per_m3(wall_brick, selected_wall);
    let mortar_cost = MortarCalculations::material_cost_iqd(mortar, cement, sand, mortar_volume);

    let total = brick_material_cost + brick_labor_cost + mortar_cost;
    (brick_material_cost, brick_labor_cost, mortar_cost, total)
}

pub fn process_wall(
    wall_element: &WallElement,
    bricks: &[BrickType],
    selected_wall: &WallType,
    house_config: &HouseConfig,
    mortars_config: &MortarsConfig,
    materials_config: &MaterialsProductConfig,
    fixed_costs_config: &FixedCosts,
) -> CalculatedElement {
    let wall_length = determine_wall_length(wall_element, house_config);

    let wall_volume_m3 = wall_length
        * wall_element.masonry_height_m
        * (selected_wall.thickness_cm.unwrap_or(25.0) / 100.0);

    let (_bm, _bl, _mc, per_m3) =
        cost_per_m3(wall_element, bricks, selected_wall, mortars_config, materials_config);

    let mut total_cost = wall_volume_m3 * per_m3;

    if matches!(wall_element.wall_type, WallElementType::FoundationWall) {
        total_cost += fixed_costs_config.get_foundation_wall_cost();
    }

    CalculatedElement {
        tag: wall_element.tag.clone(),
        element_type: "Wall".to_string(),
        quantity: wall_volume_m3,
        unit: "m³".to_string(),
        total_cost_iqd: total_cost,
        phase: wall_element.phase.clone(),
    }
}

pub fn print_wall_details(
    wall_element: &WallElement,
    bricks: &[BrickType],
    walls_config: &WallsConfig,
    selected_wall_type: WallVariant,
    house_config: &HouseConfig,
    mortars_config: &MortarsConfig,
    materials_config: &MaterialsProductConfig,
    fixed_costs_config: &FixedCosts,
) {
    let selected_wall = walls_config.walls.iter()
        .find(|w| w.wall_type == selected_wall_type)
        .expect("Wall type not found in configuration");

    let wall_length = determine_wall_length(wall_element, house_config);

    let wall_volume_m3 = wall_length
        * wall_element.masonry_height_m
        * (selected_wall.thickness_cm.unwrap_or(25.0) / 100.0);

    let (brick_material_cost, brick_labor_cost, mortar_cost, per_m3) =
        cost_per_m3(wall_element, bricks, selected_wall, mortars_config, materials_config);

    let mut total_cost = wall_volume_m3 * per_m3;

    let mut foundation_extras_cost = 0.0;
    if matches!(wall_element.wall_type, WallElementType::FoundationWall) {
        foundation_extras_cost = fixed_costs_config.get_foundation_wall_cost();
        total_cost += foundation_extras_cost;
    }

    let mortar = mortars_config.mortar_or_default(wall_element.mortar_tag.as_deref());

    println!("\n# {} - wall\n", wall_element.tag);
    println!("  Materials: Bricks ({}), Mortar ({})", wall_element.brick_type, mortar.mix_type);
    println!("  Length: {:.2}m, Masonry Height: {:.2}m, Thickness: {:.0}cm", wall_length, wall_element.masonry_height_m, selected_wall.thickness_cm.unwrap_or(25.0));
    println!("  Volume: Length {:.2}m × Height {:.2}m × Thickness {:.2}m = {:.3}m³\n", wall_length, wall_element.masonry_height_m, selected_wall.thickness_cm.unwrap_or(25.0) / 100.0, wall_volume_m3);

    println!("### COST BREAKDOWN (per m³)\n");
    println!("     Bricks material:  {:.0} IQD/m³", brick_material_cost);
    println!("     Bricks labor:     {:.0} IQD/m³", brick_labor_cost);
    println!("     Mortar material:  {:.0} IQD/m³", mortar_cost);
    println!("     Total per m³:     {:.0} IQD/m³", per_m3);
    println!();
    println!("### TOTAL COST\n");
    println!("     {:.3}m³ × {:.0} IQD/m³ = {} IQD", wall_volume_m3, per_m3, format_number_with_spaces(wall_volume_m3 * per_m3));
    if foundation_extras_cost > 0.0 {
        println!("     Extras (concrete cube + plaster + water isolation): {} IQD", format_number_with_spaces(foundation_extras_cost));
    }
    println!("     SUBTOTAL: {} IQD", format_number_with_spaces(total_cost));
    println!("\n---\n");
}
