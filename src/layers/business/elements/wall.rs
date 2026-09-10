use crate::calculations::{BrickCalculations, MortarCalculations, WallMaterialsCalculations};
use crate::layers::business::common::{
    CalculatedElement, DetailLog, format_number_with_spaces, get_floor_wall_length,
};
use crate::types::{
    BrickType, FixedCosts, HouseConfig, MaterialsProductConfig, MortarsConfig,
    WallElement, WallElementType, WallType,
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

pub fn process_wall(
    wall_element: &WallElement,
    bricks: &[BrickType],
    selected_wall: &WallType,
    house_config: &HouseConfig,
    mortars_config: &MortarsConfig,
    materials_config: &MaterialsProductConfig,
    fixed_costs_config: &FixedCosts,
) -> CalculatedElement {
    let wall_brick = bricks.iter()
        .find(|b| b.tag == wall_element.brick_type.as_str())
        .expect(&format!("Brick type '{}' not found for wall '{}'", wall_element.brick_type, wall_element.tag));

    let mortar = mortars_config.mortar_or_default(wall_element.mortar_tag.as_deref());
    let cement = materials_config.cement_or_default(wall_element.cement_tag.as_deref());
    let sand = materials_config.sand_or_default(wall_element.sand_tag.as_deref());

    let wall_length = determine_wall_length(wall_element, house_config);
    let thickness_cm = selected_wall.thickness_cm.unwrap_or(25.0);
    let wall_volume_m3 = wall_length * wall_element.masonry_height_m * (thickness_cm / 100.0);

    let brick_material_cost = BrickCalculations::material_cost_per_m3_iqd(wall_brick, selected_wall);
    let brick_labor_cost = wall_brick.workers_price_iqd_per_m3;

    let mortar_volume = WallMaterialsCalculations::mortar_volume_per_m3(wall_brick, selected_wall);
    let mortar_cost = MortarCalculations::material_cost_iqd(mortar, cement, sand, mortar_volume);

    let per_m3 = brick_material_cost + brick_labor_cost + mortar_cost;
    let base_cost = wall_volume_m3 * per_m3;

    let foundation_extras_cost = if matches!(wall_element.wall_type, WallElementType::FoundationWall) {
        fixed_costs_config.get_foundation_wall_cost()
    } else {
        0.0
    };
    let total_cost = base_cost + foundation_extras_cost;

    let mut log = DetailLog::new();
    log.header(format!("{} - wall", wall_element.tag), 1);
    log.line(format!("  Materials: Bricks ({}), Mortar ({})", wall_element.brick_type, mortar.mix_type));
    log.line(format!(
        "  Length: {:.2}m, Masonry Height: {:.2}m, Thickness: {:.0}cm",
        wall_length, wall_element.masonry_height_m, thickness_cm,
    ));
    log.line(format!(
        "  Volume: Length {:.2}m × Height {:.2}m × Thickness {:.2}m = {:.3}m³",
        wall_length, wall_element.masonry_height_m, thickness_cm / 100.0, wall_volume_m3,
    ));

    log.section("COST BREAKDOWN (per m³)");
    log.line(format!("     Bricks material:  {:.0} IQD/m³", brick_material_cost));
    log.line(format!("     Bricks labor:     {:.0} IQD/m³", brick_labor_cost));
    log.line(format!("     Mortar material:  {:.0} IQD/m³", mortar_cost));
    log.line(format!("     Total per m³:     {:.0} IQD/m³", per_m3));

    log.section("TOTAL COST");
    log.line(format!(
        "     {:.3}m³ × {:.0} IQD/m³ = {} IQD",
        wall_volume_m3, per_m3, format_number_with_spaces(base_cost),
    ));
    if foundation_extras_cost > 0.0 {
        log.line(format!(
            "     Extras (concrete cube + plaster + water isolation): {} IQD",
            format_number_with_spaces(foundation_extras_cost),
        ));
    }
    log.line(format!("     SUBTOTAL: {} IQD", format_number_with_spaces(total_cost)));

    CalculatedElement {
        tag: wall_element.tag.clone(),
        element_type: "Wall".to_string(),
        quantity: wall_volume_m3,
        unit: "m³".to_string(),
        total_cost_iqd: total_cost,
        phase: wall_element.phase.clone(),
        details: log,
    }
}
