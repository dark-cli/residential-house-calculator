use crate::calculations::SlabCalculations;
use crate::layers::business::common::{
    CalculatedElement, DEFAULT_STEEL_TYPE, format_number_with_spaces, get_floor_wall_length,
};
use crate::types::{
    ConcreteMixesConfig, HouseConfig, LaborRates, MaterialsProductConfig, SlabElement, SlabsConfig,
};

pub fn process_slab(
    slab_element: &SlabElement,
    slabs_config: &SlabsConfig,
    house_config: &HouseConfig,
    concrete_mixes_config: &ConcreteMixesConfig,
    materials_config: &MaterialsProductConfig,
    labor_rates_config: &LaborRates,
) -> CalculatedElement {
    let slab_template = slabs_config.slabs.iter()
        .find(|s| s.tag == slab_element.template_ref)
        .expect(&format!("Slab template '{}' not found", slab_element.template_ref));

    let slab_area = if let Some(floor_idx) = slab_element.floor_index {
        house_config.house.floors
            .get(floor_idx)
            .map(|f| f.area_m2)
            .unwrap_or_else(|| {
                eprintln!("⚠ Floor index {} not found for slab '{}', using 100m²", floor_idx, slab_element.tag);
                100.0
            })
    } else {
        100.0
    };

    let concrete_volume = slab_area * (slab_template.thickness_cm / 100.0);
    let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
        .find(|m| m.code == slab_template.concrete_mix_type.as_str())
        .expect(&format!("Concrete mix '{}' not found", slab_template.concrete_mix_type));

    let concrete_cost = concrete_volume * concrete_mix.price_iqd_per_m3;

    let steel_weight = SlabCalculations::total_steel_weight_tonnes(slab_template, slab_area);
    let steel_material = materials_config.steel().first()
        .expect("No steel types found in materials");
    let steel_material_cost = steel_material.price_iqd;
    let steel_labor_cost = labor_rates_config.get_steel_labor_cost();
    let steel_cost = steel_weight * (steel_material_cost + steel_labor_cost);

    let formwork_area = if slab_template.is_raft() {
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
        slab_area + (slab_template.thickness_cm / 100.0) * 3.0
    };
    let formwork_cost = formwork_area * labor_rates_config.get_formwork_labor_cost();

    let total_cost = concrete_cost + steel_cost + formwork_cost;

    CalculatedElement {
        tag: slab_element.tag.clone(),
        element_type: "Slab".to_string(),
        quantity: concrete_volume,
        unit: "m³".to_string(),
        total_cost_iqd: total_cost,
        phase: slab_element.phase.clone(),
    }
}

pub fn print_slab_details(
    slab_element: &SlabElement,
    slabs_config: &SlabsConfig,
    house_config: &HouseConfig,
    concrete_mixes_config: &ConcreteMixesConfig,
    materials_config: &MaterialsProductConfig,
    labor_rates_config: &LaborRates,
) {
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
        .find(|m| m.code == slab_template.concrete_mix_type.as_str())
        .unwrap();
    let concrete_cost = concrete_volume * concrete_mix.price_iqd_per_m3;

    let steel_weight = SlabCalculations::total_steel_weight_tonnes(slab_template, slab_area);
    let steel_material = materials_config.steel().iter()
        .find(|m| m.tag == DEFAULT_STEEL_TYPE)
        .unwrap();
    let steel_material_rate = steel_material.price_iqd;
    let steel_labor_rate = labor_rates_config.get_steel_labor_cost();
    let steel_cost = steel_weight * (steel_material_rate + steel_labor_rate);

    let formwork_area = if slab_template.is_raft() {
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
