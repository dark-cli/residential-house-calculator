// Wall Materials Calculations
// Complete calculations for wall construction: bricks + mortar costs and quantities

use crate::types::{BrickType, WallType, MortarType, Cement, Sand};
use crate::calculations::{BrickCalculations, MortarCalculations};

pub struct WallMaterialsCalculations;

#[allow(dead_code)]
impl WallMaterialsCalculations {
    /// Calculate volume of one brick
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

    /// Calculate mortar volume needed for wall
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

    /// Calculate complete cost for 1 m³ of wall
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

    /// Calculate material cost only (no labor)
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

    /// Calculate labor cost only
    ///
    /// # Arguments
    /// * `brick` - Brick type with worker pricing
    ///
    /// # Returns
    /// Labor cost in IQD for 1 m³ of wall
    pub fn labor_cost_per_m3_iqd(brick: &BrickType) -> f64 {
        brick.workers_price_iqd_per_m3
    }

    /// Calculate required quantities for wall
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

    /// Calculate complete wall cost for any volume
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::WallVariant;

    fn brick() -> BrickType {
        BrickType {
            tag: "grade_a".into(),
            name: "Grade A".into(),
            description: "".into(),
            height_cm: 7.5,
            length_cm: 24.0,
            width_cm: 11.5,
            damage_percentage: 5.0,
            price_iqd: 3_250_000.0,
            bricks_per_unit: 17600.0,
            workers_price_iqd_per_m3: 50_000.0,
        }
    }

    fn wall() -> WallType {
        WallType {
            name: "".into(),
            description: "".into(),
            wall_type: WallVariant::Double,
            thickness_cm: None,
            mortar_thickness_cm: 1.5,
        }
    }

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() < tolerance,
            "expected {}, got {} (tolerance {})", expected, actual, tolerance
        );
    }

    #[test]
    fn brick_volume_uses_all_three_dimensions_in_meters() {
        // 7.5 × 24 × 11.5 cm = 0.075 × 0.24 × 0.115 = 0.00207 m³
        let v = WallMaterialsCalculations::brick_volume_m3(&brick());
        assert_close(v, 0.075 * 0.24 * 0.115, 1e-9);
    }

    #[test]
    fn mortar_volume_per_m3_uses_vertical_ratio() {
        // 7.5cm brick + 1.5cm mortar → mortar fraction = 1.5 / (7.5 + 1.5) = 0.1667
        let v = WallMaterialsCalculations::mortar_volume_per_m3(&brick(), &wall());
        assert_close(v, 1.5 / (7.5 + 1.5), 1e-9);
    }

    #[test]
    fn mortar_volume_is_the_same_for_single_and_double() {
        // Mortar percentage is based on vertical joint only, not wall thickness
        let mut w = wall();
        w.wall_type = WallVariant::Single;
        let single = WallMaterialsCalculations::mortar_volume_per_m3(&brick(), &w);
        w.wall_type = WallVariant::Double;
        let double = WallMaterialsCalculations::mortar_volume_per_m3(&brick(), &w);
        assert_close(single, double, 1e-9);
    }
}
