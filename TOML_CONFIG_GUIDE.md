# TOML Configuration Guide
## House Calculator - Configuration Files Reference

All configuration files are in TOML format and located in the `data/` directory. This guide explains every configuration option.

---

## Table of Contents
1. [bricks.toml](#brickstoml) - Brick Types & Pricing
2. [walls.toml](#wallstoml) - Wall Layer Specifications
3. [mortars.toml](#mortarstoml) - Mortar Mix Ratios
4. [materials.toml](#materialstoml) - Raw Materials
5. [house.toml](#housetoml) - House Project Structure
6. [slabs.toml](#slabstoml) - Concrete Slab Reinforcement

---

## bricks.toml

Defines all brick types available for calculation. Each brick can have different prices, dimensions, and labor costs.

### Structure
```toml
[[bricks]]
name = "String"                    # Brick name (in Arabic)
description = "String"             # Description
vendor = "String"                  # Vendor/supplier name (optional)
price_iqd = Number                 # Total price in IQD for one unit
bricks_per_unit = Number           # How many bricks in that unit
damage_percentage = Number         # Waste/damage % during work (0-100)
height_cm = Number                 # Brick height in centimeters
length_cm = Number                 # Brick length in centimeters
width_cm = Number                  # Brick width in centimeters
workers_price_iqd_per_m3 = Number  # Labor cost per m³ of wall (IQD/m³)
```

### Example
```toml
[[bricks]]
name = "الطابوق الجمهوري نوع A"
description = "طابوق جمهوري قياسي من الدرجة الأولى"
vendor = ""
price_iqd = 3250000
bricks_per_unit = 17600
damage_percentage = 5.0
height_cm = 7.5
length_cm = 24.0
width_cm = 11.5
workers_price_iqd_per_m3 = 50000
```

### Calculation Notes
- **Effective brick price**: `(price_iqd ÷ bricks_per_unit) × (1 + damage_percentage ÷ 100)`
- Damage percentage accounts for breakage, waste, and handling loss during construction

---

## walls.toml

Defines wall layer configurations. Walls are specified by number of layers (1 or 2), not fixed thickness.

### Structure
```toml
[[walls]]
name = "String"                    # Wall name (in Arabic)
description = "String"             # Description
wall_type = "String"               # "single" or "double" (layer count)
mortar_thickness_cm = Number       # Mortar thickness between bricks (cm)
```

### Wall Types
- **single**: One layer wall
  - Thickness = `brick.width_cm` (e.g., 11.5cm for standard brick)
  - Use for internal walls
  
- **double**: Two-layer wall with 1cm gap
  - Thickness = `(2 × brick.width_cm) + 1.0` cm (e.g., 24cm for standard brick)
  - Use for external/perimeter walls

### Example
```toml
[[walls]]
name = "جدار أحادي الطبقة"
description = "جدار واحد من الطابوق"
wall_type = "single"
mortar_thickness_cm = 1.0

[[walls]]
name = "جدار ثنائي الطبقة"
description = "جداران متوازيان بفراغ 1cm"
wall_type = "double"
mortar_thickness_cm = 1.0
```

### Calculation Notes
- Wall thickness is **calculated from brick dimensions**, not hardcoded
- Mortar thickness applies between all brick surfaces
- More mortar (higher thickness) = more material needed

---

## mortars.toml

Defines mortar mix recipes and their material requirements per m³.

### Structure
```toml
[[mortars]]
name = "String"                    # Mortar name (in Arabic)
description = "String"             # Description
mix_type = "String"                # e.g., "1:3 cement:sand"
cement_ratio_parts = Number        # Parts of cement
sand_ratio_parts = Number          # Parts of sand
water_ratio_parts = Number         # Parts of water
cement_volume_per_m3 = Number      # Cement volume needed per m³ of mortar (m³)
sand_volume_per_m3 = Number        # Sand volume needed per m³ of mortar (m³)
water_volume_per_m3 = Number       # Water volume needed per m³ of mortar (m³)
```

### Example
```toml
[[mortars]]
name = "المونة القياسية"
description = "مونة اسمنت رمل بنسبة 1:3"
mix_type = "1:3"
cement_ratio_parts = 1.0
sand_ratio_parts = 3.0
water_ratio_parts = 0.5
cement_volume_per_m3 = 0.333
sand_volume_per_m3 = 1.0
water_volume_per_m3 = 0.10
```

### Calculation Notes
- Volumes must sum to approximately 1.0 m³ (accounting for compaction)
- 1:3 ratio is typical for construction mortar
- Water ratio may vary based on application

---

## materials.toml

Raw materials used in construction: cement, sand, and steel reinforcement.

### Structure
```toml
[[materials]]
name = "String"                    # Material name (in Arabic)
description = "String"             # Description
material_type = "String"           # "cement", "sand", or "steel"
vendor = "String"                  # Supplier name
price_iqd = Number                 # Price in IQD per unit
unit = "String"                    # Unit: "bag", "m³", "ton", etc.

# Optional fields for cement (bags)
bags_per_unit = Number             # Bags per package
weight_per_bag_kg = Number         # Weight of one bag (kg)
density_kg_per_m3 = Number         # Material density (kg/m³)
```

### Material Types

#### Cement
```toml
[[materials]]
name = "الاسمنت البورتلاندي"
material_type = "cement"
price_iqd_per_bag = 5000
unit = "bag"  # One bag = 50kg typically
weight_per_bag_kg = 50
density_kg_per_m3 = 1400
```

#### Sand
```toml
[[materials]]
name = "الرمل الناعم"
material_type = "sand"
price_iqd_per_m3 = 25000
unit = "m³"
density_kg_per_m3 = 1600
```

#### Steel Reinforcement
```toml
[[materials]]
name = "الروهان - Rolled Steel"
material_type = "steel"
price_iqd = 1000000
unit = "ton"
```

### Calculation Notes
- Prices should be current market rates
- Density affects volume-to-weight conversions
- Steel prices are per ton, regardless of bar diameter

---

## house.toml

Defines the overall house project structure including all floors and special walls.

### Structure
```toml
[house]
total_ground_area_m2 = Number      # Total plot/ground area (m²)
description = "String"             # Project description

[[floors]]
name = "String"                    # Floor name (in Arabic)
area_m2 = Number                   # Floor area (m²)
height_m = Number                  # Floor/wall height (meters)
wall_length_m = Number (optional)  # Total wall length (if not set, calculated)
has_roof = Boolean                 # Whether floor has ceiling/roof above
outside_walls_double = Boolean     # External walls use double layer (optional)

# Optional: Manual roof wall specification
[floors.roof_wall]
wall_length_m = Number             # Roof wall length (optional)
wall_height_m = Number             # Roof wall height (optional)

[[special_walls]]
name = "String"                    # Wall name (in Arabic)
wall_length_m = Number             # Wall length (optional, defaults to ground floor perimeter)
wall_height_m = Number             # Wall height (meters)
```

### Example
```toml
[house]
total_ground_area_m2 = 500.0
description = "مشروع سكني"

[[floors]]
name = "الدور الأرضي - Ground Floor"
area_m2 = 250.0
height_m = 3.0
has_roof = true
outside_walls_double = true

[[floors]]
name = "الدور الأول - First Floor"
area_m2 = 150.0
height_m = 3.0
has_roof = false

[[special_walls]]
name = "جدار الحديقة"
wall_length_m = 40.0
wall_height_m = 2.0
```

### Calculation Notes
- **Wall length calculation**: If `wall_length_m` is omitted for a floor:
  - Assume 1:2 aspect ratio (width:length)
  - Calculate perimeter from floor area
  
- **outside_walls_double**: 
  - `true` = external walls use double layer
  - `false` or omitted = external walls use single layer
  - Internal walls always single layer

- **has_roof**: Whether this floor has a roof/ceiling slab above it
  - Top floor usually `false`
  - Intermediate floors usually `true`

---

## slabs.toml

Concrete floor slab reinforcement specifications with support chairs. Supports both detailed and simplified configurations for rebar, plus chair specifications.

### Detailed Configuration (Reinforcement)
```toml
[[slabs]]
name = "String"                    # Slab name (in Arabic)
tag = "String"                     # Short identifier (e.g., "GF", "FF")
thickness_cm = Number              # Slab thickness (cm)

# Different specs for each layer
[[slabs.layers]]
bar_diameter_mm = Number           # Rebar diameter (mm)
short_direction_spacing_cm = Number # Spacing in short direction (cm)
long_direction_spacing_cm = Number  # Spacing in long direction (cm)

[[slabs.layers]]
bar_diameter_mm = Number
short_direction_spacing_cm = Number
long_direction_spacing_cm = Number
```

### Simplified Configuration (Reinforcement)
```toml
[[slabs]]
name = "String"                    # Slab name (in Arabic)
tag = "String"                     # Short identifier
thickness_cm = Number              # Slab thickness (cm)
bar_diameter_mm = Number           # Same diameter for all layers/directions
spacing_cm = Number                # Same spacing for all layers/directions
number_of_layers = Number (optional) # Number of layers (defaults to 2)
```

### Concrete Chairs Configuration (Bottom Support)
```toml
[slabs.concrete_chairs]
spacing_x_m = Number               # Spacing in X direction (meters, default: 1.2)
spacing_y_m = Number               # Spacing in Y direction (meters, default: 1.2)
height_mm = Number                 # Chair height in mm (default: 100)
weight_per_chair_kg = Number       # Weight per chair in kg (default: 3.0)
```

### Spacer Chairs Configuration (Layer Separator)
```toml
[slabs.spacer_chairs]
spacing_x_m = Number               # Spacing in X direction (meters, default: 1.2)
spacing_y_m = Number               # Spacing in Y direction (meters, default: 1.2)
rod_diameter_mm = Number           # Steel rod diameter in mm (default: 8.0)
bend_height_mm = Number            # Bend height in mm (default: 100)
rod_length_m = Number              # Length of bent rod per chair (default: 0.6)
```

### Example - Detailed with Chairs
```toml
[[slabs]]
name = "الدور الأرضي"
tag = "GF"
thickness_cm = 20.0

[[slabs.layers]]
bar_diameter_mm = 10.0
short_direction_spacing_cm = 15.0
long_direction_spacing_cm = 15.0

[[slabs.layers]]
bar_diameter_mm = 8.0
short_direction_spacing_cm = 20.0
long_direction_spacing_cm = 20.0

[slabs.concrete_chairs]
spacing_x_m = 1.2
spacing_y_m = 1.2
height_mm = 100
weight_per_chair_kg = 3.0

[slabs.spacer_chairs]
spacing_x_m = 1.2
spacing_y_m = 1.2
rod_diameter_mm = 8.0
bend_height_mm = 100
rod_length_m = 0.6
```

### Example - Simplified with Chairs
```toml
[[slabs]]
name = "الدور الأول"
tag = "FF"
thickness_cm = 20.0
bar_diameter_mm = 12.0
spacing_cm = 20.0
number_of_layers = 2

[slabs.concrete_chairs]
spacing_x_m = 1.2
spacing_y_m = 1.2
height_mm = 100
weight_per_chair_kg = 3.0

[slabs.spacer_chairs]
spacing_x_m = 1.2
spacing_y_m = 1.2
rod_diameter_mm = 8.0
bend_height_mm = 100
rod_length_m = 0.6
```

### Steel Weight Calculation
```
Bars per meter = 100 / spacing_cm
Bar weight = D² / 162 kg/m (where D is diameter in mm)
Total bar weight = bars_per_meter × weight_per_meter × slab_area
```

### Chair Calculations
```
Concrete chairs = Slab Area / (spacing_x × spacing_y)
Concrete weight = Quantity × weight_per_chair (typically 3 kg each)

Spacer chairs = Slab Area / (spacing_x × spacing_y)
Spacer weight = Quantity × (rod_length × weight_per_meter)

Weight per meter for rod diameters:
  6mm:  0.222 kg/m
  8mm:  0.395 kg/m (standard)
  10mm: 0.617 kg/m
  12mm: 0.888 kg/m
```

### Calculation Notes
- **Reinforcement**: Two directions (short/long) calculated separately for each layer
- **Concrete chairs**: Hold bottom reinforcement layer off formwork
- **Spacer chairs**: Support top layer above bottom layer (same grid as concrete chairs)
- **Spacing**: Typically 1.0-1.5m on centers (O/C), 1.2m most common
- **Rod diameter**: 8mm most common for 20-30cm slabs
- **Bend height**: 100mm typical for 20-30cm slabs (adjust for different thicknesses)

---

## Configuration Best Practices

### 1. Brick Configuration
- Update prices regularly from local market
- Adjust damage percentage based on actual site conditions (5-10% typical)
- Labor costs should reflect local wages

### 2. Wall Configuration
- Keep mortar thickness consistent (1.0cm standard)
- Double walls for external/perimeter walls
- Single walls for internal walls

### 3. House Configuration
- Calculate wall lengths from floor area if not known
- Set `outside_walls_double = true` for external walls
- Mark top floor with `has_roof = false`

### 4. Slab Configuration
- Use **simplified config** for uniform reinforcement (faster)
- Use **detailed config** for complex patterns (bottom/top different)
- Standard spacing: 15cm (strong), 20cm (standard), 25cm (light)
- Standard diameters: 8mm, 10mm, 12mm, 16mm

### 5. Materials
- Keep a record of material prices with dates
- Update steel prices from market lists regularly
- Adjust density values if using different suppliers

---

## File Locations
```
data/
├── bricks.toml          # Brick types and pricing
├── walls.toml           # Wall layer specifications
├── mortars.toml         # Mortar mix recipes
├── materials.toml       # Raw materials (cement, sand, steel)
├── house.toml           # House project structure
└── slabs.toml           # Slab reinforcement specs
```

---

## Related Files
- `src/types.rs` - Data structure definitions
- `src/config.rs` - Configuration loading functions
- `src/calculations/` - Calculation modules

---

**Last Updated**: 2026-08-17
**Version**: 1.0
