// Beam Calculations
// Calculate reinforcement steel requirements for concrete beams

use crate::types::BeamConfig;

pub struct BeamCalculations;

#[allow(dead_code)]
impl BeamCalculations {
    /// Calculate main reinforcement weight per meter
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

    /// Calculate shrinkage reinforcement weight per meter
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

    /// Calculate top and bottom reinforcement weight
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

    /// Calculate number of stirrups per meter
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

    /// Calculate beam perimeter for stirrups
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

    /// Calculate weight of single stirrup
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

    /// Calculate total stirrup weight per meter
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

    /// Calculate total steel weight per meter for beam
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

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() < tolerance,
            "expected {}, got {} (tolerance {})", expected, actual, tolerance
        );
    }

    #[test]
    fn main_reinforcement_weight_uses_d_squared_over_162() {
        // 12mm bar, 6 bars: (144/162) × 6 = 5.333 kg/m = 0.005333 t/m
        let w = BeamCalculations::main_reinforcement_weight_tonnes(12.0, 6.0);
        assert_close(w, 0.005333, 1e-5);
    }

    #[test]
    fn shrinkage_reinforcement_matches_main_formula() {
        let main = BeamCalculations::main_reinforcement_weight_tonnes(10.0, 2.0);
        let shrink = BeamCalculations::shrinkage_reinforcement_weight_tonnes(10.0, 2.0);
        assert_eq!(main, shrink);
    }

    #[test]
    fn foundation_main_reinforcement_sums_top_and_bottom() {
        let (top, bottom, total) = BeamCalculations::foundation_main_reinforcement_tonnes(3.0, 16.0, 3.0, 16.0);
        assert_close(top, 3.0 * 256.0 / 162.0 / 1000.0, 1e-9);
        assert_close(bottom, top, 1e-9);
        assert_close(total, top + bottom, 1e-9);
    }

    #[test]
    fn stirrups_per_meter_at_150mm_spacing() {
        assert_close(BeamCalculations::stirrups_per_meter(150.0), 6.6666667, 1e-5);
    }

    #[test]
    fn stirrup_perimeter_applies_1_15x_adjustment() {
        // Beam 250mm × 500mm: base perimeter 1.5m, adjusted 1.725m
        assert_close(BeamCalculations::stirrup_perimeter_m(250.0, 500.0), 1.725, 1e-9);
    }

    #[test]
    fn single_stirrup_weight() {
        // 10mm bar over 1.725m: (100/162) × 1.725 / 1000
        let w = BeamCalculations::single_stirrup_weight_tonnes(10.0, 1.725);
        assert_close(w, (100.0 / 162.0) * 1.725 / 1000.0, 1e-9);
    }

    #[test]
    fn total_stirrup_weight_combines_count_and_single_weight() {
        // 10mm @ 150mm around 250×500 beam
        let per_m = BeamCalculations::total_stirrup_weight_tonnes(10.0, 150.0, 1.725);
        let expected = BeamCalculations::stirrups_per_meter(150.0)
            * BeamCalculations::single_stirrup_weight_tonnes(10.0, 1.725);
        assert_close(per_m, expected, 1e-9);
    }
}
