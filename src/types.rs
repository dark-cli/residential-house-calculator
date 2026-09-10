use serde::{Deserialize, Serialize};
use std::fmt;

// ===== ENUMS FOR VALIDATED TYPES =====
// These enums are used after parsing/validation - business logic only touches these

/// Slab type: regular floor slab or raft foundation
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlabType {
    #[serde(rename = "regular")]
    Regular,
    #[serde(rename = "raft")]
    Raft,
}

impl SlabType {
    pub fn variants() -> &'static [&'static str] {
        &["regular", "raft"]
    }
}

/// Beam usage type
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BeamUse {
    #[serde(rename = "wall")]
    Wall,
    #[serde(rename = "strip_foundation")]
    StripFoundation,
}

impl BeamUse {
    pub fn variants() -> &'static [&'static str] {
        &["wall", "strip_foundation"]
    }
}

/// Brick grade/type identifier
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BrickVariant {
    #[serde(rename = "grade_a")]
    GradeA,
    #[serde(rename = "grade_b")]
    GradeB,
    #[serde(rename = "grade_c")]
    GradeC,
    #[serde(rename = "red_brick")]
    RedBrick,
}

#[allow(dead_code)]
impl BrickVariant {
    pub fn variants() -> &'static [&'static str] {
        &["grade_a", "grade_b", "grade_c", "red_brick"]
    }

    pub fn from_string(s: &str) -> Result<Self, String> {
        match s {
            "grade_a" => Ok(BrickVariant::GradeA),
            "grade_b" => Ok(BrickVariant::GradeB),
            "grade_c" => Ok(BrickVariant::GradeC),
            "red_brick" => Ok(BrickVariant::RedBrick),
            _ => Err(format!("Unknown brick variant: {}", s)),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            BrickVariant::GradeA => "grade_a",
            BrickVariant::GradeB => "grade_b",
            BrickVariant::GradeC => "grade_c",
            BrickVariant::RedBrick => "red_brick",
        }
    }
}

impl fmt::Display for BrickVariant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Concrete mix type/grade
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConcreteMixType {
    #[serde(rename = "C20")]
    C20,
    #[serde(rename = "C25")]
    C25,
    #[serde(rename = "C30")]
    C30,
}

#[allow(dead_code)]
impl ConcreteMixType {
    pub fn variants() -> &'static [&'static str] {
        &["C20", "C25", "C30"]
    }

    pub fn from_string(s: &str) -> Result<Self, String> {
        match s {
            "C20" => Ok(ConcreteMixType::C20),
            "C25" => Ok(ConcreteMixType::C25),
            "C30" => Ok(ConcreteMixType::C30),
            _ => Err(format!("Unknown concrete mix type: {}", s)),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            ConcreteMixType::C20 => "C20",
            ConcreteMixType::C25 => "C25",
            ConcreteMixType::C30 => "C30",
        }
    }
}

impl fmt::Display for ConcreteMixType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Steel reinforcement type
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SteelVariant {
    #[serde(rename = "rebar_rolled")]
    RebarRolled,
    #[serde(rename = "rebar_imported")]
    RebarImported,
}

#[allow(dead_code)]
impl SteelVariant {
    pub fn variants() -> &'static [&'static str] {
        &["rebar_rolled", "rebar_imported"]
    }

    pub fn from_string(s: &str) -> Result<Self, String> {
        match s {
            "rebar_rolled" => Ok(SteelVariant::RebarRolled),
            "rebar_imported" => Ok(SteelVariant::RebarImported),
            _ => Err(format!("Unknown steel variant: {}", s)),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            SteelVariant::RebarRolled => "rebar_rolled",
            SteelVariant::RebarImported => "rebar_imported",
        }
    }
}

impl fmt::Display for SteelVariant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Wall element type in house configuration
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WallElementType {
    #[serde(rename = "foundation_wall")]
    FoundationWall,
    #[serde(rename = "floor_walls")]
    FloorWalls,
    #[serde(rename = "double")]
    Double,
}

#[allow(dead_code)]
impl WallElementType {
    pub fn variants() -> &'static [&'static str] {
        &["foundation_wall", "floor_walls", "double"]
    }

    pub fn from_string(s: &str) -> Result<Self, String> {
        match s {
            "foundation_wall" => Ok(WallElementType::FoundationWall),
            "floor_walls" => Ok(WallElementType::FloorWalls),
            "double" => Ok(WallElementType::Double),
            _ => Err(format!("Unknown wall element type: {}", s)),
        }
    }
}

