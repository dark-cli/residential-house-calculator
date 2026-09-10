use crate::calculations::StairsCalculations;
use crate::layers::business::common::{
    CalculatedElement, DEFAULT_STEEL_TYPE, format_number_with_spaces,
};
use crate::types::{
    ConcreteMixesConfig, LaborRates, MaterialsProductConfig, StairsElement, StairsesConfig,
};

pub fn process_stairs(
    stairs_element: &StairsElement,
    stairs_config: &StairsesConfig,
    concrete_mixes_config: &ConcreteMixesConfig,
    labor_rates_config: &LaborRates,
) -> CalculatedElement {
    let stairs_template = stairs_config.stairs.iter()
        .find(|s| s.code == stairs_element.template_ref)
        .expect(&format!("Stairs template '{}' not found", stairs_element.template_ref));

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
        .find(|m| m.code == stairs_template.concrete_mix_type.as_str())
        .expect(&format!("Concrete mix '{}' not found", stairs_template.concrete_mix_type));

    let concrete_cost = concrete_volume * concrete_mix.price_iqd_per_m3;

    let main_steel_weight = (stairs_template.main_reinforcement.bar_diameter_mm.powi(2) / 162.0)
        * (stairs_template.number_of_steps / 100.0);
    let transverse_steel_weight = (stairs_template.transverse_reinforcement.bar_diameter_mm.powi(2) / 162.0)
        * (stairs_template.number_of_steps / 100.0);
    let total_steel = main_steel_weight + transverse_steel_weight;

    let steel_cost = total_steel * labor_rates_config.get_steel_labor_cost();

    let formwork_cost = stairs_template.formwork_cost_iqd;

    let total_cost = concrete_cost + steel_cost + formwork_cost;

    CalculatedElement {
        tag: stairs_element.tag.clone(),
        element_type: "Stairs".to_string(),
        quantity: concrete_volume,
        unit: "m³".to_string(),
        total_cost_iqd: total_cost,
        phase: stairs_element.phase.clone(),
    }
}

pub fn print_stairs_details(
    stairs_element: &StairsElement,
    stairs_config: &StairsesConfig,
    concrete_mixes_config: &ConcreteMixesConfig,
    materials_config: &MaterialsProductConfig,
    labor_rates_config: &LaborRates,
) {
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
        .find(|m| m.code == stairs_template.concrete_mix_type.as_str())
        .unwrap();
    let concrete_cost = concrete_volume * concrete_mix.price_iqd_per_m3;

    let main_steel_weight = (stairs_template.main_reinforcement.bar_diameter_mm.powi(2) / 162.0)
        * (stairs_template.number_of_steps / 100.0);
    let transverse_steel_weight = (stairs_template.transverse_reinforcement.bar_diameter_mm.powi(2) / 162.0)
        * (stairs_template.number_of_steps / 100.0);
    let total_steel = main_steel_weight + transverse_steel_weight;

    let steel_material = materials_config.steel().iter()
        .find(|m| m.tag == DEFAULT_STEEL_TYPE)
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
