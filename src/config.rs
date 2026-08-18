use std::fs;
use std::path::Path;
use crate::types::{BricksConfig, WallsConfig, MortarsConfig, MaterialsProductConfig, HouseConfig, SlabsConfig, ConcreteMixesConfig, LaborRates, BeamsConfig, StairsesConfig, FixedCosts, BrickPricesConfig, ConstantsConfig, CalculationsConfig};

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

// تحميل ملف التكاليف الثابتة - Load fixed costs configuration
pub fn load_fixed_costs_config(path: &Path) -> Result<FixedCosts, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: FixedCosts = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف أسعار الطابوق - Load brick prices configuration
pub fn load_brick_prices_config(path: &Path) -> Result<BrickPricesConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: BrickPricesConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف الثوابت - Load constants configuration
pub fn load_constants_config(path: &Path) -> Result<ConstantsConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: ConstantsConfig = toml::from_str(&content)?;
    Ok(config)
}

// تحميل ملف الحسابات والثوابت - Load calculations and formula parameters configuration
pub fn load_calculations_config(path: &Path) -> Result<CalculationsConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: CalculationsConfig = toml::from_str(&content)?;
    Ok(config)
}
