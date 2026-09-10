// Mortar Calculations
// Calculations for mortar: cost per m³, material quantities, pricing

use crate::types::{MortarType, Cement, Sand};

pub struct MortarCalculations;

#[allow(dead_code)]
impl MortarCalculations {
    /// Calculate cement bags needed for mortar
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
        cement: &Cement,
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

    /// Calculate cement cost for mortar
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
        cement: &Cement,
        mortar_volume_m3: f64,
    ) -> f64 {
        let bags_needed = Self::cement_bags_needed_qty(mortar, cement, mortar_volume_m3);
        bags_needed * cement.price_iqd
    }

    /// Calculate sand cost for mortar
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
        sand: &Sand,
        mortar_volume_m3: f64,
    ) -> f64 {
        // Get sand volume needed (already in m³ per m³ of mortar)
        let sand_volume_m3 = mortar.sand_volume_per_m3 * mortar_volume_m3;

        // Calculate cost: volume × price per m³
        sand_volume_m3 * sand.price_iqd
    }

    /// Calculate total material cost for mortar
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
        cement: &Cement,
        sand: &Sand,
        mortar_volume_m3: f64,
    ) -> f64 {
        let cement_cost = Self::cement_cost_iqd(mortar, cement, mortar_volume_m3);
        let sand_cost = Self::sand_cost_iqd(mortar, sand, mortar_volume_m3);

        cement_cost + sand_cost
    }

    /// Calculate cost per unit volume (1 m³)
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
        cement: &Cement,
        sand: &Sand,
    ) -> f64 {
        Self::material_cost_iqd(mortar, cement, sand, 1.0)
    }

    /// Calculate cement cost per unit volume (1 m³)
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix specifications
    /// * `cement` - Cement material with price and density
    ///
    /// # Returns
    /// Cement cost per 1 m³ of mortar in IQD
    pub fn cement_cost_per_m3_iqd(
        mortar: &MortarType,
        cement: &Cement,
    ) -> f64 {
        Self::cement_cost_iqd(mortar, cement, 1.0)
    }

    /// Calculate sand cost per unit volume (1 m³)
    ///
    /// # Arguments
    /// * `mortar` - Mortar mix specifications
    /// * `sand` - Sand material with price
    ///
    /// # Returns
    /// Sand cost per 1 m³ of mortar in IQD
    pub fn sand_cost_per_m3_iqd(
        mortar: &MortarType,
        sand: &Sand,
    ) -> f64 {
        Self::sand_cost_iqd(mortar, sand, 1.0)
    }

    /// Calculate material quantities for mortar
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
        cement: &Cement,
        mortar_volume_m3: f64,
    ) -> (f64, f64) {
        let cement_bags = Self::cement_bags_needed_qty(mortar, cement, mortar_volume_m3);
        let sand_m3 = mortar.sand_volume_per_m3 * mortar_volume_m3;

        (cement_bags, sand_m3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mortar() -> MortarType {
        MortarType {
            name: "".into(),
            description: "".into(),
            mix_type: "standard".into(),
            cement_ratio_parts: 1.0,
            sand_ratio_parts: 3.0,
            water_ratio_parts: 0.75,
            cement_volume_per_m3: 0.333,
            sand_volume_per_m3: 1.0,
            water_volume_per_m3: 0.10,
        }
    }

    fn cement() -> Cement {
        Cement {
            tag: "portland_50kg".into(),
            name: "".into(),
            description: "".into(),
            price_iqd: 5_000.0,
            unit: "bag".into(),
            weight_per_bag_kg: Some(50.0),
            density_kg_per_m3: Some(1400.0),
        }
    }

    fn sand() -> Sand {
        Sand {
            tag: "fine_sand".into(),
            name: "".into(),
            description: "".into(),
            price_iqd: 25_000.0,
            unit: "m³".into(),
            density_kg_per_m3: Some(1600.0),
        }
    }

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() < tolerance,
            "expected {}, got {} (tolerance {})", expected, actual, tolerance
        );
    }

    #[test]
    fn cement_bags_needed_rounds_up() {
        // 1 m³ mortar × 0.333 m³ cement × 1400 kg/m³ = 466.2 kg / 50 = 9.324 → ceil = 10 bags
        let bags = MortarCalculations::cement_bags_needed_qty(&mortar(), &cement(), 1.0);
        assert_eq!(bags, 10.0);
    }

    #[test]
    fn cement_cost_scales_with_bags_price() {
        let cost = MortarCalculations::cement_cost_iqd(&mortar(), &cement(), 1.0);
        // 10 bags × 5000 IQD = 50 000
        assert_close(cost, 50_000.0, 1e-9);
    }

    #[test]
    fn sand_cost_uses_mortar_ratio_and_unit_price() {
        // 1 m³ mortar × 1.0 sand ratio × 25 000 IQD/m³ = 25 000
        let cost = MortarCalculations::sand_cost_iqd(&mortar(), &sand(), 1.0);
        assert_close(cost, 25_000.0, 1e-9);
    }

    #[test]
    fn material_cost_sums_cement_and_sand() {
        let cement_c = MortarCalculations::cement_cost_iqd(&mortar(), &cement(), 1.0);
        let sand_c = MortarCalculations::sand_cost_iqd(&mortar(), &sand(), 1.0);
        let total = MortarCalculations::material_cost_iqd(&mortar(), &cement(), &sand(), 1.0);
        assert_close(total, cement_c + sand_c, 1e-9);
    }

    #[test]
    fn cost_per_m3_equals_material_cost_for_unit_volume() {
        let unit = MortarCalculations::cost_per_m3_iqd(&mortar(), &cement(), &sand());
        let mat = MortarCalculations::material_cost_iqd(&mortar(), &cement(), &sand(), 1.0);
        assert_close(unit, mat, 1e-9);
    }
}