/// Mortar mix type
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MortarMixType {
    #[serde(rename = "standard")]
    Standard,
}

#[allow(dead_code)]
impl MortarMixType {
    pub fn variants() -> &'static [&'static str] {
        &["standard"]
    }

    pub fn from_string(s: &str) -> Result<Self, String> {
        match s {
            "standard" => Ok(MortarMixType::Standard),
            _ => Err(format!("Unknown mortar mix type: {}", s)),
        }
    }
}

// Brick types configuration (physical properties + pricing)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrickType {
    pub tag: String,
    pub name: String,
    pub description: String,
    pub height_cm: f64,
    pub length_cm: f64,
    pub width_cm: f64,
    pub damage_percentage: f64,
    pub price_iqd: f64,
    pub bricks_per_unit: f64,
    pub workers_price_iqd_per_m3: f64,
}

// Bricks configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct BricksConfig {
    pub bricks: Vec<BrickType>,
}

// Global constants configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstantsConfig {
    #[serde(default)]
    pub project: Option<ProjectConstants>,
    #[serde(default)]
    pub cement: Option<CementConstants>,
    #[serde(default)]
    pub sand: Option<SandConstants>,
    #[serde(default)]
    pub mortar: Option<MortarConstants>,
    #[serde(default)]
    pub labor_rates: Option<LaborRatesConstants>,
    #[serde(default)]
    pub concrete: Option<ConcreteConstants>,
    #[serde(default)]
    pub steel: Option<SteelConstants>,
    #[serde(default)]
    pub formwork: Option<FormworkConstants>,
    #[serde(default)]
    pub fixed_costs: Option<FixedCostsConstants>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConstants {
    pub name: Option<String>,
    pub version: Option<String>,
    pub currency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CementConstants {
    pub density_kg_per_m3: Option<f64>,
    pub weight_per_bag_kg: Option<f64>,
    pub price_iqd_per_bag: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandConstants {
    pub density_kg_per_m3: Option<f64>,
    pub price_iqd_per_m3: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MortarConstants {
    pub cement_volume_per_m3: Option<f64>,
    pub sand_volume_per_m3: Option<f64>,
    pub water_volume_per_m3: Option<f64>,
    pub percentage: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaborRatesConstants {
    pub brick_worker_iqd_per_m3: Option<f64>,
    pub concrete_worker_iqd_per_m3: Option<f64>,
    pub steel_worker_iqd_per_ton: Option<f64>,
    pub formwork_worker_iqd_per_m2: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConcreteConstants {
    pub c30_price_iqd_per_m3: Option<f64>,
    pub c25_price_iqd_per_m3: Option<f64>,
    pub c20_price_iqd_per_m3: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteelConstants {
    pub rolled_price_iqd_per_ton: Option<f64>,
    pub imported_price_iqd_per_ton: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormworkConstants {
    pub labor_cost_iqd_per_m2: Option<f64>,
    pub slab_overhead_m: Option<f64>,
    pub include_raft_bottom: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixedCostsConstants {
    pub foundation_wall_extras_iqd: Option<f64>,
    pub stairs_formwork_iqd: Option<f64>,
}

// Wall type variant
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WallVariant {
    #[serde(rename = "single")]
    Single,
    #[serde(rename = "double")]
    Double,
}

impl WallVariant {
    pub fn variants() -> &'static [&'static str] {
        &["single", "double"]
    }
}

impl fmt::Display for WallVariant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WallVariant::Single => write!(f, "single"),
            WallVariant::Double => write!(f, "double"),
        }
    }
}

// Wall types configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallType {
    pub name: String,                  // Name (in Arabic)
    pub description: String,           // Description
    pub wall_type: WallVariant,        // Wall type (single/double)
    #[serde(default)]
    pub thickness_cm: Option<f64>,     // Thickness in centimeters (calculated from brick if not set)
    pub mortar_thickness_cm: f64,      // Mortar thickness in centimeters
}

// Walls configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct WallsConfig {
    pub walls: Vec<WallType>,
}

// Mortar mix types configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MortarType {
    pub name: String,                           // Name (in Arabic)
    pub description: String,                    // Description
    pub mix_type: String,                       // Mix type (default, etc.)
    pub cement_ratio_parts: f64,                // Cement ratio (parts)
    pub sand_ratio_parts: f64,                  // Sand ratio (parts)
    pub water_ratio_parts: f64,                 // Water ratio (parts)
    pub cement_volume_per_m3: f64,              // Cement volume per m³ (m³)
    pub sand_volume_per_m3: f64,                // Sand volume per m³ (m³)
    pub water_volume_per_m3: f64,               // Water volume per m³ (m³)
}

// Mortars configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct MortarsConfig {
    pub default_mortar: String,
    pub mortars: Vec<MortarType>,
}

