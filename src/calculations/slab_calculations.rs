// Slab Calculations
// Calculate reinforcement steel requirements for concrete floor slabs

use crate::types::SlabConfig;

pub struct SlabCalculations;

#[allow(dead_code)]
impl SlabCalculations {
    /// Calculate number of bars per meter
    /// Formula: Number of bars = 100 / spacing_cm (or 1000mm / spacing_mm)
    ///
    /// # Arguments
    /// * `spacing_cm` - Spacing between bars in centimeters
    ///
    /// # Returns
    /// Number of bars per 1 meter
    pub fn bars_per_meter(spacing_cm: f64) -> f64 {
        100.0 / spacing_cm
    }

    /// Calculate bar weight per meter
    /// Formula: Weight (kg/m) = D² / 162, where D is diameter in mm
    ///
    /// # Arguments
    /// * `bar_diameter_mm` - Bar diameter in millimeters
    ///
    /// # Returns
    /// Weight in kg per meter (converted to tonnes)
    pub fn bar_weight_per_meter_tonnes(bar_diameter_mm: f64) -> f64 {
        let weight_kg_per_m = (bar_diameter_mm * bar_diameter_mm) / 162.0;
        weight_kg_per_m / 1000.0  // Convert kg to tonnes
    }

    /// Calculate total weight for one direction
    /// Formula: Weight = bars_per_meter × bar_length × bar_weight_per_meter × slab_area
    /// Since bar_length = 1m, we multiply: bars_per_meter × bar_weight_per_meter × slab_area
    ///
    /// # Arguments
    /// * `spacing_cm` - Bar spacing in centimeters
    /// * `bar_diameter_mm` - Bar diameter in millimeters
    /// * `slab_area_m2` - Slab area in square meters
    ///
    /// # Returns
    /// Total steel weight in tonnes for this direction
    pub fn steel_weight_for_direction_tonnes(
        spacing_cm: f64,
        bar_diameter_mm: f64,
        slab_area_m2: f64,
    ) -> f64 {
        let bars = Self::bars_per_meter(spacing_cm);
        let weight_per_meter = Self::bar_weight_per_meter_tonnes(bar_diameter_mm);
        // bars × 1m length × weight_per_meter × slab_area
        bars * weight_per_meter * slab_area_m2
    }

    /// Calculate total steel weight for slab
    /// Sums all layers and both directions (short and long)
    ///
    /// # Arguments
    /// * `slab` - Slab configuration
    /// * `slab_area_m2` - Slab area in square meters
    ///
    /// # Returns
    /// Total steel weight in tonnes for entire slab
    pub fn total_steel_weight_tonnes(slab: &SlabConfig, slab_area_m2: f64) -> f64 {
        let mut total_weight = 0.0;
        let layers = slab.get_layers();

        for layer in layers.iter() {
            // Short direction steel
            let short_weight = Self::steel_weight_for_direction_tonnes(
                layer.short_direction_spacing_cm,
                layer.bar_diameter_mm,
                slab_area_m2,
            );

            // Long direction steel
            let long_weight = Self::steel_weight_for_direction_tonnes(
                layer.long_direction_spacing_cm,
                layer.bar_diameter_mm,
                slab_area_m2,
            );

            total_weight += short_weight + long_weight;
        }

        total_weight
    }

