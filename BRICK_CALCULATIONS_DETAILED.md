# Brick Calculations - Complete Mathematical Breakdown

## STEP 1: Calculate Bricks per 1 m³

### Input Values (Fixed for all calculations):
- Brick Length: 240 mm = 0.24 m
- Brick Height: 75 mm = 0.075 m
- Brick Width: 115 mm = 0.115 m
- Mortar Thickness (between bricks): 10 mm = 0.01 m

### Formula:
```
Bricks per m³ = 1 / (brick_length × (brick_height + mortar) × wall_thickness)
```

### For Double-Layer Wall (230mm thick):
```
wall_thickness = 2 × brick_width = 2 × 0.115 = 0.230 m

Bricks per m³ = 1 / (0.24 × (0.075 + 0.01) × 0.230)
              = 1 / (0.24 × 0.085 × 0.230)
              = 1 / 0.004692
              = 213.14 bricks
```

---

## STEP 2: Calculate Mortar Volume per 1 m³

### Input Values:
- Brick Height: 75 mm = 0.075 m
- Mortar Thickness: 10 mm = 0.01 m

### Formula:
```
Mortar percentage = mortar_thickness / (brick_height + mortar_thickness)
Mortar volume per m³ = mortar_percentage × 1 m³
```

### Calculation:
```
Mortar percentage = 0.01 / (0.075 + 0.01)
                  = 0.01 / 0.085
                  = 0.11765 (11.765%)

Mortar volume per m³ = 0.11765 × 1.0 = 0.11765 m³
```

**Note:** This percentage is the SAME for both single-layer and double-layer walls because mortar joints run vertically between brick rows, independent of wall thickness.

---

## STEP 3: Calculate Total Mortar Cost per m³

### Input Values (from materials.toml):
- Cement Volume per m³ of mortar: 0.333 m³
- Sand Volume per m³ of mortar: 1.0 m³
- Cement Price: 5,000 IQD per 50kg bag
- Cement Density: 1,400 kg/m³
- Sand Price: 25,000 IQD per m³

### Cement Cost Calculation:
```
Step 1: Calculate cement volume needed
  Cement volume = 0.333 × 0.11765 m³ of mortar = 0.03918 m³

Step 2: Convert volume to weight
  Cement weight = 0.03918 m³ × 1,400 kg/m³ = 54.85 kg

Step 3: Calculate bags needed
  Bags needed = ceil(54.85 kg ÷ 50 kg/bag) = ceil(1.097) = 2 bags

Step 4: Calculate cement cost
  Cement cost = 2 bags × 5,000 IQD/bag = 10,000 IQD
```

### Sand Cost Calculation:
```
Step 1: Calculate sand volume needed
  Sand volume = 1.0 × 0.11765 m³ of mortar = 0.11765 m³

Step 2: Calculate sand cost
  Sand cost = 0.11765 m³ × 25,000 IQD/m³ = 2,941 IQD
```

### Total Mortar Cost per m³:
```
Total Mortar Cost = Cement Cost + Sand Cost
                  = 10,000 + 2,941
                  = 12,941 IQD/m³

This is CONSTANT for all wall types (single and double layer)
```

---

## STEP 4: Calculate Brick Material Cost per m³ for Each Type

### Formula:
```
Effective Price per Brick = (Unit Price ÷ Bricks per Unit) × (1 + Damage%)
Brick Material Cost = Bricks per m³ × Effective Price per Brick
```

---

## DETAILED CALCULATIONS BY BRICK TYPE

---

### GRADE A - الطابوق الجمهوري نوع A

#### Input Values (from bricks.toml):
```
Unit Price: 3,250,000 IQD
Bricks per Unit: 17,600 bricks
Damage Percentage: 5%
Worker Cost: 50,000 IQD/m³
```

#### Step-by-Step Calculation:

**Step 1: Price per brick**
```
Price per brick = 3,250,000 IQD ÷ 17,600
                = 184.66 IQD/brick
```

**Step 2: Effective price (including 5% damage)**
```
Effective price = 184.66 × (1 + 5/100)
                = 184.66 × 1.05
                = 193.89 IQD/brick
```

**Step 3: Double-Layer Wall (230mm)**
```
Brick Material Cost = 213.14 × 193.89
                    = 41,324 IQD/m³

Total Cost per m³ = Brick Material + Worker + Mortar
                  = 41,324 + 50,000 + 12,941
                  = 104,265 IQD/m³ ✓ (Current project)
```

---

### GRADE B - الطابوق الجمهوري نوع B

#### Input Values (from bricks.toml):
```
Unit Price: 3,000,000 IQD
Bricks per Unit: 17,600 bricks
Damage Percentage: 7%
Worker Cost: 50,000 IQD/m³
```

#### Calculation:

**Price per brick**
```
Price per brick = 3,000,000 ÷ 17,600 = 170.45 IQD/brick
```

**Effective price (7% damage)**
```
Effective price = 170.45 × 1.07 = 182.18 IQD/brick
```

**Double-Layer Wall**
```
Brick Material = 213.14 × 182.18 = 38,851 IQD/m³
Total = 38,851 + 50,000 + 12,941 = 101,792 IQD/m³
```

---

### GRADE C - الطابوق الجمهوري نوع C

