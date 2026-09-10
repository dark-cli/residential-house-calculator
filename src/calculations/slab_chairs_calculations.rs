// Slab Chair Calculations
// Calculate concrete chairs (bottom support) and spacer chairs (layer separators)

use crate::types::{SlabConfig, SpacerChairsConfig};

pub struct SlabChairsCalculations;

#[allow(dead_code)]
impl SlabChairsCalculations {
    /// Calculate number of concrete chairs needed
    /// Formula: Number = Slab Area / (Spacing_X × Spacing_Y)
    ///
    /// # Arguments
    /// * `slab_area_m2` - Slab area in square meters
    /// * `spacing_x_m` - Spacing in X direction (meters)
    /// * `spacing_y_m` - Spacing in Y direction (meters)
    ///
    /// # Returns
    /// Number of concrete chairs needed
    pub fn concrete_chairs_quantity(slab_area_m2: f64, spacing_x_m: f64, spacing_y_m: f64) -> f64 {
        slab_area_m2 / (spacing_x_m * spacing_y_m)
    }

    /// Calculate total weight of concrete chairs
    /// Formula: Quantity × Weight per chair
    ///
    /// # Arguments
    /// * `quantity` - Number of chairs
    /// * `weight_per_chair_kg` - Weight of single chair in kg (typical: 3kg)
    ///
    /// # Returns
    /// Total weight in kg
    pub fn concrete_chairs_weight_kg(quantity: f64, weight_per_chair_kg: f64) -> f64 {
        quantity * weight_per_chair_kg
    }

    /// Calculate number of spacer chairs needed
    /// Formula: Number = Slab Area / (Spacing_X × Spacing_Y)
    /// (Usually same as concrete chairs)
    ///
    /// # Arguments
    /// * `slab_area_m2` - Slab area in square meters
    /// * `spacing_x_m` - Spacing in X direction (meters)
    /// * `spacing_y_m` - Spacing in Y direction (meters)
    ///
    /// # Returns
    /// Number of spacer chairs needed
    pub fn spacer_chairs_quantity(slab_area_m2: f64, spacing_x_m: f64, spacing_y_m: f64) -> f64 {
        slab_area_m2 / (spacing_x_m * spacing_y_m)
    }

    /// Calculate total weight of spacer chairs
    /// Formula: Quantity × Weight per chair
    ///
    /// # Arguments
    /// * `quantity` - Number of spacer chairs
    /// * `weight_per_chair_kg` - Weight of single spacer in kg
    ///
    /// # Returns
    /// Total weight in kg
    pub fn spacer_chairs_weight_kg(quantity: f64, weight_per_chair_kg: f64) -> f64 {
        quantity * weight_per_chair_kg
    }

    /// Calculate spacer chair weight based on rod properties
    /// Formula: Weight per meter (kg/m) × Rod length (m)
    ///
    /// # Arguments
    /// * `rod_diameter_mm` - Diameter of steel rod in mm
    /// * `rod_length_m` - Length of bent steel rod per chair in meters
    ///
    /// # Returns
    /// Weight per chair in kg
    pub fn spacer_weight_from_rod_properties(rod_diameter_mm: f64, rod_length_m: f64) -> f64 {
        let weight_per_meter = match rod_diameter_mm as i32 {
            6 => 0.222,
            8 => 0.395,
            10 => 0.617,
            12 => 0.888,
            16 => 1.579,
            20 => 2.466,
            25 => 3.853,
            32 => 6.313,
            _ => 0.395, // Default to 8mm
        };
        weight_per_meter * rod_length_m
    }

    /// Calculate total support system weight
    /// (concrete chairs + spacer chairs)
    ///
    /// # Arguments
    /// * `concrete_weight_kg` - Total concrete chairs weight
    /// * `spacer_weight_kg` - Total spacer chairs weight
    ///
    /// # Returns
    /// Total support system weight in kg
    pub fn total_support_system_weight_kg(concrete_weight_kg: f64, spacer_weight_kg: f64) -> f64 {
        concrete_weight_kg + spacer_weight_kg
    }