impl MortarsConfig {
    /// Look up a mortar mix by `mix_type` tag, or return the default if `tag` is None.
    pub fn mortar_or_default(&self, tag: Option<&str>) -> &MortarType {
        let target = tag.unwrap_or(&self.default_mortar);
        self.mortars.iter().find(|m| m.mix_type == target)
            .unwrap_or_else(|| panic!("Mortar mix_type '{}' not found in mortars.toml", target))
    }
}

// Concrete mix configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConcreteMix {
    pub name: String,                           // Name (in Arabic)
    pub code: String,                           // Mix code (C20, C30, etc.)
    pub description: String,                    // Description
    pub cement_ratio_parts: f64,                // Cement ratio
    pub sand_ratio_parts: f64,                  // Sand ratio
    pub aggregate_ratio_parts: f64,             // Aggregate ratio
    pub price_iqd_per_m3: f64,                  // Price per m³ in IQD
    #[serde(default)]
    pub usage: String,                          // Typical usage
}

// Concrete mixes configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct ConcreteMixesConfig {
    pub concrete_mixes: Vec<ConcreteMix>,
}

// Cement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cement {
    pub tag: String,                            // Tag for reference
    pub name: String,                           // Name (in Arabic)
    pub description: String,                    // Description
    pub price_iqd: f64,                         // Price in IQD
    pub unit: String,                           // Unit
    #[serde(default)]
    pub weight_per_bag_kg: Option<f64>,         // Weight per bag in kg
    #[serde(default)]
    pub density_kg_per_m3: Option<f64>,         // Density in kg/m³
}

// Sand
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sand {
    pub tag: String,                            // Tag for reference
    pub name: String,                           // Name (in Arabic)
    pub description: String,                    // Description
    pub price_iqd: f64,                         // Price in IQD
    pub unit: String,                           // Unit
    #[serde(default)]
    pub density_kg_per_m3: Option<f64>,         // Density in kg/m³
}

// Steel/Rebar
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Steel {
    pub tag: String,                            // Tag for reference
    pub name: String,                           // Name (in Arabic)
    pub description: String,                    // Description
    #[serde(default)]
    pub vendor: String,                         // Vendor/Supplier
    pub price_iqd: f64,                         // Price in IQD
    pub unit: String,                           // Unit
}

// Concrete Mix
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConcreteMaterial {
    pub tag: String,                            // Tag for reference
    pub name: String,                           // Name (in Arabic)
    pub code: String,                           // Mix code (C20, C30, etc.)
    pub description: String,                    // Description
    pub cement_ratio_parts: f64,                // Cement ratio
    pub sand_ratio_parts: f64,                  // Sand ratio
    pub aggregate_ratio_parts: f64,             // Aggregate ratio
    pub price_iqd_per_m3: f64,                  // Price per m³ in IQD
    #[serde(default)]
    pub usage: String,                          // Typical usage
}

// Materials configuration file structure (flat top-level arrays)
#[derive(Debug, Serialize, Deserialize)]
pub struct MaterialsProductConfig {
    pub default_cement: String,
    pub default_sand: String,
    pub default_steel: String,
    #[serde(default)]
    cement: Vec<Cement>,
    #[serde(default)]
    sand: Vec<Sand>,
    #[serde(default)]
    steel: Vec<Steel>,
    #[serde(default)]
    concrete: Vec<ConcreteMaterial>,
}

impl MaterialsProductConfig {
    pub fn cement(&self) -> &[Cement] {
        &self.cement
    }
    pub fn sand(&self) -> &[Sand] {
        &self.sand
    }
    pub fn steel(&self) -> &[Steel] {
        &self.steel
    }

    /// Look up a cement variant by tag, or return the default if `tag` is None.
    pub fn cement_or_default(&self, tag: Option<&str>) -> &Cement {
        let target = tag.unwrap_or(&self.default_cement);
        self.cement.iter().find(|c| c.tag == target)
            .unwrap_or_else(|| panic!("Cement tag '{}' not found in materials.toml", target))
    }

