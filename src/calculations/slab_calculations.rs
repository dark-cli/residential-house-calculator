// حسابات الأرضيات الخرسانية - Slab Calculations
// Calculate reinforcement steel requirements for concrete floor slabs

use crate::types::SlabConfig;

pub struct SlabCalculations;

#[allow(dead_code)]
impl SlabCalculations {
    /// حساب عدد الحديد في متر واحد - Calculate number of bars per meter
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

    /// حساب وزن الحديد لكل متر - Calculate bar weight per meter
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

    /// حساب الوزن الكلي للحديد في اتجاه واحد - Calculate total weight for one direction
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

    /// حساب إجمالي وزن الحديد للرقعة - Calculate total steel weight for slab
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

    /// حساب تفاصيل الحديد لكل اتجاه ولكل طبقة - Calculate detailed breakdown for each layer and direction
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
