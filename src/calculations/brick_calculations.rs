// Brick Calculations
// Calculations specific to bricks: quantity per m³, pricing, labor costs

use crate::types::{BrickType, WallType};

pub struct BrickCalculations;

#[allow(dead_code)]
impl BrickCalculations {
    /// Calculate bricks per m³ of wall
    /// Using the method from the engineering textbook ()
    ///
    /// Formula: Bricks per m³ = 1 / (brick_length_m × (brick_height_m + mortar_m) × wall_thickness_m)
    ///
    /// # Arguments
    /// * `brick` - Brick specifications with dimensions in cm
    /// * `wall` - Wall type with thickness and mortar thickness in cm
    ///
    /// # Returns
    /// Number of bricks needed per 1 m³ of wall
    /// Calculate wall thickness from brick dimensions
    /// Single layer: 1 × brick_width_cm
    /// Double layer: 2 × brick_width_cm (no gap between layers)
    fn calculate_wall_thickness_cm(brick: &BrickType, wall: &WallType) -> f64 {
        match wall.wall_type {
            crate::types::WallVariant::Single => brick.width_cm,
            crate::types::WallVariant::Double => 2.0 * brick.width_cm,
        }
    }

    pub fn bricks_per_cubic_meter_qty(
        brick: &BrickType,
        wall: &WallType,
    ) -> f64 {
        // Convert brick dimensions from cm to meters
        let brick_length_m = brick.length_cm / 100.0;        // Length
        let brick_height_m = brick.height_cm / 100.0;        // Height (always vertical)

        // Convert mortar thickness from cm to meters
        let mortar_thickness_m = wall.mortar_thickness_cm / 100.0;  // Mortar

        // Calculate wall thickness from brick width
        let wall_thickness_cm = Self::calculate_wall_thickness_cm(brick, wall);
        let wall_thickness_m = wall_thickness_cm / 100.0;    // Wall Thickness

        // Apply mortar to height dimension only (mortar on upper face and sides)
        let effective_height_m = brick_height_m + mortar_thickness_m;

        // Formula: Bricks per m³ = 1 / (length × effective_height × wall_thickness)
        1.0 / (brick_length_m * effective_height_m * wall_thickness_m)
    }

    /// Calculate effective brick price with damage percentage
    /// Formula: Effective Price per brick = (Unit Price ÷ Bricks per Unit) × (1 + Damage% ÷ 100)
    ///
    /// # Arguments
    /// * `brick` - Brick with price_iqd and damage_percentage
    ///
    /// # Returns
    /// Effective price per brick in IQD, accounting for waste/damage during work
    pub fn effective_brick_price_iqd(brick: &BrickType) -> f64 {
        let price_per_brick_iqd = brick.price_iqd / brick.bricks_per_unit;
        let damage_multiplier = 1.0 + (brick.damage_percentage / 100.0);
        price_per_brick_iqd * damage_multiplier
    }

    /// Calculate total brick cost for 1 m³ of wall
    /// Includes: brick material cost + worker labor cost
    ///
    /// # Arguments
    /// * `brick` - Brick type with pricing and worker cost
    /// * `wall` - Wall type specifications
    ///
    /// # Returns
    /// Total cost in IQD (materials + labor) for 1 m³ of wall
    pub fn total_cost_per_m3_iqd(
        brick: &BrickType,
        wall: &WallType,
    ) -> f64 {
        let bricks_needed_qty = Self::bricks_per_cubic_meter_qty(brick, wall);
        let brick_cost_per_brick_iqd = Self::effective_brick_price_iqd(brick);
        let material_cost_iqd = bricks_needed_qty * brick_cost_per_brick_iqd;
        let labor_cost_iqd = brick.workers_price_iqd_per_m3;

        material_cost_iqd + labor_cost_iqd
    }

    /// Calculate brick material cost only (no labor)
    ///
    /// # Arguments
    /// * `brick` - Brick type with pricing
    /// * `wall` - Wall type specifications
    ///
    /// # Returns
    /// Material cost in IQD for 1 m³ of wall (excluding labor)
    pub fn material_cost_per_m3_iqd(
        brick: &BrickType,
        wall: &WallType,
    ) -> f64 {
        let bricks_needed_qty = Self::bricks_per_cubic_meter_qty(brick, wall);
        let brick_cost_per_brick_iqd = Self::effective_brick_price_iqd(brick);
        bricks_needed_qty * brick_cost_per_brick_iqd
    }

    /// Calculate labor cost only
    ///
    /// # Arguments
    /// * `brick` - Brick type (for workers_price_iqd_per_m3)
    ///
    /// # Returns
    /// Labor cost in IQD for 1 m³ of wall
    pub fn labor_cost_per_m3_iqd(brick: &BrickType) -> f64 {
        brick.workers_price_iqd_per_m3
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

    fn wall(variant: WallVariant) -> WallType {
        WallType {
            name: "".into(),
            description: "".into(),
            wall_type: variant,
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
    fn effective_price_adds_damage_multiplier() {
        // 3 250 000 / 17600 = ~184.66 IQD/brick; ×1.05 = ~193.89
        let p = BrickCalculations::effective_brick_price_iqd(&brick());
        assert_close(p, (3_250_000.0 / 17_600.0) * 1.05, 1e-6);
    }

    #[test]
    fn bricks_per_m3_double_layer_is_half_of_single_layer() {
        // wall thickness for double is 2×width, so bricks needed halves
        let single = BrickCalculations::bricks_per_cubic_meter_qty(&brick(), &wall(WallVariant::Single));
        let double = BrickCalculations::bricks_per_cubic_meter_qty(&brick(), &wall(WallVariant::Double));
        assert_close(single / double, 2.0, 1e-9);
    }

    #[test]
    fn total_cost_per_m3_includes_material_and_labor() {
        let b = brick();
        let w = wall(WallVariant::Double);
        let material = BrickCalculations::material_cost_per_m3_iqd(&b, &w);
        let labor = BrickCalculations::labor_cost_per_m3_iqd(&b);
        let total = BrickCalculations::total_cost_per_m3_iqd(&b, &w);
        assert_close(total, material + labor, 1e-6);
    }

    #[test]
    fn labor_cost_returns_worker_price_field() {
        let b = brick();
        assert_eq!(BrickCalculations::labor_cost_per_m3_iqd(&b), 50_000.0);
    }
}