    /// Look up a sand variant by tag, or return the default if `tag` is None.
    pub fn sand_or_default(&self, tag: Option<&str>) -> &Sand {
        let target = tag.unwrap_or(&self.default_sand);
        self.sand.iter().find(|s| s.tag == target)
            .unwrap_or_else(|| panic!("Sand tag '{}' not found in materials.toml", target))
    }

    /// Look up a steel variant by tag, or return the default if `tag` is None.
    pub fn steel_or_default(&self, tag: Option<&str>) -> &Steel {
        let target = tag.unwrap_or(&self.default_steel);
        self.steel.iter().find(|s| s.tag == target)
            .unwrap_or_else(|| panic!("Steel tag '{}' not found in materials.toml", target))
    }
}

// Labor rate for individual labor type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaborRate {
    #[serde(default)]
    pub cost_iqd_per_tonne: Option<f64>,          // Steel labor: cost per tonne
    #[serde(default)]
    pub cost_iqd_per_m3: Option<f64>,             // Concrete/brick/mortar labor: cost per m³
    #[serde(default)]
    pub cost_iqd_per_m2: Option<f64>,             // Formwork labor: cost per m²
    #[serde(default)]
    pub description: String,                      // Description
}

// Labor rates configuration (hierarchical structure)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaborRates {
    #[serde(default)]
    pub labor: LaborRatesTable,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LaborRatesTable {
    #[serde(default)]
    pub steel: Option<LaborRate>,         // Steel reinforcement labor
    #[serde(default)]
    pub concrete: Option<LaborRate>,      // Concrete labor
    #[serde(default)]
    pub formwork: Option<LaborRate>,      // Formwork labor
    #[serde(default)]
    pub brick: Option<LaborRate>,         // Brick laying labor
    #[serde(default)]
    pub mortar: Option<LaborRate>,        // Mortar labor
}

impl LaborRates {
    pub fn get_steel_labor_cost(&self) -> f64 {
        self.labor.steel.as_ref()
            .and_then(|s| s.cost_iqd_per_tonne)
            .unwrap_or(0.0)
    }

    pub fn get_formwork_labor_cost(&self) -> f64 {
        self.labor.formwork.as_ref()
            .and_then(|f| f.cost_iqd_per_m2)
            .unwrap_or(0.0)
    }

    #[allow(dead_code)]
    pub fn get_concrete_labor_cost(&self) -> f64 {
        self.labor.concrete.as_ref()
            .and_then(|c| c.cost_iqd_per_m3)
            .unwrap_or(0.0)
    }

    #[allow(dead_code)]
    pub fn get_brick_labor_cost(&self) -> f64 {
        self.labor.brick.as_ref()
            .and_then(|b| b.cost_iqd_per_m3)
            .unwrap_or(0.0)
    }

    #[allow(dead_code)]
    pub fn get_mortar_labor_cost(&self) -> f64 {
        self.labor.mortar.as_ref()
            .and_then(|m| m.cost_iqd_per_m3)
            .unwrap_or(0.0)
    }
}

// Fixed cost item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixedCostItem {
    pub description: String,                    // Description
    pub cost_iqd: f64,                          // Cost in IQD
}

// Fixed costs configuration (hierarchical structure)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixedCosts {
    #[serde(default)]
    pub fixed: FixedCostsTable,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FixedCostsTable {
    #[serde(default)]
    pub foundation_wall: Option<FixedCostItem>, // Foundation wall extras cost
}

impl FixedCosts {
    pub fn get_foundation_wall_cost(&self) -> f64 {
        self.fixed.foundation_wall.as_ref()
            .map(|c| c.cost_iqd)
            .unwrap_or(0.0)
    }
}

// Roof/ceiling wall configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoofWall {
    pub wall_length_m: Option<f64>,      // Roof wall length in meters
    pub wall_height_m: Option<f64>,      // Roof wall height in meters
}

// Floor configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloorConfig {
    pub tag: String,                     // Floor tag/identifier
    pub name: String,                    // Floor name (in Arabic)
    pub area_m2: f64,                    // Floor area in square meters
    pub masonry_height_m: f64,           // Actual masonry/brick wall height in meters
    pub brick_type: String,              // Brick type tag (required)
    #[serde(default)]
    pub perimeter_m: Option<f64>,        // Outer perimeter for foundation/walls
                                         // If not set, calculated as 6√(2A) for 2:1 aspect ratio (estimation mode)
                                         // Set to exact value when using final plans
    #[serde(default)]
    pub has_roof: bool,                  // Has roof/floor above
    #[serde(default)]
    pub roof_wall: Option<RoofWall>,     // Roof wall info (optional)
}

