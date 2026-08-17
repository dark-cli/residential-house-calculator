use crate::types::{BrickType, WallType};

pub struct BrickCalculator;

impl BrickCalculator {
    /// حساب عدد الطابوق في 1 م³ من الجدار - Calculate bricks per m³ of wall
    /// Using the method from the engineering textbook (التخمين)
    ///
    /// Formula: Bricks per m³ = 1 / (brick_length × brick_height_with_mortar × wall_thickness)
    /// All dimensions in meters
    /// Calculate wall thickness from brick dimensions
    /// Single layer: 1 × brick_width_cm
    /// Double layer: 2 × brick_width_cm + 1cm gap
    fn calculate_wall_thickness_cm(brick: &BrickType, wall: &WallType) -> f64 {
        match wall.wall_type {
            crate::types::WallVariant::Single => brick.width_cm,
            crate::types::WallVariant::Double => 2.0 * brick.width_cm + 1.0,
        }
    }

    pub fn bricks_per_cubic_meter(
        brick: &BrickType,
        wall: &WallType,
    ) -> f64 {
        // Convert brick dimensions from cm to meters
        let brick_length_m = brick.length_cm / 100.0;  // الطول - Length
        let brick_height_m = brick.height_cm / 100.0;  // الارتفاع - Height (always vertical)

        // Convert mortar thickness from cm to meters
        let mortar_m = wall.mortar_thickness_cm / 100.0;  // المونة - Mortar

        // Calculate wall thickness from brick width
        let wall_thickness_cm = Self::calculate_wall_thickness_cm(brick, wall);
        let wall_thickness_m = wall_thickness_cm / 100.0;  // السمك - Thickness

        // Apply mortar to height dimension only (mortar on upper face and sides)
        let effective_height_m = brick_height_m + mortar_m;

        // Formula: Bricks per m³ = 1 / (length × effective_height × wall_thickness)
        1.0 / (brick_length_m * effective_height_m * wall_thickness_m)
    }

    /// حساب سعر الطابوق الفعلي - Calculate effective brick price with damage percentage
    /// Formula: Effective Price = (Unit Price ÷ Bricks per Unit) × (1 + Damage% ÷ 100)
    /// Returns price in IQD
    pub fn effective_brick_price_iqd(brick: &BrickType) -> f64 {
        let price_per_brick_iqd = brick.price_iqd / brick.bricks_per_unit;
        let damage_multiplier = 1.0 + (brick.damage_percentage / 100.0);
        price_per_brick_iqd * damage_multiplier
    }

    /// حساب تكلفة الطابوق الكاملة لـ 1 م³ من الجدار - Calculate total brick cost for 1 m³ of wall
    /// Includes: brick material cost + worker labor cost
    /// Returns total cost in IQD
    pub fn total_cost_per_m3_iqd(
        brick: &BrickType,
        wall: &WallType,
    ) -> f64 {
        let bricks_needed = Self::bricks_per_cubic_meter(brick, wall);
        let brick_cost_per_brick_iqd = Self::effective_brick_price_iqd(brick);
        let material_cost_iqd = bricks_needed * brick_cost_per_brick_iqd;
        let labor_cost_iqd = brick.workers_price_iqd_per_m3;

        material_cost_iqd + labor_cost_iqd
    }
}
