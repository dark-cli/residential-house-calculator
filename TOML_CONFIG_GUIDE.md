# TOML Configuration Guide
## House Calculator - Configuration Files Reference

All configuration files are in TOML format and located in the `data/` directory. This guide explains every configuration option.

---

## Table of Contents
1. [bricks.toml](#brickstoml) - Brick Types & Pricing
2. [walls.toml](#wallstoml) - Wall Layer Specifications
3. [mortars.toml](#mortarstoml) - Mortar Mix Ratios
4. [materials.toml](#materialstoml) - Raw Materials
5. [concrete_mixes.toml](#concrete_mixestoml) - Concrete Mix Types
6. [labor_rates.toml](#labor_ratestoml) - Labor Costs
7. [house.toml](#housetoml) - House Project Structure
8. [slabs.toml](#slabstoml) - Concrete Slab Reinforcement
9. [beams.toml](#beamstoml) - Beam Reinforcement
10. [stairs.toml](#stairstoml) - Staircase Reinforcement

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

Defines the overall house project structure including all floors, roof walls, and special walls.

### Structure
```toml
[house]
total_ground_area_m2 = Number      # Total plot/ground area (m²)
description = "String"             # Project description

[[house.floors]]
name = "String"                    # Floor name (in Arabic)
area_m2 = Number                   # Floor area (m²)
height_m = Number                  # Floor/wall height (meters)
wall_length_m = Number (optional)  # Total wall length (if not set, calculated)
has_roof = Boolean                 # Whether floor has ceiling/roof above

# Optional: Manual roof wall specification
[house.floors.roof_wall]
wall_length_m = Number             # Roof wall length (optional)
wall_height_m = Number             # Roof wall height (optional)

[[house.special_walls]]
name = "String"                    # Wall name (in Arabic)
wall_type = "String" (optional)    # Wall type identifier ("foundation_wall", "garden_wall", "fence_wall", etc.)
wall_length_m = Number (optional)  # Wall length (if omitted, defaults to ground floor wall length)
wall_height_m = Number             # Wall height (meters)
```

### Example
```toml
[house]
total_ground_area_m2 = 200.0
description = "مشروع سكني"

[[house.floors]]
name = "الدور الأرضي - Ground Floor"
area_m2 = 160.0
height_m = 3.0
wall_length_m = 104.0
has_roof = true

[[house.floors]]
name = "الدور الأول - First Floor"
area_m2 = 100.0
height_m = 3.0
has_roof = true

# Roof wall for first floor
[house.floors.roof_wall]
wall_length_m = 52.0
wall_height_m = 2.0

[[house.special_walls]]
name = "جدار الأساس - Foundation Wall"
wall_type = "foundation_wall"
# wall_length_m omitted - will use ground floor wall length (104m)
wall_height_m = 1.5

[[house.special_walls]]
name = "جدار الحديقة - Garden Wall"
wall_type = "garden_wall"
wall_length_m = 15.0
wall_height_m = 2.0
```

### Calculation Notes
- **Wall length calculation**: If `wall_length_m` is omitted for a floor:
  - Assume 1:2 aspect ratio (width:length)
  - Calculate perimeter from floor area
  
- **Special wall length defaults**: If `wall_length_m` is omitted for a special wall:
  - Defaults to ground floor `wall_length_m`
  - Shows warning when using default

- **has_roof**: Whether this floor has a roof/ceiling slab above it
  - Top floor usually `false`
  - Intermediate floors usually `true`

- **wall_type**: Optional field to identify wall type for structural calculations
  - Used by foundation beams to determine length
  - Common types: "foundation_wall", "garden_wall", "fence_wall"

---

## concrete_mixes.toml

Defines concrete mix types and their pricing. Different mixes have different strength ratings and costs.

### Structure
```toml
[[concrete_mixes]]
name = "String"                    # Mix name (in Arabic)
code = "String"                    # Mix code (e.g., "C20", "C30")
description = "String"             # Description
cement_ratio_parts = Number        # Parts of cement
sand_ratio_parts = Number          # Parts of sand
aggregate_ratio_parts = Number     # Parts of aggregate
price_iqd_per_m3 = Number          # Price per cubic meter in IQD
usage = "String" (optional)        # Typical usage
```

### Example
```toml
[[concrete_mixes]]
name = "خرسانة C30"
code = "C30"
description = "Concrete mix C30 - 30 MPa"
cement_ratio_parts = 1.0
sand_ratio_parts = 1.5
aggregate_ratio_parts = 3.0
price_iqd_per_m3 = 85000
usage = "Structural slabs, beams, columns"

[[concrete_mixes]]
name = "خرسانة C20"
code = "C20"
description = "Concrete mix C20 - 20 MPa"
cement_ratio_parts = 1.0
sand_ratio_parts = 2.0
aggregate_ratio_parts = 4.0
price_iqd_per_m3 = 65000
usage = "Foundations, general concrete"
```

### Common Mixes
- **C20**: 20 MPa - Foundations, general fill
- **C25**: 25 MPa - Moderate strength
- **C30**: 30 MPa - Structural elements, slabs, beams (default)
- **C35**: 35 MPa - High strength structures

---

## labor_rates.toml

Defines labor costs for different construction activities.

### Structure
```toml
[labor_rates]
# Steel reinforcement labor
steel_labor = { cost_iqd_per_tonne = Number }

# Concrete labor
concrete_labor = { cost_iqd_per_m3 = Number }

# Formwork/shuttering labor
formwork_labor = { cost_iqd_per_m2 = Number }

# Brick laying labor
brick_labor = { cost_iqd_per_m3 = Number }

# Mortar labor
mortar_labor = { cost_iqd_per_m3 = Number }
```

### Example
```toml
[labor_rates]
steel_labor = { cost_iqd_per_tonne = 150000 }
concrete_labor = { cost_iqd_per_m3 = 0 }  # Set to 0 if not applicable
formwork_labor = { cost_iqd_per_m2 = 15000 }
brick_labor = { cost_iqd_per_m3 = 50000 }
mortar_labor = { cost_iqd_per_m3 = 25000 }
```

### Calculation Notes
- All labor costs are per unit as indicated
- Steel labor: Per tonne of reinforcement steel
- Concrete labor: Per cubic meter of concrete
- Formwork labor: Per square meter of formwork area
- Brick labor: Per cubic meter of wall
- Mortar labor: Per cubic meter of mortar

---

## beams.toml

Defines concrete beam sections and their reinforcement specifications. Supports regular beams, wall beams, and strip foundation beams.

### Structure - Regular Beam
```toml
[[beams]]
name = "String"                    # Beam name (in Arabic)
code = "String"                    # Beam section code (e.g., "B300-500")
description = "String"             # Description
width_mm = Number                  # Beam width in millimeters
height_mm = Number                 # Beam height in millimeters

# Main longitudinal bars
[beams.main_reinforcement]
bar_diameter_mm = Number           # Bar diameter in mm
number_of_bars = Number            # Number of bars

# Stirrup reinforcement
[beams.stirrup_reinforcement]
bar_diameter_mm = Number           # Stirrup diameter in mm
spacing_mm = Number                # Spacing between stirrups in mm

# Optional: Additional shrinkage reinforcement
[beams.shrinkage_reinforcement]
bar_diameter_mm = Number           # Bar diameter in mm
number_of_bars = Number            # Number of bars
```

### Structure - Wall Beam
```toml
[[beams]]
name = "String"                    # Beam name
code = "String"                    # Beam code
width_mm = Number                  # Beam width (cross-section width)
height_mm = Number                 # Beam height (slab thickness portion)
beam_use = "wall"                  # Type: "wall"
total_depth_mm = Number            # Total depth including rise above slab
wall_thickness_cm = Number         # Width of supporting wall
wall_length_m = Number             # Length of wall beam
# ... reinforcement sections
```

### Structure - Strip Foundation Beam
```toml
[[beams]]
name = "String"
code = "String"
width_mm = Number                  # Foundation width
height_mm = Number                 # Foundation height
beam_use = "strip_foundation"      # Type: "strip_foundation"
foundation_length_m = Number       # Foundation length (optional, defaults to ground floor)
top_bars_count = Number            # Number of top reinforcement bars
top_bar_diameter_mm = Number       # Top bar diameter
bottom_bars_count = Number         # Number of bottom reinforcement bars
bottom_bar_diameter_mm = Number    # Bottom bar diameter
# ... stirrup section
```

### Example - Wall Beam
```toml
[[beams]]
name = "Wall Beam 250×500"
code = "WB250-500"
description = "Wall beam on perimeter walls"
width_mm = 250.0
height_mm = 500.0
beam_use = "wall"
total_depth_mm = 900.0
wall_thickness_cm = 25.0
wall_length_m = 104.0

[beams.main_reinforcement]
bar_diameter_mm = 12.0
number_of_bars = 6

[beams.stirrup_reinforcement]
bar_diameter_mm = 10.0
spacing_mm = 150.0

[beams.shrinkage_reinforcement]
bar_diameter_mm = 10.0
number_of_bars = 2
```

### Example - Strip Foundation
```toml
[[beams]]
name = "Strip Foundation 60×40"
code = "SF60-40"
description = "Strip foundation beam"
width_mm = 60.0
height_mm = 40.0
beam_use = "strip_foundation"
# foundation_length_m omitted - will use ground floor length
top_bars_count = 4.0
top_bar_diameter_mm = 16.0
bottom_bars_count = 5.0
bottom_bar_diameter_mm = 16.0

[beams.main_reinforcement]
bar_diameter_mm = 16.0
number_of_bars = 0  # Not used for foundations

[beams.stirrup_reinforcement]
bar_diameter_mm = 12.0
spacing_mm = 150.0
```

### Calculation Notes
- **Main bars weight**: `D² / 162 × number_of_bars` kg/m
- **Stirrups**: `(1000 / spacing_mm) × perimeter_m × weight_per_meter`
- **Perimeter**: `2 × (width_mm + height_mm)` mm
- **Wall beams**: Have formwork only on sides (not on bottom or top)
- **Strip foundations**: Top and bottom bars calculated separately
- **Foundation length**: Defaults to ground floor wall length if not set

---

## stairs.toml

Defines staircase configurations with concrete volume and reinforcement calculations.

### Structure
```toml
[[stairs]]
name = "String"                    # Stairs name (in Arabic)
code = "String"                    # Stairs code (e.g., "ST-RES-01")
description = "String"             # Description
tread_depth_cm = Number            # Depth of each step in cm
riser_height_cm = Number           # Height of each riser in cm
number_of_steps = Number           # Total number of steps
flight_width_cm = Number           # Width of staircase in cm
slab_thickness_cm = Number         # Thickness of stair slab in cm
concrete_mix_type = "String"       # Concrete mix code (e.g., "C30")
formwork_cost_iqd = Number         # Fixed formwork cost in IQD

# Main reinforcement (along slope)
[stairs.main_reinforcement]
bar_diameter_mm = Number           # Bar diameter in mm
spacing_cm = Number                # Spacing along slope in cm

# Transverse reinforcement (across slope)
[stairs.transverse_reinforcement]
bar_diameter_mm = Number           # Bar diameter in mm
spacing_cm = Number                # Spacing perpendicular to slope in cm
```

### Example
```toml
[[stairs]]
name = "Residential Stairs"
code = "ST-RES-01"
description = "Single flight residential staircase"
tread_depth_cm = 30.0
riser_height_cm = 17.0
number_of_steps = 20
flight_width_cm = 100.0
slab_thickness_cm = 20.0
concrete_mix_type = "C30"
formwork_cost_iqd = 200000

[stairs.main_reinforcement]
bar_diameter_mm = 16.0
spacing_cm = 15.0

[stairs.transverse_reinforcement]
bar_diameter_mm = 12.0
spacing_cm = 20.0
```

### Calculation Notes
- **Flight length**: `number_of_steps × tread_depth_cm` (horizontal projection)
- **Total rise**: `number_of_steps × riser_height_cm` (vertical height)
- **Inclined length**: `√(flight_length² + total_rise²)` (actual slab length)
- **Concrete volume**: `(inclined_length × width × thickness) + (0.5 × tread × riser × steps × width)`
- **Main bars**: Placed along slope, calculated from flight width and spacing
- **Transverse bars**: Placed perpendicular to slope, calculated from inclined length and spacing
- **Bar weight**: `D² / 162 × count` kg/m

### Standard Dimensions
- **Tread**: 28-30 cm (step width)
- **Riser**: 15-18 cm (step height)
- **Flight width**: 80-120 cm
- **Slab thickness**: 14-20 cm
- **Main bars**: 12-16mm @ 10-20cm spacing
- **Transverse bars**: 8-12mm @ 15-25cm spacing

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

## Raft Foundation Slabs

Raft slabs are foundation slabs that sit directly on the ground with only top reinforcement (no bottom layer).

### Structure
```toml
[[slabs]]
name = "String"                    # Slab name (in Arabic)
tag = "String"                     # Short identifier (e.g., "RAFT")
slab_type = "raft"                 # Type: "raft"
thickness_cm = Number              # Slab thickness (cm)
concrete_mix_type = "String"       # Concrete mix (e.g., "C30")

# Simplified config: only top reinforcement
bar_diameter_mm = Number           # Bar diameter in mm
spacing_cm = Number                # Spacing in cm (typically 200mm for raft)
number_of_layers = 1               # Only one layer (top reinforcement)

# Note: No concrete_chairs or spacer_chairs for raft foundations
```

### Example
```toml
[[slabs]]
name = "الأساس الطوفي - Raft Foundation"
tag = "RAFT"
slab_type = "raft"
thickness_cm = 20.0
concrete_mix_type = "C30"

bar_diameter_mm = 12.0
spacing_cm = 200.0
number_of_layers = 1  # Only top reinforcement
```

### Raft Foundation Characteristics
- **Single layer reinforcement**: Only top bars (no bottom layer)
- **Sits on ground**: No support chairs needed
- **Wider spacing**: Typically 200-250mm (compared to 15-20cm for floor slabs)
- **Larger diameter bars**: 12-16mm typical (compared to 8-10mm for floors)
- **No formwork on bottom**: Only top and sides require formwork
- **Higher concrete strength**: Typically C30 or higher

### Calculation Notes for Rafts
- **Bars per meter**: `100 / spacing_cm` (same formula)
- **Bar weight**: `D² / 162 × bars_per_meter × slab_area` kg
- **Concrete volume**: `area × thickness` (straightforward calculation)
- **No chairs**: Raft sits directly on ground preparation
- **Wider spacing**: 200mm reduces steel quantity significantly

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
├── bricks.toml              # Brick types and pricing
├── walls.toml               # Wall layer specifications
├── mortars.toml             # Mortar mix recipes
├── materials.toml           # Raw materials (cement, sand, steel)
├── concrete_mixes.toml      # Concrete mix types and pricing
├── labor_rates.toml         # Labor costs for construction activities
├── house.toml               # House project structure
├── slabs.toml               # Slab reinforcement specs
├── beams.toml               # Beam reinforcement specifications
└── stairs.toml              # Staircase reinforcement specs
```

---

## CLI Arguments

**Wall Type Selection** (Default: double layer):
```bash
./house_calculator --wall-type single      # Use single layer walls (12cm)
./house_calculator --wall-type double      # Use double layer walls (25cm) [DEFAULT]
```

**Output Options**:
```bash
./house_calculator --no-show-table         # Disable table output
./house_calculator -v, --verbose           # Show detailed calculation steps
./house_calculator -d, --debug             # Print all calculation steps
```

---

## Related Files
- `src/types.rs` - Data structure definitions
- `src/config.rs` - Configuration loading functions
- `src/calculations/` - Calculation modules
- `src/app_config.rs` - CLI argument parsing

---

## Default Settings
- **Wall Type**: Double layer (25cm)
- **Concrete Mix**: C30 (85,000 IQD/m³)
- **Steel Labor**: 150,000 IQD/tonne
- **Formwork Labor**: 15,000 IQD/m²

---

**Last Updated**: 2026-08-17
**Version**: 2.0
