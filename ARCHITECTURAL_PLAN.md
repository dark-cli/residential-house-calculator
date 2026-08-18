# Residential House Calculator - Architectural Redesign Plan

## Current Problems
1. Scattered TOML files with repeated configuration
2. No inheritance/override system for templates
3. Hardcoded fallbacks and defaults in Rust code
4. CLI outputs everything regardless of need
5. No logical grouping of related elements
6. Constants and prices spread across multiple files
7. Difficult to maintain consistency across projects

---

## Vision: Configuration-Driven Tool with Type System

Build a professional construction estimating tool with:
- **Hierarchical configuration** (classes → subclasses → instances with overrides)
- **Type system** (like programming languages: base types → derived types)
- **Construction phasing** (group elements by phase/step)
- **Clean CLI** (minimal by default, optional verbosity)
- **Centralized configuration** (all constants in one logical place)

---

## New Configuration Structure

### Directory Layout
```
config/
├── constants.toml          # Global constants: tax rates, labor rates, defaults
├── materials/
│   ├── base.toml          # Base material definitions (bricks, cement, sand)
│   └── prices.toml        # Material pricing (can be updated without touching base)
├── templates/
│   ├── element-classes.toml    # Class hierarchy: Element → Wall → FoundationWall
│   ├── slabs.toml              # Slab templates with inheritance
│   ├── beams.toml              # Beam templates with inheritance
│   ├── walls.toml              # Wall templates with inheritance
│   ├── stairs.toml             # Stair templates with inheritance
│   └── phases.toml             # Construction phase definitions
├── houses/
│   ├── residential-01.toml     # House project configuration
│   └── residential-02.toml     # Another house project
└── profiles/
    ├── default.toml            # Output profile (what to show/hide)
    ├── verbose.toml            # Detailed breakdown profile
    └── summary.toml            # Executive summary profile
```

---

## 1. Type/Class System

### Concept: Programming Language-like Types

```toml
# Base class definitions
[types.element]
name = "Construction Element"
properties = [
  { name = "tag", type = "string", required = true },
  { name = "order", type = "integer", required = true },
  { name = "cost_override_iqd", type = "float", required = false }
]

[types.material_element]
parent = "element"
properties = [
  { name = "material_type", type = "string", required = true },
  { name = "damage_percentage", type = "float", default = 0.0 }
]

[types.wall]
parent = "material_element"
properties = [
  { name = "wall_length_m", type = "float", required = false },
  { name = "masonry_height_m", type = "float", required = true },
  { name = "wall_type", type = "string", enum = ["single", "double"], default = "double" }
]

[types.foundation_wall]
parent = "wall"
properties = [
  { name = "soil_type", type = "string", default = "standard" },
  { name = "include_waterproofing", type = "bool", default = true }
]

# Instance inherits from type, can override
[[house.elements.walls]]
type = "foundation_wall"  # Inherits all foundation_wall properties
tag = "my_foundation"
wall_length_m = 50.0      # Override
masonry_height_m = 0.6    # Override
soil_type = "clay"        # Type-specific property
```

### Benefits
- **Validation**: Properties checked at parse time
- **Inheritance**: Subclasses inherit parent properties
- **Overrides**: Instances override parent defaults
- **Documentation**: Type system is self-documenting
- **Extensibility**: Easy to add new element types

---

## 2. Inheritance & Overrides System

### Template Hierarchy

```toml
# Base template (no inheritance)
[templates.walls.base_wall]
description = "Base wall template"
wall_type = "double"
brick_damage_percentage = 5.0
worker_cost_iqd_per_m3 = 50000

# Specialized template (inherits from base)
[templates.walls.grade_a_wall]
parent = "base_wall"
brick_type = "grade_a"
brick_damage_percentage = 5.0      # Override base

# Even more specific template
[templates.walls.foundation_grade_a_wall]
parent = "grade_a_wall"
masonry_height_m = 0.6             # Override
# brick_type = "grade_a" inherited from grade_a_wall
# brick_damage_percentage = 5.0 inherited via grade_a_wall

# House-specific override
[[house.elements.walls]]
template_ref = "foundation_grade_a_wall"
tag = "foundation_wall_main"
brick_damage_percentage = 3.0      # Project-specific override
cost_override_iqd = 500000         # Direct cost override
```

### Resolution Order
1. Instance properties
2. Template overrides
3. Parent template properties
4. Constants/defaults

---

## 3. Construction Phases/Steps