// Slab element reference in house
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlabElement {
    pub tag: String,
    pub template_ref: String,
    /// Manual area override; when set, takes precedence over the
    /// area derived from `floor_index`.
    #[serde(default)]
    pub area_m2: Option<f64>,
    #[serde(default)]
    pub floor_index: Option<usize>,
    #[serde(default)]
    pub order: Option<usize>,
    #[serde(default)]
    pub phase: Option<String>,
    /// Optional override; falls back to materials.toml default_steel if None.
    #[serde(default)]
    pub steel_tag: Option<String>,
}

// Beam element reference in house
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeamElement {
    pub tag: String,                     // Beam tag/identifier
    pub template_ref: String,            // Reference to beam template
    #[serde(default)]
    pub length_m: Option<f64>,           // Length in meters (optional, defaults to floor wall length)
    #[serde(default)]
    pub floor_index: Option<usize>,      // Floor index for length default (optional)
    #[serde(default)]
    pub order: Option<usize>,            // Calculation order (for sequencing from bottom to top)
    #[serde(default)]
    pub phase: Option<String>,           // Construction phase/group (optional)
}

// Stairs element reference in house
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StairsElement {
    pub tag: String,
    pub template_ref: String,
    #[serde(default)]
    pub order: Option<usize>,
    #[serde(default)]
    pub phase: Option<String>,
    /// Optional override; falls back to materials.toml default_steel if None.
    #[serde(default)]
    pub steel_tag: Option<String>,
}

// Wall element in house
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallElement {
    pub tag: String,
    pub wall_type: WallElementType,
    pub brick_type: BrickVariant,
    #[serde(default)]
    pub wall_length_m: Option<f64>,
    pub masonry_height_m: f64,
    #[serde(default)]
    pub floor_index: Option<usize>,
    #[serde(default)]
    pub order: Option<usize>,
    #[serde(default)]
    pub phase: Option<String>,
    /// Optional overrides; each falls back to the file default if None.
    #[serde(default)]
    pub cement_tag: Option<String>,
    #[serde(default)]
    pub sand_tag: Option<String>,
    #[serde(default)]
    pub mortar_tag: Option<String>,
}

// House elements organization
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HouseElements {
    #[serde(default)]
    pub slabs: Vec<SlabElement>,         // Slabs
    #[serde(default)]
    pub beams: Vec<BeamElement>,         // Beams
    #[serde(default)]
    pub stairs: Vec<StairsElement>,      // Stairs
    #[serde(default)]
    pub walls: Vec<WallElement>,         // Walls
}

// House configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HouseProject {
    pub total_ground_area_m2: f64,       // Total ground area
    #[serde(default)]
    pub number_of_floors: usize,          // Number of main floors
    #[serde(default)]
    pub description: String,              // Project description
    pub floors: Vec<FloorConfig>,         // Floors
    #[serde(default)]
    pub elements: HouseElements,          // House elements (slabs, beams, stairs, walls)
}

// House configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct HouseConfig {
    pub house: HouseProject,
}

// Reinforcement layer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebarLayer {
    pub bar_diameter_mm: f64,                  // Bar diameter in mm
    pub short_direction_spacing_cm: f64,       // Short direction spacing (cm)
    pub long_direction_spacing_cm: f64,        // Long direction spacing (cm)
}

// Concrete chairs configuration (bottom layer support)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConcreteChairsConfig {
    #[serde(default)]
    pub spacing_x_m: Option<f64>,              // Spacing in X direction (meters)
    #[serde(default)]
    pub spacing_y_m: Option<f64>,              // Spacing in Y direction (meters)
    #[serde(default = "default_concrete_chair_height_mm")]
    pub height_mm: f64,                        // Chair height in millimeters (typical: 100mm)
    #[serde(default = "default_concrete_chair_weight_kg")]
    pub weight_per_chair_kg: f64,              // Weight per chair in kg (typical: 3kg)
}

fn default_concrete_chair_height_mm() -> f64 { 100.0 }
fn default_concrete_chair_weight_kg() -> f64 { 3.0 }

