// حسابات مواد الجدار - Wall Materials Calculations
// Complete calculations for wall construction: bricks + mortar costs and quantities

use crate::types::{BrickType, WallType, MortarType, Cement, Sand};
use crate::calculations::{BrickCalculations, MortarCalculations};

pub struct WallMaterialsCalculations;

#[allow(dead_code)]
impl WallMaterialsCalculations {
    /// حساب حجم الطابوق الواحد - Calculate volume of one brick
    ///
    /// # Arguments
    /// * `brick` - Brick with dimensions in cm
    ///
    /// # Returns
    /// Volume of one brick in m³
    pub fn brick_volume_m3(brick: &BrickType) -> f64 {
        // Convert cm to meters and multiply
        let length_m = brick.length_cm / 100.0;
        let width_m = brick.width_cm / 100.0;
        let height_m = brick.height_cm / 100.0;

        length_m * width_m * height_m
    }

    /// حساب حجم المونة المطلوبة - Calculate mortar volume needed for wall
    /// Mortar volume based on vertical joint spacing ratio
    /// Mortar percentage = mortar_thickness / (brick_height + mortar_thickness)
    /// This ratio is constant regardless of wall thickness (single or double layer)
    ///
    /// # Arguments
    /// * `brick` - Brick specifications
    /// * `wall` - Wall type and thickness
    ///
    /// # Returns
    /// Volume of mortar needed per 1 m³ of wall in m³
    pub fn mortar_volume_per_m3(
        brick: &BrickType,
        wall: &WallType,
    ) -> f64 {
        // Mortar is distributed vertically (between brick rows)
        // Vertical spacing = brick_height + mortar_thickness
        let brick_height_m = brick.height_cm / 100.0;
        let mortar_thickness_m = wall.mortar_thickness_cm / 100.0;

        // Mortar percentage of total vertical space
        let mortar_percentage = mortar_thickness_m / (brick_height_m + mortar_thickness_m);

        // This percentage applies uniformly to 1 m³ of wall
        mortar_percentage
    }

    /// حساب التكلفة الكاملة لـ 1 م³ من الجدار - Calculate complete cost for 1 m³ of wall
    /// Includes: bricks + mortar + brick labor
    ///
    /// # Arguments
    /// * `brick` - Brick type with pricing and labor
    /// * `wall` - Wall type specifications
    /// * `mortar` - Mortar mix specifications
    /// * `cement` - Cement material with price
    /// * `sand` - Sand material with price
    ///
    /// # Returns
    /// Total cost in IQD for 1 m³ of wall (materials + labor)
    pub fn total_cost_per_m3_iqd(
        brick: &BrickType,
        wall: &WallType,
        mortar: &MortarType,
        cement: &Cement,
        sand: &Sand,
    ) -> f64 {
        let brick_cost = BrickCalculations::total_cost_per_m3_iqd(brick, wall);
        let mortar_volume = Self::mortar_volume_per_m3(brick, wall);
        let mortar_cost = MortarCalculations::material_cost_iqd(mortar, cement, sand, mortar_volume);

        brick_cost + mortar_cost
    }

    /// حساب تكلفة المواد فقط - Calculate material cost only (no labor)
    ///
    /// # Arguments
    /// * `brick` - Brick type with pricing
    /// * `wall` - Wall type specifications
    /// * `mortar` - Mortar mix specifications
    /// * `cement` - Cement material with price
    /// * `sand` - Sand material with price
    ///
    /// # Returns
    /// Total material cost in IQD for 1 m³ of wall (bricks + mortar, no labor)
    pub fn material_cost_per_m3_iqd(
        brick: &BrickType,
        wall: &WallType,
        mortar: &MortarType,
        cement: &Cement,
        sand: &Sand,
    ) -> f64 {
        let brick_material_cost = BrickCalculations::material_cost_per_m3_iqd(brick, wall);
        let mortar_volume = Self::mortar_volume_per_m3(brick, wall);
        let mortar_cost = MortarCalculations::material_cost_iqd(mortar, cement, sand, mortar_volume);

        brick_material_cost + mortar_cost
    }

    /// حساب تكلفة العمالة فقط - Calculate labor cost only
    ///
    /// # Arguments
    /// * `brick` - Brick type with worker pricing
    ///
    /// # Returns
    /// Labor cost in IQD for 1 m³ of wall
    pub fn labor_cost_per_m3_iqd(brick: &BrickType) -> f64 {
        brick.workers_price_iqd_per_m3
    }

    /// حساب الكميات المطلوبة - Calculate required quantities for wall
    ///
    /// # Arguments
    /// * `brick` - Brick specifications
    /// * `wall` - Wall type specifications
    /// * `mortar` - Mortar mix specifications
    /// * `cement` - Cement material specifications
    /// * `wall_volume_m3` - Total wall volume needed in m³
    ///
    /// # Returns
    /// Tuple of (bricks_qty, cement_bags_qty, sand_m3, mortar_volume_m3)
    pub fn material_quantities(
        brick: &BrickType,
        wall: &WallType,
        mortar: &MortarType,
        cement: &Cement,
        wall_volume_m3: f64,
    ) -> (f64, f64, f64, f64) {
        let bricks_per_m3_qty = BrickCalculations::bricks_per_cubic_meter_qty(brick, wall);
        let total_bricks = bricks_per_m3_qty * wall_volume_m3;

        let mortar_volume_per_m3 = Self::mortar_volume_per_m3(brick, wall);
        let total_mortar_volume = mortar_volume_per_m3 * wall_volume_m3;

        let cement_bags = MortarCalculations::cement_bags_needed_qty(mortar, cement, total_mortar_volume);
        let sand_volume = mortar.sand_volume_per_m3 * total_mortar_volume;

        (total_bricks, cement_bags, sand_volume, total_mortar_volume)
    }

    /// حساب تكلفة الجدار الكاملة - Calculate complete wall cost for any volume
    ///
    /// # Arguments
    /// * `brick` - Brick type
    /// * `wall` - Wall type
    /// * `mortar` - Mortar mix
    /// * `cement` - Cement material
    /// * `sand` - Sand material
    /// * `wall_volume_m3` - Wall volume in m³
    ///
    /// # Returns
    /// Tuple of (total_cost_iqd, material_cost_iqd, labor_cost_iqd)
    pub fn complete_wall_cost(
        brick: &BrickType,
        wall: &WallType,
        mortar: &MortarType,
        cement: &Cement,
        sand: &Sand,
        wall_volume_m3: f64,
    ) -> (f64, f64, f64) {
        let cost_per_m3 = Self::total_cost_per_m3_iqd(brick, wall, mortar, cement, sand);
        let material_per_m3 = Self::material_cost_per_m3_iqd(brick, wall, mortar, cement, sand);
        let labor_per_m3 = Self::labor_cost_per_m3_iqd(brick);

        let total_cost = cost_per_m3 * wall_volume_m3;
        let total_material_cost = material_per_m3 * wall_volume_m3;
        let total_labor_cost = labor_per_m3 * wall_volume_m3;

        (total_cost, total_material_cost, total_labor_cost)
    }
}
