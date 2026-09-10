// Stairs Calculations
// Calculate concrete volume and reinforcement steel for stairs

use crate::types::StairsConfig;

pub struct StairsCalculations;

#[allow(dead_code)]
impl StairsCalculations {
    /// Calculate flight length (horizontal projection)
    /// Formula: Number of treads × Tread depth
    ///
    /// # Arguments
    /// * `number_of_steps` - Number of steps/treads
    /// * `tread_depth_cm` - Depth of each tread in cm
    ///
    /// # Returns
    /// Flight length in meters
    pub fn flight_length_m(number_of_steps: f64, tread_depth_cm: f64) -> f64 {
        (number_of_steps * tread_depth_cm) / 100.0
    }

    /// Calculate total rise (vertical height)
    /// Formula: Number of risers × Riser height
    ///
    /// # Arguments
    /// * `number_of_steps` - Number of steps
    /// * `riser_height_cm` - Height of each riser in cm
    ///
    /// # Returns
    /// Total rise in meters
    pub fn total_rise_m(number_of_steps: f64, riser_height_cm: f64) -> f64 {
        (number_of_steps * riser_height_cm) / 100.0
    }

    /// Calculate inclined slab length
    /// Formula: √(flight_length² + total_rise²)
    /// This is the hypotenuse (actual length along slope)
    ///
    /// # Arguments
    /// * `flight_length_m` - Horizontal flight length in meters
    /// * `total_rise_m` - Vertical rise in meters
    ///
    /// # Returns
    /// Inclined slab length in meters
    pub fn inclined_slab_length_m(flight_length_m: f64, total_rise_m: f64) -> f64 {
        (flight_length_m.powi(2) + total_rise_m.powi(2)).sqrt()
    }

    /// Calculate concrete volume
    /// Formula: Slab volume + Fill volume under steps
    /// Slab: Inclined length × Flight width × Slab thickness
    /// Fill: 1/2 × Tread × Riser × Number of steps × Flight width
    ///
    /// # Arguments
    /// * `inclined_length_m` - Length along slope in meters
    /// * `flight_width_m` - Width of flight in meters
    /// * `thickness_cm` - Slab thickness in cm
    /// * `tread_depth_cm` - Tread depth in cm
    /// * `riser_height_cm` - Riser height in cm
    /// * `number_of_steps` - Number of steps
    ///
    /// # Returns
    /// Total concrete volume in m³ (slab + fill)
    pub fn concrete_volume_m3(
        inclined_length_m: f64,
        flight_width_m: f64,
        thickness_cm: f64,
        tread_depth_cm: f64,
        riser_height_cm: f64,
        number_of_steps: f64,
    ) -> f64 {
        let thickness_m = thickness_cm / 100.0;
        let tread_m = tread_depth_cm / 100.0;
        let riser_m = riser_height_cm / 100.0;

        // Slab volume
        let slab_volume = inclined_length_m * flight_width_m * thickness_m;

        // Fill volume (triangular prism under steps)
        let fill_volume = 0.5 * tread_m * riser_m * number_of_steps * flight_width_m;

        slab_volume + fill_volume
    }

    /// Calculate number of main reinforcement bars
    /// Formula: Flight width / Bar spacing + 1
    /// Bars are placed perpendicular to slope direction
    ///
    /// # Arguments
    /// * `flight_width_m` - Flight width in meters
    /// * `spacing_cm` - Bar spacing in cm
    ///
    /// # Returns
    /// Number of bars
    pub fn number_of_main_bars(flight_width_m: f64, spacing_cm: f64) -> f64 {
        let spacing_m = spacing_cm / 100.0;
        (flight_width_m / spacing_m) + 1.0
    }

    /// Calculate main reinforcement weight
    /// Formula: Number of bars × Bar length × Weight per meter
    /// Bar length = inclined slab length (along slope)
    ///
    /// # Arguments
    /// * `number_of_bars` - Number of bars
    /// * `bar_diameter_mm` - Bar diameter in mm
    /// * `inclined_length_m` - Bar length in meters
    ///
    /// # Returns
    /// Total weight in tonnes
    pub fn main_reinforcement_weight_tonnes(
        number_of_bars: f64,
        bar_diameter_mm: f64,
        inclined_length_m: f64,
    ) -> f64 {
        let weight_per_meter_kg = (bar_diameter_mm * bar_diameter_mm) / 162.0;
        (number_of_bars * weight_per_meter_kg * inclined_length_m) / 1000.0
    }

    /// Calculate transverse reinforcement count
    /// Formula: (Inclined length / Spacing) + 1
    /// These bars run perpendicular to main bars
    ///
    /// # Arguments
    /// * `inclined_length_m` - Length along slope in meters
    /// * `spacing_cm` - Bar spacing in cm
    ///
    /// # Returns
    /// Number of transverse bars
    pub fn number_of_transverse_bars(inclined_length_m: f64, spacing_cm: f64) -> f64 {
        let spacing_m = spacing_cm / 100.0;
        (inclined_length_m / spacing_m) + 1.0
    }