### Phase Definition
```toml
[phases]
default_grouping = "phase"  # How to group in output

[[phases.phases]]
tag = "phase_01"
name = "Excavation & Foundation"
description = "Site preparation and foundation work"
order = 1

[[phases.phases]]
tag = "phase_02"
name = "Structural Frame"
description = "Walls, beams, slabs for main structure"
order = 2

[[phases.phases]]
tag = "phase_03"
name = "Roof Access"
description = "Secondary stairs and roof access room"
order = 3
```

### Element Assignment to Phase
```toml
[[house.elements.walls]]
template_ref = "grade_a_wall"
tag = "ground_floor_wall"
phase = "phase_02"         # Assigned to phase

[[house.elements.slabs]]
template_ref = "standard_20cm"
tag = "ground_floor_slab"
phase = "phase_02"         # Same phase = grouped in output
```

### Grouped Output
```
| Phase | Element | Quantity | Unit | Cost |
|-------|---------|----------|------|------|
| Phase 2: Structural Frame | Wall + Slab Group | 104.45 m³ | m³ | 10,355,000 IQD |
| | Beams | 26.84 m³ | m³ | 9,679,492 IQD |
| Phase 2 Subtotal | | | | 20,034,492 IQD |
```

---

## 4. Centralized Constants

### Single Source of Truth

```toml
# config/constants.toml
[global]
currency = "IQD"
project_name = "Residential House Calculator"
version = "2.0.0"

[labor_rates]
brick_worker_iqd_per_m3 = 50000
concrete_worker_iqd_per_m3 = 85000
steel_worker_iqd_per_ton = 150000
formwork_worker_iqd_per_m2 = 15000

[material_ratios]
mortar_percentage = 0.11765        # Calculated once
cement_per_m3_mortar = 0.333
sand_per_m3_mortar = 1.0

[concrete]
mix_c30_price_iqd_per_m3 = 85000
mix_c25_price_iqd_per_m3 = 75000

[waste_percentages]
default = 5.0
high_risk = 10.0
low_risk = 1.5

[formwork]
labor_cost_iqd_per_m2 = 15000
margin_percentage = 15.0

[tax]
vat_percentage = 15.0
contractor_margin_percentage = 10.0
```

---

## 5. Materials Definition

### Unified Materials System

```toml
# config/materials/base.toml
[materials.bricks]
description = "Brick materials available"

[[materials.bricks.types]]
tag = "grade_a"
name = "الطابوق الجمهوري نوع A - Grade A"
description = "Republican Brick Grade A"
dimensions = { length_mm = 240, height_mm = 75, width_mm = 115 }
bricks_per_unit = 17600

[[materials.bricks.types]]
tag = "grade_b"
name = "الطابوق الجمهوري نوع B - Grade B"
dimensions = { length_mm = 240, height_mm = 75, width_mm = 115 }
bricks_per_unit = 17600

# config/materials/prices.toml (Updated independently)
[[materials.brick_prices]]
brick_tag = "grade_a"
unit_price_iqd = 3250000
damage_percentage = 5.0
effective_date = "2024-08-18"

[[materials.brick_prices]]
brick_tag = "grade_b"
unit_price_iqd = 3000000
damage_percentage = 7.0
effective_date = "2024-08-18"
```

---

## 6. CLI Redesign

### Default: Minimal Output

```bash
$ cargo run --project residential-01.toml

# Output only final summary table
| Phase | Element | Quantity | Unit | Cost |
|-------|---------|----------|------|------|
| Foundation | Foundation Raft | 64.00 | m³ | 9,355,099 IQD |
...
| GRAND TOTAL | | | | 64,645,096 IQD |
```

### Optional Verbose Modes

```bash
# Show calculation logs for specific element
$ cargo run --project residential-01.toml --logs foundation_wall
# Output: Detailed calculations for foundation_wall only

# Show all logs
$ cargo run --project residential-01.toml --verbose

# Show specific section
$ cargo run --project residential-01.toml --section phase_02

# Show only cost breakdown (no details)
$ cargo run --project residential-01.toml --costs-only

# Export to JSON for integration
$ cargo run --project residential-01.toml --format json

# Compare two projects
$ cargo run --compare residential-01.toml residential-02.toml
```

### CLI Arguments Structure
```toml
[cli]
# Output control
show_detailed_logs = false
show_phase_breakdown = true
show_element_details = false

# Format
output_format = "table"  # Options: table, json, csv, markdown

# Filtering
phases_to_show = ["phase_01", "phase_02"]
elements_to_show = ["*"]  # "*" = all, or specific tags

# Display options
show_currency_symbol = true
decimal_places = 2
group_by = "phase"  # Options: phase, type, none
```

---

## 7. Code Architecture

### New Module Structure

