# Beam Calculation Rules and Steps

## Overview
Beams are calculated based on their type: **Wall Beams** or **Strip Foundations**. Each has different reinforcement patterns and calculation formulas.

---

## Wall Beam Calculations

### Rule
**Total Steel Cost = (Steel Weight per meter × Total Length) × Steel Labor Rate**

### Steel Weight Composition
Wall beams consist of three reinforcement components:

1. **Main Bars (Longitudinal)**
   - Formula: `Weight (kg/m) = D² / 162` where D = diameter in mm
   - Convert to tonnes: divide by 1000
   - Total per meter = weight_per_m × number_of_bars

2. **Stirrups (Transverse)**
   - Stirrups per meter = `1000 / spacing_mm`
   - Stirrup perimeter (base) = `2 × (width_mm + height_mm)`
   - Stirrup perimeter (adjusted) = `base perimeter × 1.15` (accounts for bending at corners + hook length at ends)
   - Weight per stirrup = `(D² / 162) × perimeter_m`
   - Total per meter = stirrups_per_m × weight_per_stirrup

3. **Shrinkage Reinforcement (Additional bars)**
   - Formula: Same as main bars
   - Typically 2 bars of smaller diameter (e.g., 10mm)
   - Weight = `(D² / 162) × number_of_bars`

### Total Calculation
```
Total Steel (tonnes) = (Main + Stirrups + Shrinkage) × Length (m)
Cost = Total Steel × Labor Rate (IQD/tonne)
```

### Example: Wall Beam 250×500mm with 53.67m length
- Main: 6 bars × 12mm = 6 × 0.0885 kg/m = 0.531 kg/m = 0.000531 t/m
- Stirrups: 10mm @ 150mm spacing
  - Per meter: 1000/150 = 6.67 stirrups
  - Base perimeter: 2 × (250 + 500) = 1500mm = 1.5m
  - Adjusted perimeter (×1.15): 1.5m × 1.15 = 1.725m
  - Per stirrup: 0.617 kg/m × 1.725m = 1.064 kg
  - Total: 6.67 × 1.064 = 7.10 kg/m = 0.00710 t/m
- Shrinkage: 2 bars × 10mm = 0.00123 t/m
- **Total per meter: 0.00886 tonnes**
- **Total for 53.67m: 0.476 tonnes**
- **Cost: 0.476 × 150,000 = 71,400 IQD**

---

## Strip Foundation Calculations

### Rule
**Total Steel Cost = (Top Bars + Bottom Bars) × Length × Steel Labor Rate**

### Steel Weight Composition
Strip foundations have separate top and bottom reinforcement:

1. **Top Bars**
   - Formula: Weight = `(D² / 162) × number_of_bars`
   - Per meter: weight in tonnes/m

2. **Bottom Bars**
   - Formula: Same as top bars
   - Usually more bars/larger diameter than top

### Total Calculation
```
Total Steel per meter = Top Weight + Bottom Weight
Total Steel (tonnes) = (Top + Bottom) × Length (m)
Cost = Total Steel × Labor Rate (IQD/tonne)
```

### Example: Strip Foundation 60×40mm with 104m length
- Top: 4 bars × 16mm = (256/162) × 4 = 6.32 kg/m
- Bottom: 5 bars × 16mm = (256/162) × 5 = 7.90 kg/m
- **Total per meter: 14.22 kg/m = 0.01422 tonnes**
- **Total for 104m: 1.48 tonnes**
- **Cost: 1.48 × 150,000 = 221,867 IQD**

---

## Error Handling

### Required Parameters
- **Length** (length_m) - REQUIRED
  - Must be either:
    - Explicitly set in house configuration, OR
    - Derived from floor_index + calculated floor perimeter
  - Throws error if both missing
  
- **Wall Beam**: main_reinforcement, stirrup_reinforcement required
- **Strip Foundation**: top_bars_count, top_bar_diameter_mm, bottom_bars_count, bottom_bar_diameter_mm required

### Silent Failures Not Allowed
If required parameters are missing, the calculator will throw an error with details instead of silently using defaults.

---

## Steel Labor Rates (from labor_rates.toml)
- **Steel Labor**: 150,000 IQD per tonne

## Steel Weight Formula (Standard)
- **Weight per meter**: `D² / 162` (kg/m)
- Where D = diameter in millimeters
- Common sizes:
  - 8mm: 0.395 kg/m
  - 10mm: 0.617 kg/m
  - 12mm: 0.888 kg/m
  - 16mm: 1.579 kg/m
  - 20mm: 2.466 kg/m

---

## Key Points
✅ All calculations multiply by **total length**  
✅ No costs are for "1m only"  
✅ Required parameters must be provided  
✅ Errors thrown for missing critical data  
✅ Results show total steel weight in table