// Spacer chairs configuration (layer separator)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpacerChairsConfig {
    #[serde(default)]
    pub spacing_x_m: Option<f64>,              // Spacing in X direction (meters)
    #[serde(default)]
    pub spacing_y_m: Option<f64>,              // Spacing in Y direction (meters)
    #[serde(default = "default_spacer_rod_diameter_mm")]
    pub rod_diameter_mm: f64,                  // Rod diameter in mm (typical: 8mm)
    #[serde(default = "default_spacer_bend_height_mm")]
    pub bend_height_mm: f64,                   // Bend height in mm (typical: 100mm for 20-30cm slabs)
    #[serde(default = "default_spacer_rod_length_m")]
    pub rod_length_m: f64,                     // Length of bent rod per chair (typical: 0.6m)
}

fn default_spacer_rod_diameter_mm() -> f64 { 8.0 }
fn default_spacer_bend_height_mm() -> f64 { 100.0 }
fn default_spacer_rod_length_m() -> f64 { 0.6 }

// Concrete slab configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlabConfig {
    pub name: String,                          // Slab name (in Arabic)
    pub tag: String,                           // Slab identifier/tag
    #[serde(default)]
    pub parent: Option<String>,                // Parent template for inheritance
    pub thickness_cm: f64,                     // Thickness in centimeters

    // Detailed configuration (optional)
    #[serde(default)]
    pub layers: Vec<RebarLayer>,               // Reinforcement layers

    // Simplified configuration (optional) - applies same config to all layers and directions
    #[serde(default)]
    pub bar_diameter_mm: Option<f64>,          // Bar diameter for all layers (simplified)
    #[serde(default)]
    pub spacing_cm: Option<f64>,               // Spacing for all directions (simplified)
    #[serde(default)]
    pub number_of_layers: Option<usize>,       // Number of layers (for simplified config, defaults to 2)

    // Chair configurations (optional)
    #[serde(default)]
    pub concrete_chairs: Option<ConcreteChairsConfig>,  // Bottom layer support chairs
    #[serde(default)]
    pub spacer_chairs: Option<SpacerChairsConfig>,      // Layer separator chairs

    // Concrete mix (optional)
    #[serde(default = "default_concrete_mix_type")]
    pub concrete_mix_type: ConcreteMixType,    // Concrete mix type/code (default: C30)

    // Slab type/use case (for flexibility)
    #[serde(default)]
    pub slab_type: Option<SlabType>,           // "regular", "raft", etc.

    // Slab area (optional, defaults to linked floor area)
    #[serde(default)]
    pub area_m2: Option<f64>,                  // Slab area in square meters (optional, defaults to floor area)

    // Floor index (optional, for linking slab to specific floor)
    #[serde(default)]
    pub floor_index: Option<usize>,            // Floor index (0=ground, 1=first, etc.) for default area
}

fn default_concrete_mix_type() -> ConcreteMixType { ConcreteMixType::C30 }

// Slabs configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct SlabsConfig {
    pub slabs: Vec<SlabConfig>,
}

// Main reinforcement for beams
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MainReinforcement {
    pub bar_diameter_mm: f64,              // Bar diameter in mm
    pub number_of_bars: f64,               // Number of bars
}

// Stirrup reinforcement for beams
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StirrupReinforcement {
    pub bar_diameter_mm: f64,              // Bar diameter in mm
    pub spacing_mm: f64,                   // Spacing along beam in mm
}

// Shrinkage reinforcement (additional bars)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShrinkageReinforcement {
    pub bar_diameter_mm: f64,              // Bar diameter in mm
    pub number_of_bars: f64,               // Number of bars
}

// Beam configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeamConfig {
    pub name: String,                      // Beam name (in Arabic)
    pub code: String,                      // Beam code (e.g., B300-500)
    #[serde(default)]
    pub parent: Option<String>,            // Parent template for inheritance
    #[serde(default)]
    pub description: String,               // Description
    pub width_mm: f64,                     // Width in mm
    pub height_mm: f64,                    // Height in mm
    pub main_reinforcement: MainReinforcement,  // Main bars
    pub stirrup_reinforcement: StirrupReinforcement, // Stirrups

    // Beam type/use case (for flexibility)
    #[serde(default)]
    pub beam_use: Option<String>,          // "regular", "wall", "strip_foundation", etc.

    // Wall beam specific (optional)
    #[serde(default)]
    pub total_depth_mm: Option<f64>,       // Total depth including rise above slab
    #[serde(default)]
    pub wall_thickness_cm: Option<f64>,    // Wall thickness (for calculating exposed formwork)
    #[serde(default)]
    pub wall_length_m: Option<f64>,        // Length of wall the beam supports

    // Additional reinforcement (shrinkage bars, etc.)
    #[serde(default)]
    pub shrinkage_reinforcement: Option<ShrinkageReinforcement>, // Additional reinforcement

    // Strip foundation specific
    #[serde(default)]
    pub top_bars_count: Option<f64>,       // Number of top bars
    #[serde(default)]
    pub top_bar_diameter_mm: Option<f64>,  // Top bar diameter in mm
    #[serde(default)]
    pub bottom_bars_count: Option<f64>,    // Number of bottom bars
    #[serde(default)]
    pub bottom_bar_diameter_mm: Option<f64>, // Bottom bar diameter in mm
    #[serde(default)]
    pub foundation_length_m: Option<f64>,  // Foundation length in meters (defaults to wall_length_m)

    // Concrete mix (optional)
    #[serde(default = "default_beam_concrete_mix_type")]
    pub concrete_mix_type: ConcreteMixType,// Concrete mix type/code (default: C30)

    // Steel material type (REQUIRED)
    pub steel_type: SteelVariant,          // Steel material type from materials.toml (required)
}

