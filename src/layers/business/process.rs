use crate::layers::business::common::{CalculatedElement, ProjectElement};
use crate::layers::business::elements::{beam, slab, stairs, wall};
use crate::types::*;

pub struct ProcessContext<'a> {
    pub house_config: &'a HouseConfig,
    pub slabs_config: &'a SlabsConfig,
    pub beams_config: &'a BeamsConfig,
    pub stairs_config: &'a StairsesConfig,
    pub walls_config: &'a WallsConfig,
    pub bricks: &'a [BrickType],
    pub concrete_mixes_config: &'a ConcreteMixesConfig,
    pub materials_config: &'a MaterialsProductConfig,
    pub labor_rates_config: &'a LaborRates,
    pub fixed_costs_config: &'a FixedCosts,
    pub mortars_config: &'a MortarsConfig,
    pub selected_wall_type: WallVariant,
}

/// Collect all house elements sorted by construction order
pub fn collect_ordered_elements(house_config: &HouseConfig) -> Vec<(usize, ProjectElement)> {
    let mut ordered_elements: Vec<(usize, ProjectElement)> = Vec::new();

    for slab_element in &house_config.house.elements.slabs {
        let order = slab_element.order.unwrap_or(999);
        ordered_elements.push((order, ProjectElement::Slab(slab_element.clone())));
    }

    for beam_element in &house_config.house.elements.beams {
        let order = beam_element.order.unwrap_or(999);
        ordered_elements.push((order, ProjectElement::Beam(beam_element.clone())));
    }

    for stairs_element in &house_config.house.elements.stairs {
        let order = stairs_element.order.unwrap_or(999);
        ordered_elements.push((order, ProjectElement::Stairs(stairs_element.clone())));
    }

    for wall_element in &house_config.house.elements.walls {
        let order = wall_element.order.unwrap_or(999);
        ordered_elements.push((order, ProjectElement::Wall(wall_element.clone())));
    }

    ordered_elements.sort_by_key(|(order, _)| *order);
    ordered_elements
}

/// Process all elements in construction order and return their calculated costs
pub fn process_all_elements(
    ctx: &ProcessContext,
    ordered_elements: &[(usize, ProjectElement)],
) -> Vec<CalculatedElement> {
    let default_mortar = ctx.mortars_config.mortars.first()
        .expect("No mortar types found in configuration");
    let cement = ctx.materials_config.cement().first()
        .expect("No cement types found in materials");
    let sand = ctx.materials_config.sand().first()
        .expect("No sand types found in materials");
    let selected_wall = ctx.walls_config.walls.iter()
        .find(|w| w.wall_type == ctx.selected_wall_type)
        .expect("Wall type not found in configuration");

    let mut calculated_elements = Vec::new();

    for (_order, element) in ordered_elements {
        let calc_element = match element {
            ProjectElement::Slab(slab_element) => slab::process_slab(
                slab_element,
                ctx.slabs_config,
                ctx.house_config,
                ctx.concrete_mixes_config,
                ctx.materials_config,
                ctx.labor_rates_config,
            ),
            ProjectElement::Beam(beam_element) => beam::process_beam(
                beam_element,
                ctx.beams_config,
                ctx.house_config,
                ctx.concrete_mixes_config,
                ctx.materials_config,
                ctx.labor_rates_config,
            ),
            ProjectElement::Stairs(stairs_element) => stairs::process_stairs(
                stairs_element,
                ctx.stairs_config,
                ctx.concrete_mixes_config,
                ctx.labor_rates_config,
            ),
            ProjectElement::Wall(wall_element) => wall::process_wall(
                wall_element,
                ctx.bricks,
                selected_wall,
                default_mortar,
                cement,
                sand,
                ctx.house_config,
                ctx.fixed_costs_config,
            ),
        };
        calculated_elements.push(calc_element);
    }

    calculated_elements
}

/// Print detailed calculation info for all elements in order
pub fn print_all_details(
    ctx: &ProcessContext,
    ordered_elements: &[(usize, ProjectElement)],
) {
    for (_order, element) in ordered_elements {
        match element {
            ProjectElement::Slab(slab_element) => slab::print_slab_details(
                slab_element,
                ctx.slabs_config,
                ctx.house_config,
                ctx.concrete_mixes_config,
                ctx.materials_config,
                ctx.labor_rates_config,
            ),
            ProjectElement::Beam(beam_element) => beam::print_beam_details(
                beam_element,
                ctx.beams_config,
                ctx.house_config,
                ctx.concrete_mixes_config,
                ctx.materials_config,
                ctx.labor_rates_config,
            ),
            ProjectElement::Stairs(stairs_element) => stairs::print_stairs_details(
                stairs_element,
                ctx.stairs_config,
                ctx.concrete_mixes_config,
                ctx.materials_config,
                ctx.labor_rates_config,
            ),
            ProjectElement::Wall(wall_element) => {
                let default_mortar = ctx.mortars_config.mortars.first().unwrap();
                let cement = ctx.materials_config.cement().first().unwrap();
                let sand = ctx.materials_config.sand().first().unwrap();
                wall::print_wall_details(
                    wall_element,
                    ctx.bricks,
                    ctx.walls_config,
                    ctx.selected_wall_type,
                    default_mortar,
                    cement,
                    sand,
                    ctx.house_config,
                    ctx.fixed_costs_config,
                );
            }
        }
    }
}