    /// Calculate support system weight per m²
    ///
    /// # Arguments
    /// * `total_weight_kg` - Total system weight
    /// * `slab_area_m2` - Slab area
    ///
    /// # Returns
    /// Weight per square meter (kg/m²)
    pub fn support_weight_per_m2(total_weight_kg: f64, slab_area_m2: f64) -> f64 {
        total_weight_kg / slab_area_m2
    }

    /// Complete chair calculations for a slab
    /// Returns: (concrete_quantity, concrete_weight_kg, spacer_quantity, spacer_weight_kg, total_weight_kg, weight_per_m2)
    pub fn calculate_complete_chair_system(
        slab: &SlabConfig,
        slab_area_m2: f64,
    ) -> Option<(f64, f64, f64, f64, f64, f64)> {
        // Check if chair configs exist
        let concrete_config = slab.concrete_chairs.as_ref()?;
        let spacer_config = slab.spacer_chairs.as_ref()?;

        let concrete_spacing_x = concrete_config.get_spacing_x_m();
        let concrete_spacing_y = concrete_config.get_spacing_y_m();

        // Calculate concrete chairs
        let concrete_qty = Self::concrete_chairs_quantity(slab_area_m2, concrete_spacing_x, concrete_spacing_y);
        let concrete_weight = Self::concrete_chairs_weight_kg(concrete_qty, concrete_config.weight_per_chair_kg);

        // Calculate spacer chairs
        let spacer_spacing_x = spacer_config.get_spacing_x_m();
        let spacer_spacing_y = spacer_config.get_spacing_y_m();
        let spacer_qty = Self::spacer_chairs_quantity(slab_area_m2, spacer_spacing_x, spacer_spacing_y);

        let spacer_weight_per_chair = spacer_config.calculate_weight_per_chair_kg();
        let spacer_weight = Self::spacer_chairs_weight_kg(spacer_qty, spacer_weight_per_chair);

        // Calculate totals
        let total_weight = Self::total_support_system_weight_kg(concrete_weight, spacer_weight);
        let weight_per_m2 = Self::support_weight_per_m2(total_weight, slab_area_m2);

        Some((concrete_qty, concrete_weight, spacer_qty, spacer_weight, total_weight, weight_per_m2))
    }

    /// Detailed breakdown of spacer chair specifications
    pub fn spacer_chair_specifications(spacer_config: &SpacerChairsConfig) -> String {
        format!(
            "Rod: {}mm, Length: {}m, Bend height: {}mm, Weight/chair: {:.2}kg",
            spacer_config.rod_diameter_mm,
            spacer_config.rod_length_m,
            spacer_config.bend_height_mm,
            spacer_config.calculate_weight_per_chair_kg()
        )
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
    fn chair_quantity_from_area_and_grid_spacing() {
        // 100 m² area, 1m × 1m grid → 100 chairs
        assert_eq!(SlabChairsCalculations::concrete_chairs_quantity(100.0, 1.0, 1.0), 100.0);
        // 100 m² area, 0.5m × 0.5m grid → 400 chairs
        assert_eq!(SlabChairsCalculations::concrete_chairs_quantity(100.0, 0.5, 0.5), 400.0);
    }

    #[test]
    fn chair_weight_multiplies_quantity_and_unit_weight() {
        assert_eq!(SlabChairsCalculations::concrete_chairs_weight_kg(100.0, 3.0), 300.0);
    }

    #[test]
    fn spacer_weight_from_rod_uses_diameter_table() {
        // 12mm rod × 1.0m long → 0.888 kg/m × 1.0 = 0.888
        let w = SlabChairsCalculations::spacer_weight_from_rod_properties(12.0, 1.0);
        assert_close(w, 0.888, 1e-6);
    }

    #[test]
    fn spacer_weight_defaults_to_8mm_for_unknown_diameter() {
        // Unknown 14mm → falls back to 8mm rate 0.395
        let w = SlabChairsCalculations::spacer_weight_from_rod_properties(14.0, 2.0);
        assert_close(w, 0.395 * 2.0, 1e-9);
    }

    #[test]
    fn total_support_weight_sums_concrete_and_spacer() {
        assert_eq!(SlabChairsCalculations::total_support_system_weight_kg(30.0, 20.0), 50.0);
    }

    #[test]
    fn support_weight_per_m2_divides_by_area() {
        assert_eq!(SlabChairsCalculations::support_weight_per_m2(100.0, 20.0), 5.0);
    }
}