```
src/
├── main.rs                  # CLI entry point (minimal)
├── config/
│   ├── mod.rs              # Configuration loading
│   ├── loader.rs           # TOML parser
│   ├── validator.rs        # Validation rules
│   └── merger.rs           # Inheritance resolution
├── types/
│   ├── mod.rs              # Type definitions
│   ├── element.rs          # Element base types
│   ├── material.rs         # Material types
│   └── template.rs         # Template system
├── models/
│   ├── house.rs            # House project model
│   ├── element.rs          # Element models
│   └── phase.rs            # Construction phase model
├── calculations/
│   ├── mod.rs              # (Current location)
│   └── ...                 # (No changes needed)
├── output/
│   ├── mod.rs              # Output formatting
│   ├── table.rs            # Table output
│   ├── json.rs             # JSON export
│   └── markdown.rs         # Markdown export
└── cli/
    ├── mod.rs              # CLI handling
    ├── args.rs             # Argument parsing
    └── profiles.rs         # Output profiles
```

### Key Traits

```rust
// Inheritance support
pub trait Inheritable {
    fn parent(&self) -> Option<&Self>;
    fn resolve_property<T>(&self, prop_name: &str) -> T;
}

// Type validation
pub trait Typed {
    fn element_type(&self) -> &str;
    fn validate(&self) -> Result<(), ValidationError>;
}

// Template support
pub trait Template: Inheritable + Typed {
    fn apply_overrides(&mut self, overrides: &Map<String, Value>);
}
```

---

## 8. Migration Strategy

### Phase 1: Configuration
- [ ] Create new TOML structure
- [ ] Write configuration loader
- [ ] Implement inheritance resolver
- [ ] Add type validator

### Phase 2: Type System
- [ ] Define element type hierarchy
- [ ] Implement template inheritance
- [ ] Create override mechanism

### Phase 3: Core Logic
- [ ] Refactor calculations to use new config
- [ ] Update house model
- [ ] Implement phase grouping
- [ ] Update element processing

### Phase 4: CLI & Output
- [ ] Rewrite CLI handler
- [ ] Implement output profiles
- [ ] Add export formats (JSON, CSV)
- [ ] Add filtering/search

### Phase 5: Testing & Documentation
- [ ] Unit tests for configuration
- [ ] Integration tests
- [ ] Update documentation
- [ ] Create example projects

---

## 9. Benefits of New Architecture

### For Developers
- **Maintainability**: Single source of truth for each concept
- **Extensibility**: Easy to add new element types
- **Type Safety**: Configuration validated at load time
- **Testability**: Modular, independent components

### For Users
- **Flexibility**: Override anything at any level
- **Reusability**: Templates can be shared across projects
- **Clarity**: Output shows exactly what's being charged
- **Professional**: Export formats for client presentations

### For Project Management
- **Tracking**: Phase-based progress tracking
- **Grouping**: Logical organization of costs
- **Comparison**: Side-by-side project comparison
- **Scalability**: Handle complex multi-phase projects

---

## 10. Example: New Configuration Format

### Materials (Unified)
```toml
# config/materials/base.toml
[materials.cement]
type = "powder"
density_kg_per_m3 = 1400
weight_per_bag_kg = 50

[materials.sand]
type = "aggregate"
density_kg_per_m3 = 1600
```

### Templates (Hierarchical)
```toml
# config/templates/walls.toml
[templates.wall.base]
wall_type = "double"
mortar_percentage = 0.11765

[templates.wall.grade_a]
parent = "base"
brick_type = "grade_a"
brick_damage_percentage = 5.0

[templates.wall.foundation]
parent = "grade_a"
masonry_height_m = 0.6
```

### House Project (Clean & Simple)
```toml
# config/houses/residential-01.toml
[project]
name = "Residential House 01"
total_area_m2 = 200.0

[phases.01_foundation]
name = "Foundation Work"
elements = ["foundation_raft", "foundation_wall"]

[[elements]]
type = "wall"
template = "foundation"
tag = "foundation_wall"
length_m = 100.0

[[elements]]
type = "slab"
template = "raft_foundation"
tag = "foundation_raft"
area_m2 = 160.0
```

---

## 11. Next Steps

1. **Create configuration structure** - Define new TOML organization
2. **Build config loader** - Parse and validate configurations
3. **Implement type system** - Create inheritance resolver
4. **Refactor calculations** - Adapt to new config system
5. **Redesign CLI** - Implement new output options
6. **Test & Documentation** - Ensure robustness and clarity

---

## Summary

This redesign transforms the calculator from a rigid, code-driven tool into a flexible, configuration-driven professional estimating system. The type system and inheritance model provide the structure needed to scale, while centralized configuration ensures consistency. The new CLI puts the user in control of what information they need, and phase-based grouping enables better project management and client communication.

