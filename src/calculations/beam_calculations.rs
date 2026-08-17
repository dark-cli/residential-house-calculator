// حسابات الكمرات - Beam Calculations
// Calculate reinforcement steel requirements for concrete beams

use crate::types::BeamConfig;

pub struct BeamCalculations;

#[allow(dead_code)]
impl BeamCalculations {
    /// حساب وزن التسليح الرئيسي للمتر الواحد - Calculate main reinforcement weight per meter
    /// Formula: Number of bars × Bar weight per meter
    ///
    /// # Arguments
    /// * `bar_diameter_mm` - Diameter of main bars in mm
    /// * `number_of_bars` - Number of main bars
    ///
    /// # Returns
    /// Total weight of main reinforcement per meter in tonnes
    pub fn main_reinforcement_weight_tonnes(bar_diameter_mm: f64, number_of_bars: f64) -> f64 {
        let weight_per_meter_kg = (bar_diameter_mm * bar_diameter_mm) / 162.0;
        (weight_per_meter_kg * number_of_bars) / 1000.0 // Convert kg to tonnes
    }

    /// حساب وزن التسليح الإضافي - Calculate shrinkage reinforcement weight per meter
    /// Formula: Number of bars × Bar weight per meter
    ///
    /// # Arguments
    /// * `bar_diameter_mm` - Diameter of shrinkage bars in mm
    /// * `number_of_bars` - Number of shrinkage bars
    ///
    /// # Returns
    /// Total weight of shrinkage reinforcement per meter in tonnes
    pub fn shrinkage_reinforcement_weight_tonnes(bar_diameter_mm: f64, number_of_bars: f64) -> f64 {
        let weight_per_meter_kg = (bar_diameter_mm * bar_diameter_mm) / 162.0;
        (weight_per_meter_kg * number_of_bars) / 1000.0 // Convert kg to tonnes
    }

    /// حساب وزن القضبان العلوية والسفلية - Calculate top and bottom reinforcement weight
    /// For strip foundations with separate top and bottom bars
    ///
    /// # Arguments
    /// * `top_bars_count` - Number of top bars
    /// * `top_bar_diameter_mm` - Top bar diameter in mm
    /// * `bottom_bars_count` - Number of bottom bars
    /// * `bottom_bar_diameter_mm` - Bottom bar diameter in mm
    ///
    /// # Returns
    /// (top_weight, bottom_weight, total_weight) in tonnes per meter
    pub fn foundation_main_reinforcement_tonnes(
        top_bars_count: f64,
        top_bar_diameter_mm: f64,
        bottom_bars_count: f64,
        bottom_bar_diameter_mm: f64,
    ) -> (f64, f64, f64) {
        let top_weight = Self::main_reinforcement_weight_tonnes(top_bar_diameter_mm, top_bars_count);
        let bottom_weight = Self::main_reinforcement_weight_tonnes(bottom_bar_diameter_mm, bottom_bars_count);
        let total = top_weight + bottom_weight;
        (top_weight, bottom_weight, total)
    }

    /// حساب عدد الاساور في المتر - Calculate number of stirrups per meter
    /// Formula: 1000 mm (1 meter) / Spacing (mm)
    ///
    /// # Arguments
    /// * `spacing_mm` - Stirrup spacing in millimeters
    ///
    /// # Returns
    /// Number of stirrups per meter
    pub fn stirrups_per_meter(spacing_mm: f64) -> f64 {
        1000.0 / spacing_mm
    }

    /// حساب محيط الكمرة - Calculate beam perimeter for stirrups
    /// Formula: 2 × (Width + Height) × 1.15
    /// The 1.15 multiplier accounts for bending diameter at corners and hook length at ends
    /// Note: This assumes stirrups go around the full section with anchorage hooks
    ///
    /// # Arguments
    /// * `width_mm` - Beam width in mm
    /// * `height_mm` - Beam height in mm
    ///
    /// # Returns
    /// Perimeter in meters (adjusted for bends and hooks)
    pub fn stirrup_perimeter_m(width_mm: f64, height_mm: f64) -> f64 {
        let perimeter_mm = 2.0 * (width_mm + height_mm);
        let adjusted_perimeter_mm = perimeter_mm * 1.15; // Account for bending and hook length
        adjusted_perimeter_mm / 1000.0 // Convert mm to meters
    }

