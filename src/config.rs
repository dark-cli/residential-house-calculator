use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use crate::types::{BricksConfig, WallsConfig, MortarsConfig, MaterialsProductConfig, HouseConfig, SlabsConfig, ConcreteMixesConfig, LaborRates, BeamsConfig, StairsesConfig};

#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigFile {
    pub project: ProjectConfig,
    pub materials: MaterialsConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub ground_area: f64,
    pub built_floor_area: f64,
    pub number_of_floors: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MaterialsConfig {
    pub materials: Vec<MaterialConfig>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MaterialConfig {
    pub name: String,
    pub material_type: String,
    pub length: f64,
    pub width: f64,
    pub height: f64,
    pub unit_price: f64,
    pub unit: String,
}

pub fn load_config(path: &Path) -> Result<ConfigFile, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: ConfigFile = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف الطابوق - Load bricks configuration
pub fn load_bricks_config(path: &Path) -> Result<BricksConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: BricksConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف الجدران - Load walls configuration
pub fn load_walls_config(path: &Path) -> Result<WallsConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: WallsConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف خلطات المونة - Load mortars configuration
pub fn load_mortars_config(path: &Path) -> Result<MortarsConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: MortarsConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف المواد الخام - Load raw materials configuration
pub fn load_materials_config(path: &Path) -> Result<MaterialsProductConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: MaterialsProductConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف بيانات المنزل - Load house configuration
pub fn load_house_config(path: &Path) -> Result<HouseConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: HouseConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف الأرضيات - Load slabs configuration
pub fn load_slabs_config(path: &Path) -> Result<SlabsConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: SlabsConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف خلطات الخرسانة - Load concrete mixes configuration
pub fn load_concrete_mixes_config(path: &Path) -> Result<ConcreteMixesConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: ConcreteMixesConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف أسعار العمالة - Load labor rates configuration
pub fn load_labor_rates_config(path: &Path) -> Result<LaborRates, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: LaborRates = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف الكمرات - Load beams configuration
pub fn load_beams_config(path: &Path) -> Result<BeamsConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: BeamsConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف الدرج - Load stairs configuration
pub fn load_stairs_config(path: &Path) -> Result<StairsesConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: StairsesConfig = toml::from_str(&content)?;
    Ok(config)
}