    /// Calculate transverse reinforcement weight
    /// Formula: Number of bars × Bar length × Weight per meter
    /// Bar length = flight width
    ///
    /// # Arguments
    /// * `number_of_bars` - Number of transverse bars
    /// * `bar_diameter_mm` - Bar diameter in mm
    /// * `flight_width_m` - Bar length (width) in meters
    ///
    /// # Returns
    /// Total weight in tonnes
    pub fn transverse_reinforcement_weight_tonnes(
        number_of_bars: f64,
        bar_diameter_mm: f64,
        flight_width_m: f64,
    ) -> f64 {
        let weight_per_meter_kg = (bar_diameter_mm * bar_diameter_mm) / 162.0;
        (number_of_bars * weight_per_meter_kg * flight_width_m) / 1000.0
    }

    /// Calculate total reinforcement weight
    /// Combines main + transverse reinforcement
    ///
    /// # Returns
    /// (main_weight_tonnes, transverse_weight_tonnes, total_weight_tonnes)
    pub fn total_steel_weight_tonnes(
        main_weight: f64,
        transverse_weight: f64,
    ) -> f64 {
        main_weight + transverse_weight
    }

    /// Detailed calculation for stairs
    /// Returns: (concrete_volume, main_bars_count, main_weight, transverse_bars_count, transverse_weight, total_steel)
    pub fn complete_stairs_calculation(stairs: &StairsConfig) -> (f64, f64, f64, f64, f64, f64) {
        let flight_length = Self::flight_length_m(stairs.number_of_steps, stairs.tread_depth_cm);
        let total_rise = Self::total_rise_m(stairs.number_of_steps, stairs.riser_height_cm);
        let inclined_length = Self::inclined_slab_length_m(flight_length, total_rise);
        let flight_width_m = stairs.flight_width_cm / 100.0;

        // Concrete volume
        let concrete_vol = Self::concrete_volume_m3(
            inclined_length,
            flight_width_m,
            stairs.slab_thickness_cm,
            stairs.tread_depth_cm,
            stairs.riser_height_cm,
            stairs.number_of_steps,
        );

        // Main reinforcement
        let main_bars = Self::number_of_main_bars(flight_width_m, stairs.main_reinforcement.spacing_cm);
        let main_weight = Self::main_reinforcement_weight_tonnes(
            main_bars,
            stairs.main_reinforcement.bar_diameter_mm,
            inclined_length,
        );

        // Transverse reinforcement
        let trans_bars =
            Self::number_of_transverse_bars(inclined_length, stairs.transverse_reinforcement.spacing_cm);
        let trans_weight = Self::transverse_reinforcement_weight_tonnes(
            trans_bars,
            stairs.transverse_reinforcement.bar_diameter_mm,
            flight_width_m,
        );

        let total_steel = Self::total_steel_weight_tonnes(main_weight, trans_weight);

        (concrete_vol, main_bars, main_weight, trans_bars, trans_weight, total_steel)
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
    fn flight_length_from_steps_and_tread() {
        // 20 steps × 30cm / 100 = 6.0m
        assert_close(StairsCalculations::flight_length_m(20.0, 30.0), 6.0, 1e-9);
    }

    #[test]
    fn total_rise_from_steps_and_riser() {
        // 20 steps × 17cm / 100 = 3.4m
        assert_close(StairsCalculations::total_rise_m(20.0, 17.0), 3.4, 1e-9);
    }

    #[test]
    fn inclined_slab_length_is_pythagorean() {
        // 6.0m flight, 3.4m rise → √(36 + 11.56) = √47.56 ≈ 6.8964
        let l = StairsCalculations::inclined_slab_length_m(6.0, 3.4);
        assert_close(l, (36.0f64 + 11.56).sqrt(), 1e-9);
    }

    #[test]
    fn concrete_volume_sums_slab_and_triangular_fill() {
        // 6.89m inclined, 1m wide, 15cm thick, 30cm tread, 17cm riser, 20 steps
        // slab: 6.89 × 1 × 0.15 = 1.0335
        // fill: 0.5 × 0.30 × 0.17 × 20 × 1 = 0.510
        // total: ≈ 1.5435
        let v = StairsCalculations::concrete_volume_m3(6.8964, 1.0, 15.0, 30.0, 17.0, 20.0);
        let expected = 6.8964 * 1.0 * 0.15 + 0.5 * 0.30 * 0.17 * 20.0 * 1.0;
        assert_close(v, expected, 1e-9);
    }

    #[test]
    fn number_of_main_bars_from_width_and_spacing() {
        // 1m wide, 10cm spacing → (1 / 0.10) + 1 = 11
        assert_close(StairsCalculations::number_of_main_bars(1.0, 10.0), 11.0, 1e-9);
    }

    #[test]
    fn main_reinforcement_weight_uses_d_squared_over_162() {
        // 11 bars, 10mm diameter, 6.9m: 11 × (100/162) × 6.9 / 1000
        let w = StairsCalculations::main_reinforcement_weight_tonnes(11.0, 10.0, 6.9);
        assert_close(w, 11.0 * (100.0 / 162.0) * 6.9 / 1000.0, 1e-9);
    }

    #[test]
    fn transverse_bars_from_length_and_spacing() {
        // 6.9m inclined, 20cm spacing → (6.9 / 0.20) + 1 = 35.5
        assert_close(StairsCalculations::number_of_transverse_bars(6.9, 20.0), 35.5, 1e-9);
    }

    #[test]
    fn total_steel_weight_is_sum_of_main_and_transverse() {
        assert_close(StairsCalculations::total_steel_weight_tonnes(1.0, 2.0), 3.0, 1e-9);
    }
}
