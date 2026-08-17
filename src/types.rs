use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialType {
    Brick,
    Raft,
    Beam,
    Slab,
    Wall,
    Foundation,
    Concrete,
    Steel,
    Sand,
    Cement,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dimension {
    pub length: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Material {
    pub material_type: MaterialType,
    pub dimension: Dimension,
    pub unit_price: f64,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectProperties {
    pub ground_area: f64,
    pub built_floor_area: f64,
    pub number_of_floors: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tender {
    pub project: ProjectProperties,
    pub materials: Vec<Material>,
    pub quantity_calculations: Vec<QuantityLine>,
    pub pricing_calculations: Vec<PricingLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantityLine {
    pub description: String,
    pub material_type: MaterialType,
    pub quantity: f64,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingLine {
    pub description: String,
    pub quantity: f64,
    pub unit_price: f64,
    pub total_price: f64,
}

// الطابوق - Brick types configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrickType {
    pub name: String,                       // الاسم - Name (in Arabic)
    pub description: String,                // الوصف - Description
    pub vendor: String,                     // المورد - Vendor/Supplier
    pub price_iqd: f64,                     // السعر بالدينار - Price in Iraqi Dinars (IQD)
    pub bricks_per_unit: f64,               // عدد الطابوق - Number of bricks at this price
    pub damage_percentage: f64,             // نسبة الفقد - Damage/waste percentage (%)
    pub height_cm: f64,                     // الارتفاع - Height in centimeters (cm)
    pub length_cm: f64,                     // الطول - Length in centimeters (cm)
    pub width_cm: f64,                      // العرض - Width in centimeters (cm)
    pub workers_price_iqd_per_m3: f64,      // أجرة العمال - Workers cost per m³ (IQD/m³)
}

// Bricks configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct BricksConfig {
    pub bricks: Vec<BrickType>,
}

// نوع الجدار - Wall type variant
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WallVariant {
    #[serde(rename = "single")]
    Single,
    #[serde(rename = "double")]
    Double,
}

impl fmt::Display for WallVariant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WallVariant::Single => write!(f, "single"),
            WallVariant::Double => write!(f, "double"),
        }
    }
}

// الجدران - Wall types configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallType {
    pub name: String,                  // الاسم - Name (in Arabic)
    pub description: String,           // الوصف - Description
    pub wall_type: WallVariant,        // نوع الجدار - Wall type (single/double)
    #[serde(default)]
    pub thickness_cm: Option<f64>,     // السمك - Thickness in centimeters (calculated from brick if not set)
    pub mortar_thickness_cm: f64,      // سمك المونة - Mortar thickness in centimeters
}

// Walls configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct WallsConfig {
    pub walls: Vec<WallType>,
}

// المونة - Mortar mix types configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MortarType {
    pub name: String,                           // الاسم - Name (in Arabic)
    pub description: String,                    // الوصف - Description
    pub mix_type: String,                       // نوع الخلط - Mix type (default, etc.)
    pub cement_ratio_parts: f64,                // نسبة الاسمنت - Cement ratio (parts)
    pub sand_ratio_parts: f64,                  // نسبة الرمل - Sand ratio (parts)
    pub water_ratio_parts: f64,                 // نسبة الماء - Water ratio (parts)
    pub cement_volume_per_m3: f64,              // حجم الاسمنت - Cement volume per m³ (m³)
    pub sand_volume_per_m3: f64,                // حجم الرمل - Sand volume per m³ (m³)
    pub water_volume_per_m3: f64,               // حجم الماء - Water volume per m³ (m³)
}

// Mortars configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct MortarsConfig {
    pub mortars: Vec<MortarType>,
}

// المواد الخام - Raw materials configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialProduct {
    pub name: String,                           // الاسم - Name (in Arabic)
    pub description: String,                    // الوصف - Description
    pub material_type: String,                  // نوع المادة - Material type (cement, sand, etc.)
    pub vendor: String,                         // المورد - Vendor/Supplier
    #[serde(alias = "price_iqd_per_bag", alias = "price_iqd_per_m3")]
    pub price_iqd: f64,                         // السعر بالدينار - Price in IQD
    pub unit: String,                           // الوحدة - Unit (bag, m³, kg, etc.)
    // Optional fields for cement
    #[serde(default)]
    pub bags_per_unit: Option<f64>,             // عدد الأكياس - Bags per unit (for cement)
    #[serde(default)]
    pub weight_per_bag_kg: Option<f64>,         // وزن الكيس - Weight per bag in kg
    #[serde(default)]
    pub density_kg_per_m3: Option<f64>,         // الكثافة - Density in kg/m³
}