impl BeamConfig {
    /// Determine if this beam is for strip foundation
    pub fn is_strip_foundation(&self) -> bool {
        self.beam_use.as_ref().map_or(false, |u| u == "strip_foundation")
    }

    /// Determine if this is a regular wall beam
    pub fn is_wall_beam(&self) -> bool {
        self.beam_use.as_ref().map_or(false, |u| u == "wall")
    }

}

fn default_beam_concrete_mix_type() -> ConcreteMixType { ConcreteMixType::C30 }

// Beams configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct BeamsConfig {
    pub beams: Vec<BeamConfig>,
}

// Main reinforcement for stairs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StairsMainReinforcement {
    pub bar_diameter_mm: f64,              // Bar diameter in mm
    pub spacing_cm: f64,                   // Spacing in cm (along slope)
}

// Transverse reinforcement for stairs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StairsTransverseReinforcement {
    pub bar_diameter_mm: f64,              // Bar diameter in mm
    pub spacing_cm: f64,                   // Spacing in cm (perpendicular)
}

// Stairs configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StairsConfig {
    pub name: String,                      // Stairs name (in Arabic)
    pub code: String,                      // Stairs code
    #[serde(default)]
    pub parent: Option<String>,            // Parent template for inheritance
    #[serde(default)]
    pub description: String,               // Description
    pub tread_depth_cm: f64,               // Tread depth in cm
    pub riser_height_cm: f64,              // Riser height in cm
    pub number_of_steps: f64,              // Number of steps
    pub flight_width_cm: f64,              // Flight width in cm
    pub slab_thickness_cm: f64,            // Slab thickness in cm
    pub concrete_mix_type: ConcreteMixType,// Concrete mix type
    pub main_reinforcement: StairsMainReinforcement,      // Main bars
    pub transverse_reinforcement: StairsTransverseReinforcement, // Transverse bars
    #[serde(default)]
    pub formwork_cost_iqd: f64,            // Fixed formwork cost in IQD
}

// Stairs configuration file structure
#[derive(Debug, Serialize, Deserialize)]
pub struct StairsesConfig {
    pub stairs: Vec<StairsConfig>,
}

#[allow(dead_code)]
impl ConcreteChairsConfig {
    /// Get chair spacing, defaults to 1.2m if not specified
    pub fn get_spacing_x_m(&self) -> f64 {
        self.spacing_x_m.unwrap_or(1.2)
    }

    pub fn get_spacing_y_m(&self) -> f64 {
        self.spacing_y_m.unwrap_or(1.2)
    }
}

#[allow(dead_code)]
impl SpacerChairsConfig {
    /// Get spacer spacing, defaults to 1.2m if not specified
    pub fn get_spacing_x_m(&self) -> f64 {
        self.spacing_x_m.unwrap_or(1.2)
    }

    pub fn get_spacing_y_m(&self) -> f64 {
        self.spacing_y_m.unwrap_or(1.2)
    }

    /// Calculate weight per spacer chair based on rod diameter and length
    /// Formula: weight_per_meter (kg/m) × length_m
    /// Standard rod weights: 6mm=0.222, 8mm=0.395, 10mm=0.617, 12mm=0.888 kg/m
    pub fn calculate_weight_per_chair_kg(&self) -> f64 {
        let weight_per_meter = match self.rod_diameter_mm as i32 {
            6 => 0.222,
            8 => 0.395,
            10 => 0.617,
            12 => 0.888,
            16 => 1.579,
            20 => 2.466,
            _ => 0.395, // Default to 8mm if unknown diameter
        };
        weight_per_meter * self.rod_length_m
    }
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

