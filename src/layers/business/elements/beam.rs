use crate::calculations::BeamCalculations;
use crate::layers::business::common::{
    CalculatedElement, DetailLog, format_number_with_spaces, get_floor_wall_length,
    get_strip_foundation_length,
};
use crate::types::{
    BeamElement, BeamsConfig, ConcreteMixesConfig, HouseConfig, LaborRates, MaterialsProductConfig,
};

pub fn process_beam(
    beam_element: &BeamElement,
    beams_config: &BeamsConfig,
    house_config: &HouseConfig,
    concrete_mixes_config: &ConcreteMixesConfig,
    materials_config: &MaterialsProductConfig,
    labor_rates_config: &LaborRates,
) -> CalculatedElement {
    let beam_template = beams_config.beams.iter()
        .find(|b| b.code == beam_element.template_ref)
        .expect(&format!("Beam template '{}' not found", beam_element.template_ref));

    let beam_length = if let Some(length) = beam_element.length_m {
        length
    } else if let Some(floor_idx) = beam_element.floor_index {
        let floor = house_config.house.floors
            .get(floor_idx)
            .expect(&format!("Cannot determine length for beam '{}': floor index {} not found", beam_element.tag, floor_idx));

        if beam_template.is_strip_foundation() {
            get_strip_foundation_length(floor)
        } else {
            get_floor_wall_length(floor)
        }
    } else {
        panic!("Beam '{}' ({}) must have either length_m or floor_index specified", beam_element.tag, beam_template.code);
    };

    let mut log = DetailLog::new();

    // Concrete volume (same for both beam kinds)
    let concrete_volume_m3 = (beam_template.width_mm as f64 / 1000.0)
        * (beam_template.height_mm as f64 / 1000.0)
        * beam_length;
    let concrete_mix = concrete_mixes_config.concrete_mixes.iter()
        .find(|m| m.code == beam_template.concrete_mix_type.as_str())
        .expect(&format!("Concrete mix '{}' not found", beam_template.concrete_mix_type));
    let concrete_cost = concrete_volume_m3 * concrete_mix.price_iqd_per_m3;

    let steel_material = materials_config.steel().iter()
        .find(|m| m.tag == beam_template.steel_type.as_str())
        .expect(&format!("Steel type '{}' not found in materials", beam_template.steel_type));
    let steel_material_rate = steel_material.price_iqd;
    let steel_labor_rate = labor_rates_config.get_steel_labor_cost();

    let formwork_labor_rate = labor_rates_config.get_formwork_labor_cost();

    let total_steel_tonnes = if beam_template.is_wall_beam() {
        // ── WALL BEAM ──────────────────────────────────────────────────────────
        let main_weight_per_m = BeamCalculations::main_reinforcement_weight_tonnes(
            beam_template.main_reinforcement.bar_diameter_mm,
            beam_template.main_reinforcement.number_of_bars,
        );

        let stirrups_per_m = BeamCalculations::stirrups_per_meter(beam_template.stirrup_reinforcement.spacing_mm);
        let base_perimeter = 2.0 * (beam_template.width_mm as f64 + beam_template.height_mm as f64) / 1000.0;
        let stirrup_perim = BeamCalculations::stirrup_perimeter_m(beam_template.width_mm as f64, beam_template.height_mm as f64);
        let single_stirrup_weight = BeamCalculations::single_stirrup_weight_tonnes(
            beam_template.stirrup_reinforcement.bar_diameter_mm, stirrup_perim,
        );
        let stirrup_weight_per_m = stirrups_per_m * single_stirrup_weight;

        let shrinkage_weight_per_m = beam_template.shrinkage_reinforcement
            .as_ref()
            .map(|s| BeamCalculations::shrinkage_reinforcement_weight_tonnes(s.bar_diameter_mm, s.number_of_bars))
            .unwrap_or(0.0);

        let total_per_m = main_weight_per_m + stirrup_weight_per_m + shrinkage_weight_per_m;
        let total = total_per_m * beam_length;

        log.header(format!("{} - {}", beam_element.tag, beam_template.name), 1);
        log.line(format!("  Materials: Concrete ({}), Steel ({})", beam_template.concrete_mix_type, beam_template.steel_type));
        log.line(format!("  Dimensions: {}mm × {}mm (Width × Height)", beam_template.width_mm as i32, beam_template.height_mm as i32));
        log.line(format!("  Length: {:.2}m", beam_length));
        log.blank();

        log.line("**1. MAIN REINFORCEMENT (Longitudinal bars)**");
        log.blank();
        log.line(format!("     Bars: {} × {}mm diameter", beam_template.main_reinforcement.number_of_bars as i32, beam_template.main_reinforcement.bar_diameter_mm as i32));
        log.line("     Formula: (D² / 162) × number_of_bars");
        log.line(format!("     Per meter: ({:.1}² / 162) × {} = {:.6} tonnes/m", beam_template.main_reinforcement.bar_diameter_mm, beam_template.main_reinforcement.number_of_bars as i32, main_weight_per_m));
        log.line(format!("     Total: {:.6} × {:.2}m = {:.4} tonnes", main_weight_per_m, beam_length, main_weight_per_m * beam_length));
        log.blank();

        log.line("**2. STIRRUPS (Transverse reinforcement)**");
        log.blank();
        log.line(format!("     Diameter: {}mm, Spacing: {}mm", beam_template.stirrup_reinforcement.bar_diameter_mm as i32, beam_template.stirrup_reinforcement.spacing_mm as i32));
        log.line(format!("     Stirrups per meter: 1000 / {} = {:.2}", beam_template.stirrup_reinforcement.spacing_mm as i32, stirrups_per_m));
        log.line(format!("     Base perimeter: 2 × ({} + {}) = {:.2}m", beam_template.width_mm as i32, beam_template.height_mm as i32, base_perimeter));
        log.line(format!("     Adjusted perimeter (×1.15): {:.2}m × 1.15 = {:.2}m", base_perimeter, stirrup_perim));
        log.line(format!("     Per meter: {:.2} × {:.6} = {:.6} tonnes/m", stirrups_per_m, single_stirrup_weight, stirrup_weight_per_m));
        log.line(format!("     Total: {:.6} × {:.2}m = {:.4} tonnes", stirrup_weight_per_m, beam_length, stirrup_weight_per_m * beam_length));
        log.blank();

        if let Some(shrinkage) = &beam_template.shrinkage_reinforcement {
            log.line("**3. SHRINKAGE REINFORCEMENT (Additional bars)**");
            log.blank();
            log.line(format!("     Bars: {} × {}mm diameter", shrinkage.number_of_bars as i32, shrinkage.bar_diameter_mm as i32));
            log.line(format!("     Per meter: ({:.1}² / 162) × {} = {:.6} tonnes/m", shrinkage.bar_diameter_mm, shrinkage.number_of_bars as i32, shrinkage_weight_per_m));
            log.line(format!("     Total: {:.6} × {:.2}m = {:.4} tonnes", shrinkage_weight_per_m, beam_length, shrinkage_weight_per_m * beam_length));
        }

        log.section("TOTAL STEEL WEIGHT");
        log.line(format!("     Per meter: {:.6} + {:.6} + {:.6} = {:.6} tonnes/m", main_weight_per_m, stirrup_weight_per_m, shrinkage_weight_per_m, total_per_m));
        log.line(format!("     Total: {:.6} × {:.2}m = {:.4} tonnes", total_per_m, beam_length, total));

        total
    } else {
        // ── STRIP FOUNDATION ───────────────────────────────────────────────────
        let top_count = beam_template.top_bars_count
            .expect(&format!("Beam '{}': top_bars_count required for strip foundation", beam_element.tag));
        let top_dia = beam_template.top_bar_diameter_mm
            .expect(&format!("Beam '{}': top_bar_diameter_mm required for strip foundation", beam_element.tag));
        let bottom_count = beam_template.bottom_bars_count
            .expect(&format!("Beam '{}': bottom_bars_count required for strip foundation", beam_element.tag));
        let bottom_dia = beam_template.bottom_bar_diameter_mm
            .expect(&format!("Beam '{}': bottom_bar_diameter_mm required for strip foundation", beam_element.tag));

        let (top_w, bottom_w, main_per_m) = BeamCalculations::foundation_main_reinforcement_tonnes(top_count, top_dia, bottom_count, bottom_dia);

        let base_stirrup_perim = 2.0 * (beam_template.width_mm as f64 + beam_template.height_mm as f64) / 1000.0;
        let adjusted_stirrup_perim = BeamCalculations::stirrup_perimeter_m(beam_template.width_mm as f64, beam_template.height_mm as f64);
        let stirrups_per_m = BeamCalculations::stirrups_per_meter(beam_template.stirrup_reinforcement.spacing_mm);
        let stirrup_wpm = stirrups_per_m
            * BeamCalculations::single_stirrup_weight_tonnes(
                beam_template.stirrup_reinforcement.bar_diameter_mm,
                adjusted_stirrup_perim,
            );

        let total_per_m = main_per_m + stirrup_wpm;
        let total = total_per_m * beam_length;

        log.header(format!("{} - {}", beam_element.tag, beam_template.name), 1);
        log.line(format!("  Materials: Concrete ({}), Steel ({})", beam_template.concrete_mix_type, beam_template.steel_type));
        log.line(format!("  Dimensions: {}mm × {}mm (Width × Height)", beam_template.width_mm as i32, beam_template.height_mm as i32));
        log.line(format!("  Length: {:.2}m", beam_length));

        log.section("REINFORCEMENT");
        log.line(format!("     Top bars:    {} × {:.0}mm diameter", top_count as i32, top_dia));
        log.line(format!("     Bottom bars: {} × {:.0}mm diameter", bottom_count as i32, bottom_dia));
        log.line(format!("     Stirrups:    {:.0}mm @ {:.0}mm spacing", beam_template.stirrup_reinforcement.bar_diameter_mm, beam_template.stirrup_reinforcement.spacing_mm));
        log.line(format!("     Top weight per meter:       {:.6} tonnes/m", top_w));
        log.line(format!("     Bottom weight per meter:    {:.6} tonnes/m", bottom_w));
        log.line(format!("     Stirrups weight per meter:  {:.6} tonnes/m (perimeter: {:.2}m base → {:.2}m adjusted ×1.15)", stirrup_wpm, base_stirrup_perim, adjusted_stirrup_perim));
        log.line(format!("     Total weight per meter:     {:.6} tonnes/m", total_per_m));
        log.line(format!("     Total steel weight: {:.6} × {:.2}m = {:.4} tonnes", total_per_m, beam_length, total));

        total
    };

    let steel_cost = total_steel_tonnes * (steel_material_rate + steel_labor_rate);

    let formwork_area_m2 = if beam_template.is_strip_foundation() {
        2.0 * (beam_template.height_mm as f64 / 1000.0) * beam_length
    } else {
        (2.0 * (beam_template.height_mm as f64 / 1000.0)
            + (beam_template.width_mm as f64 / 1000.0)) * beam_length
    };
    let formwork_cost = formwork_area_m2 * formwork_labor_rate;

    let total_cost = concrete_cost + steel_cost + formwork_cost;

    log.section("COST BREAKDOWN");
    log.line(format!("     Concrete: {:.3}m³ × {:.0} IQD/m³ = {} IQD", concrete_volume_m3, concrete_mix.price_iqd_per_m3, format_number_with_spaces(concrete_cost)));
    log.line(format!("     Steel:    {:.4}t × ({:.0} material + {:.0} labor) = {} IQD", total_steel_tonnes, steel_material_rate, steel_labor_rate, format_number_with_spaces(steel_cost)));
    log.line(format!("     Formwork: {:.2}m² × {:.0} IQD/m² = {} IQD", formwork_area_m2, formwork_labor_rate, format_number_with_spaces(formwork_cost)));
    log.line(format!("     TOTAL: {} IQD", format_number_with_spaces(total_cost)));

    CalculatedElement {
        tag: beam_element.tag.clone(),
        element_type: "Beam".to_string(),
        quantity: concrete_volume_m3,
        unit: "m³".to_string(),
        total_cost_iqd: total_cost,
        phase: beam_element.phase.clone(),
        details: log,
    }
}
