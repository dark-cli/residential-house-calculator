// Formwork/Shuttering Calculations
// Calculate formwork area and labor costs for concrete slabs

pub struct FormworkCalculations;

#[allow(dead_code)]
impl FormworkCalculations {
    /// Calculate formwork area for a slab
    /// Formula: Slab Area + (Thickness × Height)
    ///
    /// # Arguments
    /// * `slab_area_m2` - Slab area in square meters
    /// * `thickness_cm` - Slab thickness in centimeters
    /// * `height_m` - Slab height/support height in meters
    ///
    /// # Returns
    /// Formwork area in square meters
    pub fn formwork_area_m2(slab_area_m2: f64, thickness_cm: f64, height_m: f64) -> f64 {
        let thickness_m = thickness_cm / 100.0;
        slab_area_m2 + (thickness_m * height_m)
    }

    /// Calculate formwork labor cost
    /// Formula: Formwork Area × Labor Cost per m²
    ///
    /// # Arguments
    /// * `formwork_area_m2` - Total formwork area in m²
    /// * `labor_cost_iqd_per_m2` - Labor cost per square meter
    ///
    /// # Returns
    /// Total formwork labor cost in IQD
    pub fn formwork_labor_cost_iqd(formwork_area_m2: f64, labor_cost_iqd_per_m2: f64) -> f64 {
        formwork_area_m2 * labor_cost_iqd_per_m2
    }

    /// Calculate formwork labor with wall beam deduction
    /// Note: Wall beam sections will be subtracted when wall beam calculator is integrated
    /// For now, this is a placeholder for the wall beam deduction logic
    ///
    /// # Arguments
    /// * `formwork_area_m2` - Total formwork area
    /// * `wall_beam_area_m2` - Area of wall beams (to be subtracted)
    /// * `labor_cost_iqd_per_m2` - Labor cost per m²
    ///
    /// # Returns
    /// Adjusted formwork labor cost (accounting for wall beams)
    pub fn formwork_labor_cost_with_wall_deduction(
        formwork_area_m2: f64,
        wall_beam_area_m2: f64,
        labor_cost_iqd_per_m2: f64,
    ) -> f64 {
        let adjusted_area = formwork_area_m2 - wall_beam_area_m2;
        Self::formwork_labor_cost_iqd(adjusted_area, labor_cost_iqd_per_m2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formwork_area_adds_edge_allowance() {
        // 160 m² slab, 20cm thick, 3.0m height: 160 + 0.20 × 3.0 = 160.6
        assert_eq!(FormworkCalculations::formwork_area_m2(160.0, 20.0, 3.0), 160.6);
    }

    #[test]
    fn labor_cost_multiplies_area_by_rate() {
        assert_eq!(FormworkCalculations::formwork_labor_cost_iqd(100.0, 15_000.0), 1_500_000.0);
    }

    #[test]
    fn labor_cost_with_wall_deduction_subtracts_before_costing() {
        // (100 - 20) × 15 000 = 1 200 000
        let cost = FormworkCalculations::formwork_labor_cost_with_wall_deduction(100.0, 20.0, 15_000.0);
        assert_eq!(cost, 1_200_000.0);
    }
}
