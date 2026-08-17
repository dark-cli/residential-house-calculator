// حسابات المونة - Mortar Calculations
// Calculations for mortar: cost per m³, material quantities, pricing

use crate::types::{MortarType, MaterialProduct};

pub struct MortarCalculations;

impl MortarCalculations {
    /// حساب عدد أكياس الاسمنت المطلوبة - Calculate cement bags needed for mortar
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix with cement volume per m³
    /// * `cement` - Cement material with density and bag weight
    /// * `mortar_volume_m3` - Volume of mortar needed in m³
    ///
    /// # Returns
    /// Number of cement bags needed (rounded up)
    pub fn cement_bags_needed_qty(
        mortar: &MortarType,
        cement: &MaterialProduct,
        mortar_volume_m3: f64,
    ) -> f64 {
        // Get cement volume needed
        let cement_volume_m3 = mortar.cement_volume_per_m3 * mortar_volume_m3;

        // Get cement density (kg/m³)
        let cement_density_kg_per_m3 = cement.density_kg_per_m3.unwrap_or(1400.0);

        // Convert volume to weight: volume_m³ × density_kg/m³
        let cement_weight_kg = cement_volume_m3 * cement_density_kg_per_m3;

        // Get weight per bag
        let weight_per_bag_kg = cement.weight_per_bag_kg.unwrap_or(50.0);

        // Calculate number of bags (round up for safety)
        (cement_weight_kg / weight_per_bag_kg).ceil()
    }

    /// حساب تكلفة الاسمنت - Calculate cement cost for mortar
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix with cement volume per m³
    /// * `cement` - Cement material with price and density
    /// * `mortar_volume_m3` - Volume of mortar needed in m³
    ///
    /// # Returns
    /// Total cement cost in IQD
    pub fn cement_cost_iqd(
        mortar: &MortarType,
        cement: &MaterialProduct,
        mortar_volume_m3: f64,
    ) -> f64 {
        let bags_needed = Self::cement_bags_needed_qty(mortar, cement, mortar_volume_m3);
        bags_needed * cement.price_iqd
    }

    /// حساب تكلفة الرمل - Calculate sand cost for mortar
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix with sand volume per m³
    /// * `sand` - Sand material with price per m³
    /// * `mortar_volume_m3` - Volume of mortar needed in m³
    ///
    /// # Returns
    /// Total sand cost in IQD
    pub fn sand_cost_iqd(
        mortar: &MortarType,
        sand: &MaterialProduct,
        mortar_volume_m3: f64,
    ) -> f64 {
        // Get sand volume needed (already in m³ per m³ of mortar)
        let sand_volume_m3 = mortar.sand_volume_per_m3 * mortar_volume_m3;

        // Calculate cost: volume × price per m³
        sand_volume_m3 * sand.price_iqd
    }

    /// حساب التكلفة الكاملة لمواد المونة - Calculate total material cost for mortar
    /// Includes: cement + sand only (water is typically not costed or very cheap)
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix specifications
    /// * `cement` - Cement material with price and density
    /// * `sand` - Sand material with price
    /// * `mortar_volume_m3` - Volume of mortar needed in m³
    ///
    /// # Returns
    /// Total material cost in IQD for the specified mortar volume
    pub fn material_cost_iqd(
        mortar: &MortarType,
        cement: &MaterialProduct,
        sand: &MaterialProduct,
        mortar_volume_m3: f64,
    ) -> f64 {
        let cement_cost = Self::cement_cost_iqd(mortar, cement, mortar_volume_m3);
        let sand_cost = Self::sand_cost_iqd(mortar, sand, mortar_volume_m3);

        cement_cost + sand_cost
    }

    /// حساب تكلفة المونة لـ 1 م³ - Calculate cost per unit volume (1 m³)
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix specifications
    /// * `cement` - Cement material with price and density
    /// * `sand` - Sand material with price
    ///
    /// # Returns
    /// Cost per 1 m³ of mortar in IQD
    pub fn cost_per_m3_iqd(
        mortar: &MortarType,
        cement: &MaterialProduct,
        sand: &MaterialProduct,
    ) -> f64 {
        Self::material_cost_iqd(mortar, cement, sand, 1.0)
    }

    /// حساب تكلفة الاسمنت فقط لـ 1 م³ - Calculate cement cost per unit volume (1 m³)
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix specifications
    /// * `cement` - Cement material with price and density
    ///
    /// # Returns
    /// Cement cost per 1 m³ of mortar in IQD
    pub fn cement_cost_per_m3_iqd(
        mortar: &MortarType,
        cement: &MaterialProduct,
    ) -> f64 {
        Self::cement_cost_iqd(mortar, cement, 1.0)
    }

    /// حساب تكلفة الرمل فقط لـ 1 م³ - Calculate sand cost per unit volume (1 m³)
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix specifications
    /// * `sand` - Sand material with price
    ///
    /// # Returns
    /// Sand cost per 1 m³ of mortar in IQD
    pub fn sand_cost_per_m3_iqd(
        mortar: &MortarType,
        sand: &MaterialProduct,
    ) -> f64 {
        Self::sand_cost_iqd(mortar, sand, 1.0)
    }

    /// حساب الكميات المطلوبة - Calculate material quantities for mortar
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix specifications
    /// * `cement` - Cement material with density
    /// * `mortar_volume_m3` - Volume of mortar needed
    ///
    /// # Returns
    /// Tuple of (cement_bags_qty, sand_m3)
    pub fn material_quantities(
        mortar: &MortarType,
        cement: &MaterialProduct,
        mortar_volume_m3: f64,
    ) -> (f64, f64) {
        let cement_bags = Self::cement_bags_needed_qty(mortar, cement, mortar_volume_m3);
        let sand_m3 = mortar.sand_volume_per_m3 * mortar_volume_m3;

        (cement_bags, sand_m3)
    }
}