// Materials configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct MaterialsProductConfig {
    pub materials: Vec<MaterialProduct>,
}

// السقف - Roof/ceiling wall configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoofWall {
    pub wall_length_m: Option<f64>,      // طول جدار السقف - Roof wall length in meters
    pub wall_height_m: Option<f64>,      // ارتفاع جدار السقف - Roof wall height in meters
}

// الطابق - Floor configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloorConfig {
    pub name: String,                    // اسم الطابق - Floor name (in Arabic)
    pub area_m2: f64,                    // مساحة الطابق - Floor area in square meters
    pub height_m: f64,                   // ارتفاع الطابق - Floor/wall height in meters
    #[serde(default)]
    pub wall_length_m: Option<f64>,      // طول جدران الطابق - Total wall length (optional)
    #[serde(default)]
    pub has_roof: bool,                  // هل يوجد سقف - Has roof/floor above
    #[serde(default)]
    pub roof_wall: Option<RoofWall>,     // معلومات السقف - Roof wall info (optional)
    #[serde(default)]
    pub outside_walls_double: bool,      // هل الجدران الخارجية ثنائية الطبقة - Are external walls double-layer
}

// الجدران الخاصة - Special/additional walls
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialWall {
    pub name: String,                    // اسم الجدار - Wall name (in Arabic)
    pub wall_length_m: Option<f64>,      // طول الجدار - Wall length in meters
    pub wall_height_m: f64,              // ارتفاع الجدار - Wall height in meters
}

// بيانات المنزل - House configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HouseProject {
    pub total_ground_area_m2: f64,       // المساحة الإجمالية - Total ground area
    #[serde(default)]
    pub description: String,              // الوصف - Project description
    pub floors: Vec<FloorConfig>,         // الطوابق - Floors
    #[serde(default)]
    pub special_walls: Vec<SpecialWall>,  // الجدران الخاصة - Special walls
}

// House configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct HouseConfig {
    pub house: HouseProject,
}

// طبقة التسليح - Reinforcement layer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebarLayer {
    pub bar_diameter_mm: f64,                  // قطر التسليح - Bar diameter in mm
    pub short_direction_spacing_cm: f64,       // المسافة الاتجاه القصير - Short direction spacing (cm)
    pub long_direction_spacing_cm: f64,        // المسافة الاتجاه الطويل - Long direction spacing (cm)
}

// الرقعة الخرسانية - Concrete slab configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlabConfig {
    pub name: String,                          // اسم الرقعة - Slab name (in Arabic)
    pub tag: String,                           // وسم الرقعة - Slab identifier/tag
    pub thickness_cm: f64,                     // السمك - Thickness in centimeters

    // Detailed configuration (optional)
    #[serde(default)]
    pub layers: Vec<RebarLayer>,               // طبقات التسليح - Reinforcement layers

    // Simplified configuration (optional) - applies same config to all layers and directions
    #[serde(default)]
    pub bar_diameter_mm: Option<f64>,          // قطر التسليح - Bar diameter for all layers (simplified)
    #[serde(default)]
    pub spacing_cm: Option<f64>,               // المسافة - Spacing for all directions (simplified)
    #[serde(default)]
    pub number_of_layers: Option<usize>,       // عدد الطبقات - Number of layers (for simplified config, defaults to 2)
}

// Slabs configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct SlabsConfig {
    pub slabs: Vec<SlabConfig>,
}

impl SlabConfig {
    /// Convert simplified config to detailed layers format
    /// If layers are already defined, return them as-is
    /// If simplified config is provided, generate layers from it
    pub fn get_layers(&self) -> Vec<RebarLayer> {
        if !self.layers.is_empty() {
            return self.layers.clone();
        }

        // Use simplified config
        if let (Some(diameter), Some(spacing)) = (self.bar_diameter_mm, self.spacing_cm) {
            let num_layers = self.number_of_layers.unwrap_or(2);
            vec![
                RebarLayer {
                    bar_diameter_mm: diameter,
                    short_direction_spacing_cm: spacing,
                    long_direction_spacing_cm: spacing,
                };
                num_layers
            ]
        } else {
            Vec::new()
        }
    }
}
