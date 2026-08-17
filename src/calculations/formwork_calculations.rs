// حسابات الحدادة - Formwork/Shuttering Calculations
// Calculate formwork area and labor costs for concrete slabs

pub struct FormworkCalculations;

#[allow(dead_code)]
impl FormworkCalculations {
    /// حساب مساحة الحدادة - Calculate formwork area for a slab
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

    /// حساب تكلفة عمالة الحدادة - Calculate formwork labor cost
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

    /// حساب تكلفة عمالة الحدادة مع الخصم للجدران - Calculate formwork labor with wall beam deduction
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