    /// Determine if this slab is a raft foundation
    pub fn is_raft(&self) -> bool {
        self.slab_type.as_ref().map_or(false, |t| matches!(t, SlabType::Raft))
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn cement(tag: &str) -> Cement {
        Cement {
            tag: tag.into(),
            name: "".into(),
            description: "".into(),
            price_iqd: 5_000.0,
            unit: "bag".into(),
            weight_per_bag_kg: None,
            density_kg_per_m3: None,
        }
    }
    fn sand(tag: &str) -> Sand {
        Sand {
            tag: tag.into(),
            name: "".into(),
            description: "".into(),
            price_iqd: 25_000.0,
            unit: "m³".into(),
            density_kg_per_m3: None,
        }
    }
    fn steel(tag: &str) -> Steel {
        Steel {
            tag: tag.into(),
            name: "".into(),
            description: "".into(),
            vendor: "".into(),
            price_iqd: 1_000_000.0,
            unit: "ton".into(),
        }
    }
    fn mortar(mix_type: &str) -> MortarType {
        MortarType {
            name: "".into(),
            description: "".into(),
            mix_type: mix_type.into(),
            cement_ratio_parts: 1.0,
            sand_ratio_parts: 3.0,
            water_ratio_parts: 0.75,
            cement_volume_per_m3: 0.333,
            sand_volume_per_m3: 1.0,
            water_volume_per_m3: 0.10,
        }
    }
    fn materials() -> MaterialsProductConfig {
        MaterialsProductConfig {
            default_cement: "portland_50kg".into(),
            default_sand: "fine_sand".into(),
            default_steel: "rebar_rolled".into(),
            cement: vec![cement("portland_50kg"), cement("premium_45kg")],
            sand: vec![sand("fine_sand"), sand("coarse_sand")],
            steel: vec![steel("rebar_rolled"), steel("rebar_imported")],
            concrete: vec![],
        }
    }
    fn mortars() -> MortarsConfig {
        MortarsConfig {
            default_mortar: "standard".into(),
            mortars: vec![mortar("standard"), mortar("premium")],
        }
    }

    // ── cement/sand/steel resolvers ─────────────────────────────────────────

    #[test]
    fn cement_or_default_uses_default_when_none() {
        assert_eq!(materials().cement_or_default(None).tag, "portland_50kg");
    }

    #[test]
    fn cement_or_default_looks_up_by_tag_when_some() {
        assert_eq!(materials().cement_or_default(Some("premium_45kg")).tag, "premium_45kg");
    }

    #[test]
    #[should_panic(expected = "Cement tag 'unknown' not found")]
    fn cement_or_default_panics_on_bad_tag() {
        let _ = materials().cement_or_default(Some("unknown"));
    }

    #[test]
    fn sand_or_default_uses_default_when_none() {
        assert_eq!(materials().sand_or_default(None).tag, "fine_sand");
    }

    #[test]
    fn sand_or_default_looks_up_by_tag_when_some() {
        assert_eq!(materials().sand_or_default(Some("coarse_sand")).tag, "coarse_sand");
    }

    #[test]
    #[should_panic(expected = "Sand tag 'no' not found")]
    fn sand_or_default_panics_on_bad_tag() {
        let _ = materials().sand_or_default(Some("no"));
    }

    #[test]
    fn steel_or_default_uses_default_when_none() {
        assert_eq!(materials().steel_or_default(None).tag, "rebar_rolled");
    }

    #[test]
    fn steel_or_default_looks_up_by_tag_when_some() {
        assert_eq!(materials().steel_or_default(Some("rebar_imported")).tag, "rebar_imported");
    }

    #[test]
    #[should_panic(expected = "Steel tag 'x' not found")]
    fn steel_or_default_panics_on_bad_tag() {
        let _ = materials().steel_or_default(Some("x"));
    }

    // ── mortar resolver ─────────────────────────────────────────────────────

    #[test]
    fn mortar_or_default_uses_default_when_none() {
        assert_eq!(mortars().mortar_or_default(None).mix_type, "standard");
    }

    #[test]
    fn mortar_or_default_looks_up_by_tag_when_some() {
        assert_eq!(mortars().mortar_or_default(Some("premium")).mix_type, "premium");
    }

    #[test]
    #[should_panic(expected = "Mortar mix_type 'no' not found")]
    fn mortar_or_default_panics_on_bad_tag() {
        let _ = mortars().mortar_or_default(Some("no"));
    }
}