    /// Calculate detailed breakdown for each layer and direction
    /// Returns a vector of (layer_index, direction, diameter_mm, spacing_cm, bars_per_meter, weight_tonnes)
    pub fn steel_breakdown(
        slab: &SlabConfig,
        slab_area_m2: f64,
    ) -> Vec<(usize, String, f64, f64, f64, f64)> {
        let mut breakdown = Vec::new();
        let layers = slab.get_layers();

        for (layer_idx, layer) in layers.iter().enumerate() {
            // Short direction
            let short_bars = Self::bars_per_meter(layer.short_direction_spacing_cm);
            let short_weight = Self::steel_weight_for_direction_tonnes(
                layer.short_direction_spacing_cm,
                layer.bar_diameter_mm,
                slab_area_m2,
            );
            breakdown.push((
                layer_idx,
                "Short (X)".to_string(),
                layer.bar_diameter_mm,
                layer.short_direction_spacing_cm,
                short_bars,
                short_weight,
            ));

            // Long direction
            let long_bars = Self::bars_per_meter(layer.long_direction_spacing_cm);
            let long_weight = Self::steel_weight_for_direction_tonnes(
                layer.long_direction_spacing_cm,
                layer.bar_diameter_mm,
                slab_area_m2,
            );
            breakdown.push((
                layer_idx,
                "Long (Y)".to_string(),
                layer.bar_diameter_mm,
                layer.long_direction_spacing_cm,
                long_bars,
                long_weight,
            ));
        }

        breakdown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ConcreteMixType, RebarLayer, SlabConfig};

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() < tolerance,
            "expected {}, got {} (tolerance {})", expected, actual, tolerance
        );
    }

    fn slab_template(bar_diameter_mm: f64, spacing_cm: f64, num_layers: usize) -> SlabConfig {
        SlabConfig {
            name: "test".into(),
            tag: "test".into(),
            parent: None,
            thickness_cm: 20.0,
            layers: Vec::new(),
            bar_diameter_mm: Some(bar_diameter_mm),
            spacing_cm: Some(spacing_cm),
            number_of_layers: Some(num_layers),
            concrete_chairs: None,
            spacer_chairs: None,
            concrete_mix_type: ConcreteMixType::C30,
            slab_type: None,
            area_m2: None,
            floor_index: None,
        }
    }

    #[test]
    fn bars_per_meter_at_20cm_spacing() {
        assert_close(SlabCalculations::bars_per_meter(20.0), 5.0, 1e-9);
    }

    #[test]
    fn bar_weight_uses_d_squared_over_162_in_tonnes() {
        // 12mm bar: (144/162) kg/m = 0.888888 kg/m = 0.000889 t/m
        assert_close(SlabCalculations::bar_weight_per_meter_tonnes(12.0), 144.0 / 162.0 / 1000.0, 1e-9);
    }

    #[test]
    fn steel_weight_for_direction_scales_with_area() {
        // 12mm @ 20cm on 100 m²: 5 bars/m × 0.000889 t/m × 100 = 0.4444 t
        let w = SlabCalculations::steel_weight_for_direction_tonnes(20.0, 12.0, 100.0);
        assert_close(w, 5.0 * (144.0 / 162.0 / 1000.0) * 100.0, 1e-9);
    }

    #[test]
    fn total_steel_weight_covers_both_directions_and_all_layers() {
        // Simplified: 12mm @ 20cm, 2 layers, 160 m² area
        // Per layer: short + long = 2 × steel_weight_for_direction
        // Total: 2 layers × 2 directions × steel_weight_for_direction
        let slab = slab_template(12.0, 20.0, 2);
        let area = 160.0;
        let one_dir = SlabCalculations::steel_weight_for_direction_tonnes(20.0, 12.0, area);
        let total = SlabCalculations::total_steel_weight_tonnes(&slab, area);
        assert_close(total, 4.0 * one_dir, 1e-9);
    }

    #[test]
    fn total_steel_weight_defaults_to_two_layers_when_unspecified() {
        // number_of_layers = None → get_layers defaults to 2
        let mut slab = slab_template(12.0, 20.0, 2);
        slab.number_of_layers = None;
        let area = 100.0;
        let expected = 2.0 * 2.0 * SlabCalculations::steel_weight_for_direction_tonnes(20.0, 12.0, area);
        assert_close(SlabCalculations::total_steel_weight_tonnes(&slab, area), expected, 1e-9);
    }

    #[test]
    fn total_steel_weight_uses_explicit_layers_when_present() {
        let slab = SlabConfig {
            name: "test".into(),
            tag: "test".into(),
            parent: None,
            thickness_cm: 20.0,
            layers: vec![RebarLayer {
                bar_diameter_mm: 10.0,
                short_direction_spacing_cm: 15.0,
                long_direction_spacing_cm: 25.0,
            }],
            bar_diameter_mm: None,
            spacing_cm: None,
            number_of_layers: None,
            concrete_chairs: None,
            spacer_chairs: None,
            concrete_mix_type: ConcreteMixType::C30,
            slab_type: None,
            area_m2: None,
            floor_index: None,
        };
        let area = 100.0;
        let short = SlabCalculations::steel_weight_for_direction_tonnes(15.0, 10.0, area);
        let long = SlabCalculations::steel_weight_for_direction_tonnes(25.0, 10.0, area);
        assert_close(SlabCalculations::total_steel_weight_tonnes(&slab, area), short + long, 1e-9);
    }
}