    /// حساب وزن الاسورة الواحدة - Calculate weight of single stirrup
    /// Formula: Perimeter × Weight per meter of stirrup bar
    ///
    /// # Arguments
    /// * `stirrup_diameter_mm` - Stirrup bar diameter in mm
    /// * `perimeter_m` - Stirrup perimeter in meters
    ///
    /// # Returns
    /// Weight of one stirrup in tonnes
    pub fn single_stirrup_weight_tonnes(stirrup_diameter_mm: f64, perimeter_m: f64) -> f64 {
        let weight_per_meter_kg = (stirrup_diameter_mm * stirrup_diameter_mm) / 162.0;
        (weight_per_meter_kg * perimeter_m) / 1000.0 // Convert kg to tonnes
    }

    /// حساب إجمالي وزن الاساور للمتر - Calculate total stirrup weight per meter
    /// Formula: Stirrups per meter × Weight per stirrup
    ///
    /// # Arguments
    /// * `stirrup_diameter_mm` - Stirrup bar diameter in mm
    /// * `spacing_mm` - Stirrup spacing in mm
    /// * `perimeter_m` - Stirrup perimeter in meters
    ///
    /// # Returns
    /// Total weight of stirrups per meter in tonnes
    pub fn total_stirrup_weight_tonnes(
        stirrup_diameter_mm: f64,
        spacing_mm: f64,
        perimeter_m: f64,
    ) -> f64 {
        let stirrups = Self::stirrups_per_meter(spacing_mm);
        let weight_per_stirrup = Self::single_stirrup_weight_tonnes(stirrup_diameter_mm, perimeter_m);
        stirrups * weight_per_stirrup
    }

    /// حساب إجمالي وزن التسليح للمتر الواحد من الكمرة - Calculate total steel weight per meter for beam
    /// Combines main reinforcement + stirrup reinforcement
    ///
    /// # Arguments
    /// * `beam` - Beam configuration
    ///
    /// # Returns
    /// Total steel weight per meter in tonnes
    pub fn total_steel_weight_per_meter_tonnes(beam: &BeamConfig) -> f64 {
        // Main reinforcement weight
        let main_weight = Self::main_reinforcement_weight_tonnes(
            beam.main_reinforcement.bar_diameter_mm,
            beam.main_reinforcement.number_of_bars,
        );

        // Stirrup weight
        let perimeter = Self::stirrup_perimeter_m(beam.width_mm, beam.height_mm);
        let stirrup_weight = Self::total_stirrup_weight_tonnes(
            beam.stirrup_reinforcement.bar_diameter_mm,
            beam.stirrup_reinforcement.spacing_mm,
            perimeter,
        );

        main_weight + stirrup_weight
    }

    /// Detailed breakdown of beam reinforcement for one meter
    /// Returns: (main_weight_tonnes, stirrup_weight_tonnes, stirrups_count, total_weight_tonnes)
    pub fn reinforcement_breakdown_per_meter(beam: &BeamConfig) -> (f64, f64, f64, f64) {
        let main_weight = Self::main_reinforcement_weight_tonnes(
            beam.main_reinforcement.bar_diameter_mm,
            beam.main_reinforcement.number_of_bars,
        );

        let perimeter = Self::stirrup_perimeter_m(beam.width_mm, beam.height_mm);
        let stirrup_weight = Self::total_stirrup_weight_tonnes(
            beam.stirrup_reinforcement.bar_diameter_mm,
            beam.stirrup_reinforcement.spacing_mm,
            perimeter,
        );

        let stirrups_count = Self::stirrups_per_meter(beam.stirrup_reinforcement.spacing_mm);
        let total_weight = main_weight + stirrup_weight;

        (main_weight, stirrup_weight, stirrups_count, total_weight)
    }
}