#### Input Values (from bricks.toml):
```
Unit Price: 2,500,000 IQD
Bricks per Unit: 17,600 bricks
Damage Percentage: 10%
Worker Cost: 50,000 IQD/m³
```

#### Calculation:

**Price per brick**
```
Price per brick = 2,500,000 ÷ 17,600 = 142.05 IQD/brick
```

**Effective price (10% damage)**
```
Effective price = 142.05 × 1.10 = 156.25 IQD/brick
```

**Double-Layer Wall**
```
Brick Material = 213.14 × 156.25 = 33,305 IQD/m³
Total = 33,305 + 50,000 + 12,941 = 96,246 IQD/m³
```

---

### RED BRICK - الطابوق الأحمر (Premium)

#### Input Values (from bricks.toml):
```
Unit Price: 5,000,000 IQD
Bricks per Unit: 17,600 bricks
Damage Percentage: 1.5%
Worker Cost: 60,000 IQD/m³
```

#### Calculation:

**Price per brick**
```
Price per brick = 5,000,000 ÷ 17,600 = 284.09 IQD/brick
```

**Effective price (1.5% damage)**
```
Effective price = 284.09 × 1.015 = 288.45 IQD/brick
```

**Double-Layer Wall**
```
Brick Material = 213.14 × 288.45 = 61,483 IQD/m³
Total = 61,483 + 60,000 + 12,941 = 134,424 IQD/m³
```

---

## SUMMARY TABLE

### Double-Layer Walls (230mm thick)

| Brick Type | Price per 17,600 | Effective Price/Brick | Brick Material/m³ | Labor/m³ | Mortar/m³ | **TOTAL/m³** |
|------------|------------------|----------------------|-------------------|----------|-----------|--------------|
| **Grade A** | 3,250,000 IQD | 193.89 IQD | 41,324 IQD | 50,000 IQD | 12,941 IQD | **104,265 IQD** ✓ |
| **Grade B** | 3,000,000 IQD | 182.18 IQD | 38,851 IQD | 50,000 IQD | 12,941 IQD | **101,792 IQD** |
| **Grade C** | 2,500,000 IQD | 156.25 IQD | 33,305 IQD | 50,000 IQD | 12,941 IQD | **96,246 IQD** |
| **Red Brick** | 5,000,000 IQD | 288.45 IQD | 61,483 IQD | 60,000 IQD | 12,941 IQD | **134,424 IQD** |

---

## KEY FORMULAS USED IN CODE

### 1. Bricks per m³ (brick_calculations.rs)
```rust
bricks_per_m3 = 1.0 / (brick_length_m × (brick_height_m + mortar_m) × wall_thickness_m)
```

### 2. Effective Brick Price (brick_calculations.rs)
```rust
effective_price = (unit_price / bricks_per_unit) × (1 + damage_percentage / 100)
```

### 3. Brick Material Cost per m³ (brick_calculations.rs)
```rust
material_cost = bricks_per_m3 × effective_price
```

### 4. Brick Total Cost per m³ (brick_calculations.rs)
```rust
total_cost = material_cost + worker_cost_per_m3
```

### 5. Mortar Volume per m³ (wall_materials_calculations.rs)
```rust
mortar_volume = mortar_thickness / (brick_height + mortar_thickness)
```

### 6. Mortar Cost per m³ (mortar_calculations.rs)
```rust
cement_volume = mortar_volume × cement_volume_per_m3_of_mortar
sand_volume = mortar_volume × sand_volume_per_m3_of_mortar
cement_cost = ceil(cement_volume × cement_density / weight_per_bag) × price_per_bag
sand_cost = sand_volume × price_per_m3
total_mortar_cost = cement_cost + sand_cost
```

### 7. Total Wall Cost per m³ (wall_materials_calculations.rs)
```rust
total_cost = brick_material_cost + brick_labor_cost + mortar_cost
```

---

## CONSTANTS USED

| Constant | Value | Source |
|----------|-------|--------|
| Brick Length | 240 mm (0.24 m) | bricks.toml |
| Brick Height | 75 mm (0.075 m) | bricks.toml |
| Brick Width | 115 mm (0.115 m) | bricks.toml |
| Mortar Thickness | 10 mm (0.01 m) | walls.toml |
| Cement Volume Ratio | 0.333 m³/m³ mortar | mortars.toml |
| Sand Volume Ratio | 1.0 m³/m³ mortar | mortars.toml |
| Cement Price | 5,000 IQD/bag | materials.toml |
| Cement Bag Weight | 50 kg | materials.toml |
| Cement Density | 1,400 kg/m³ | materials.toml |
| Sand Price | 25,000 IQD/m³ | materials.toml |

---

## VERIFICATION

✓ **Grade A Double-Layer:** 41,324 + 50,000 + 12,941 = **104,265 IQD/m³**
  - Matches project output for all Grade A walls
  - Used in current project for all walls

✓ **Mortar Cost:** Constant at **12,941 IQD/m³**
  - Same for single and double-layer walls
  - Represents 11.765% of wall volume
  - Independent of wall thickness

✓ **Brick Count Ratio:** Single-layer has 2× bricks
  - Single: 426.28 bricks/m³
  - Double: 213.14 bricks/m³
  - Ratio: 426.28 ÷ 213.14 = 2.00 ✓

