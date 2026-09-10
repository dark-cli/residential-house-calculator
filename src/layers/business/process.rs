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

/// Collect all house elements. Order-independent — callers that care about
/// construction order should sort with `ProjectElement::order()`.
pub fn collect_elements(house_config: &HouseConfig) -> Vec<ProjectElement> {
    let mut elements = Vec::new();

    for slab_element in &house_config.house.elements.slabs {
        elements.push(ProjectElement::Slab(slab_element.clone()));
    }
    for beam_element in &house_config.house.elements.beams {
        elements.push(ProjectElement::Beam(beam_element.clone()));
    }
    for stairs_element in &house_config.house.elements.stairs {
        elements.push(ProjectElement::Stairs(stairs_element.clone()));
    }
    for wall_element in &house_config.house.elements.walls {
        elements.push(ProjectElement::Wall(wall_element.clone()));
    }

    elements
}

/// Compute the cost of each element. Iteration order does not affect the
/// results — each element is calculated independently.
pub fn process_all_elements(
    ctx: &ProcessContext,
    elements: &[ProjectElement],
) -> Vec<CalculatedElement> {
    let selected_wall = ctx.walls_config.walls.iter()
        .find(|w| w.wall_type == ctx.selected_wall_type)
        .expect("Wall type not found in configuration");

    let mut calculated_elements = Vec::new();

    for element in elements {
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
                ctx.house_config,
                ctx.mortars_config,
                ctx.materials_config,
                ctx.fixed_costs_config,
            ),
        };
        calculated_elements.push(calc_element);
    }

    calculated_elements
}

/// Print detailed calculation info for each element in the given order.
/// Callers control the display order.
pub fn print_all_details(
    ctx: &ProcessContext,
    elements: &[ProjectElement],
) {
    for element in elements {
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
            ProjectElement::Wall(wall_element) => wall::print_wall_details(
                wall_element,
                ctx.bricks,
                ctx.walls_config,
                ctx.selected_wall_type,
                ctx.house_config,
                ctx.mortars_config,
                ctx.materials_config,
                ctx.fixed_costs_config,
            ),
        }
    }
}
