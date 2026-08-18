# Pragmatic Improvements - Minimal Changes, Maximum Impact

## Goal
Improve existing system step-by-step. Only change what's necessary or makes obvious sense.

---

## 1. Fix Materials Definition

**Current Problem**: Materials contain pricing info (`bricks_per_unit`, prices). Should only contain physical properties.

**Change**:

```toml
# data/materials.toml - ONLY physical properties

[[bricks]]
tag = "grade_a"
name = "الطابوق الجمهوري نوع A"
description = "Republican Brick Grade A"
# Only physical properties:
height_cm = 7.5
length_cm = 24.0
width_cm = 11.5
```

**Move pricing to new file**:

```toml
# data/prices.toml - ALL pricing and cost info

[[brick_prices]]
brick_tag = "grade_a"
unit_price_iqd = 3250000
bricks_per_unit = 17600          # Moved here
damage_percentage = 5.0           # Moved here
worker_price_iqd_per_m3 = 50000  # Moved here
effective_date = "2024-08-18"
```

**Result**: 
- Materials = Physical facts (never change)
- Prices = Cost data (update easily, track changes by date)

---

## 2. Centralize Constants

**Current**: Constants scattered in code (line 1400 kg/m³, 50kg bag, etc.)

**New**: Single file

```toml
# data/constants.toml

[cement]
density_kg_per_m3 = 1400
weight_per_bag_kg = 50
price_iqd_per_bag = 5000

[sand]
price_iqd_per_m3 = 25000

[mortar]
cement_volume_per_m3 = 0.333
sand_volume_per_m3 = 1.0
mortar_percentage = 0.11765

[labor_rates]
brick_worker_iqd_per_m3 = 50000
concrete_worker_iqd_per_m3 = 85000
steel_worker_per_tonne = 150000
formwork_worker_iqd_per_m2 = 15000

[formwork]
raft_foundation_bottom = false
slab_overhead_m = 3.0
labor_cost_iqd_per_m2 = 15000

[concrete]
c30_price_iqd_per_m3 = 85000
c25_price_iqd_per_m3 = 75000
c20_price_iqd_per_m3 = 70000
```

**Benefit**: One place to check/change all numbers.

---

## 3. Simple Template Inheritance (Just What We Need)

**Current**: Every element references full template, no reuse.

**Add to templates** (slabs, beams, walls):

```toml
# data/walls.toml

[[wall_types]]
tag = "base"
description = "Base wall settings"
mortar_thickness_cm = 1.0
# No other properties - just defaults

[[wall_types]]
tag = "foundation_wall"
description = "Foundation wall"
parent = "base"              # NEW: inherit from base
masonry_height_m = 0.6

[[wall_types]]
tag = "floor_walls"
parent = "base"              # NEW: inherit from base
masonry_height_m = 2.7
```

Then in house.toml:
```toml
[[house.elements.walls]]
tag = "foundation_wall"
wall_type = "foundation_wall"  # Automatically gets defaults from parent
brick_type = "grade_a"
# Fewer properties needed, rest inherited
```

**Benefit**: Less repetition, consistent defaults.

---

## 4. Simple Phase/Grouping (Just Tags)

**Current**: No grouping in output.

**Add phase tag to elements**:

```toml
[[house.elements.walls]]
tag = "foundation_wall"
phase = "Foundation"           # NEW: optional grouping
wall_type = "foundation_wall"

[[house.elements.walls]]
tag = "ground_floor"
phase = "Structure"            # Group under "Structure"

[[house.elements.slabs]]
tag = "ground_floor_slab"
phase = "Structure"            # Same phase = grouped in output
```

**Updated output**:
```
| Phase | Element | Quantity | Unit | Cost |
|-------|---------|----------|------|------|
| Foundation | foundation_wall | 16.10 | m³ | 2,178,636 |
| Structure | ground_floor wall | 72.45 | m³ | 7,553,864 |
| Structure | ground_floor slab | 32.00 | m³ | 9,490,481 |
| Structure Subtotal | | | | 17,044,345 |
```

**Benefit**: Grouped output, easier to follow construction sequence.

---

## 5. Simple CLI Flags (No Major Rewrite)

**Add to main.rs**:

```rust
// Parse these flags
--no-logs       // Skip detailed calculations, just table
--show-logs     // Show all calculations (current behavior)
--section <tag> // Show only specific element
--phase <name>  // Show only specific phase
--costs-only    // Show only cost summary
```

Default: `--no-logs` (minimal output)

**Result**: Users get clean table by default, can drill down if needed.

---

## 6. Simple File Organization

**Current structure - KEEP IT**:
```
data/
├── bricks.toml          ✓ Keep
├── materials.toml       ✓ Keep
├── concrete_mixes.toml  ✓ Keep
├── slabs.toml          ✓ Keep
├── beams.toml          ✓ Keep
├── stairs.toml         ✓ Keep
├── walls.toml          ✓ Keep
├── house.toml          ✓ Keep
├── labor_rates.toml    ✓ Keep
└── fixed_costs.toml    ✓ Keep

NEW:
├── prices.toml         + Add (move pricing from materials)
├── constants.toml      + Add (centralize hardcoded values)
└── profiles.toml       + Add (optional - output control)
```

**No file reorganization needed** - just add new files, move content.

---

## Implementation Order (Practical)

### Week 1: Foundation
- [ ] Create `prices.toml`, move brick pricing
- [ ] Create `constants.toml`, move hardcoded values
- [ ] Update code to read from new files
- **Result**: Same functionality, better organized

### Week 2: Usability  
- [ ] Add simple phase tagging to house.toml
- [ ] Update output to group by phase
- [ ] Add `--no-logs` flag
- **Result**: Cleaner output, better control

### Week 3: Polish
- [ ] Add template inheritance to walls/beams/slabs
- [ ] Add section/phase filtering flags
- [ ] Update documentation
- **Result**: Less repetition, more flexibility

---

## What We're NOT Doing

❌ Learning MasterFormat or IFC standards  
❌ Redesigning TOML structure completely  
❌ Building type system or inheritance engine  
❌ Rewriting core calculations  
❌ Database migration  

---

## What We ARE Doing

✅ Organizing existing data better  
✅ Moving pricing to one place  
✅ Centralizing constants  
✅ Adding simple grouping (phases)  
✅ Improving CLI (less output by default)  
✅ Keeping your existing structure  

---

## Result

Same tool, better organized, easier to maintain/update, better user experience. Ready to ship on your deadline.

