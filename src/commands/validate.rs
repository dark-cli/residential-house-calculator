//! `validate` subcommand: load every config and report every inconsistency
//! at once. Exits non-zero if any errors are found.

use std::path::Path;
use std::process::ExitCode;

use crate::layers::input::*;
use crate::types::*;

/// Cross-check the loaded configuration and return one message per problem.
/// Empty vec means "all clear."
pub fn validate_configs(
    house: &HouseConfig,
    slabs: &SlabsConfig,
    beams: &BeamsConfig,
    stairs: &StairsesConfig,
    _walls: &WallsConfig,
    bricks: &BricksConfig,
    concrete_mixes: &ConcreteMixesConfig,
    materials: &MaterialsProductConfig,
    mortars: &MortarsConfig,
) -> Vec<String> {
    let mut errors = Vec::new();

    // ── Defaults declared in materials.toml/mortars.toml exist ─────────────
    check_default_tags(materials, mortars, &mut errors);

    // ── Template `concrete_mix_type` matches a concrete_mixes entry ────────
    let known_mixes: Vec<&str> = concrete_mixes
        .concrete_mixes.iter().map(|m| m.code.as_str()).collect();
    for s in &slabs.slabs {
        if !known_mixes.contains(&s.concrete_mix_type.as_str()) {
            errors.push(format!(
                "slab template '{}': concrete_mix_type '{}' not in concrete_mixes.toml",
                s.tag, s.concrete_mix_type
            ));
        }
    }
    for b in &beams.beams {
        if !known_mixes.contains(&b.concrete_mix_type.as_str()) {
            errors.push(format!(
                "beam template '{}': concrete_mix_type '{}' not in concrete_mixes.toml",
                b.code, b.concrete_mix_type
            ));
        }
    }
    for st in &stairs.stairs {
        if !known_mixes.contains(&st.concrete_mix_type.as_str()) {
            errors.push(format!(
                "stairs template '{}': concrete_mix_type '{}' not in concrete_mixes.toml",
                st.code, st.concrete_mix_type
            ));
        }
    }

    // Wall variants (Single/Double) are only required when a run selects
    // them via --wall-type; not checked here.

    // ── Element tags: no duplicates within a kind ─────────────────────────
    check_unique_tags("slab", &house.house.elements.slabs.iter().map(|e| e.tag.as_str()).collect::<Vec<_>>(), &mut errors);
    check_unique_tags("beam", &house.house.elements.beams.iter().map(|e| e.tag.as_str()).collect::<Vec<_>>(), &mut errors);
    check_unique_tags("stairs", &house.house.elements.stairs.iter().map(|e| e.tag.as_str()).collect::<Vec<_>>(), &mut errors);
    check_unique_tags("wall", &house.house.elements.walls.iter().map(|e| e.tag.as_str()).collect::<Vec<_>>(), &mut errors);

    // ── Element cross-references ──────────────────────────────────────────
    let n_floors = house.house.floors.len();
    let known_slab_templates: Vec<&str> = slabs.slabs.iter().map(|s| s.tag.as_str()).collect();
    let known_beam_templates: Vec<&str> = beams.beams.iter().map(|b| b.code.as_str()).collect();
    let known_stairs_templates: Vec<&str> = stairs.stairs.iter().map(|s| s.code.as_str()).collect();
    let known_bricks: Vec<&str> = bricks.bricks.iter().map(|b| b.tag.as_str()).collect();
    let known_cements: Vec<&str> = materials.cement().iter().map(|c| c.tag.as_str()).collect();
    let known_sands: Vec<&str> = materials.sand().iter().map(|s| s.tag.as_str()).collect();
    let known_steels: Vec<&str> = materials.steel().iter().map(|s| s.tag.as_str()).collect();
    let known_mortars: Vec<&str> = mortars.mortars.iter().map(|m| m.mix_type.as_str()).collect();

    for s in &house.house.elements.slabs {
        if !known_slab_templates.contains(&s.template_ref.as_str()) {
            errors.push(format!(
                "slab '{}': template_ref '{}' not found in slabs.toml", s.tag, s.template_ref
            ));
        }
        if let Some(idx) = s.floor_index {
            if idx >= n_floors {
                errors.push(format!(
                    "slab '{}': floor_index {} is out of bounds ({} floors defined)",
                    s.tag, idx, n_floors
                ));
            }
        }
        if s.area_m2.is_none() && s.floor_index.is_none() {
            errors.push(format!(
                "slab '{}': needs either `area_m2` or `floor_index`", s.tag
            ));
        }
        if let Some(tag) = &s.steel_tag {
            if !known_steels.contains(&tag.as_str()) {
                errors.push(format!(
                    "slab '{}': steel_tag '{}' not in materials.toml", s.tag, tag
                ));
            }
        }
    }

    for b in &house.house.elements.beams {
        if !known_beam_templates.contains(&b.template_ref.as_str()) {
            errors.push(format!(
                "beam '{}': template_ref '{}' not found in beams.toml", b.tag, b.template_ref
            ));
        }
        if let Some(idx) = b.floor_index {
            if idx >= n_floors {
                errors.push(format!(
                    "beam '{}': floor_index {} is out of bounds ({} floors defined)",
                    b.tag, idx, n_floors
                ));
            }
        }
        if b.length_m.is_none() && b.floor_index.is_none() {
            errors.push(format!(
                "beam '{}': needs either `length_m` or `floor_index`", b.tag
            ));
        }
    }

    for st in &house.house.elements.stairs {
        if !known_stairs_templates.contains(&st.template_ref.as_str()) {
            errors.push(format!(
                "stairs '{}': template_ref '{}' not found in stairs.toml", st.tag, st.template_ref
            ));
        }
        if let Some(tag) = &st.steel_tag {
            if !known_steels.contains(&tag.as_str()) {
                errors.push(format!(
                    "stairs '{}': steel_tag '{}' not in materials.toml", st.tag, tag
                ));
            }
        }
    }

    for w in &house.house.elements.walls {
        if !known_bricks.contains(&w.brick_type.as_str()) {
            errors.push(format!(
                "wall '{}': brick_type '{}' not in bricks.toml", w.tag, w.brick_type
            ));
        }
        if let Some(idx) = w.floor_index {
            if idx >= n_floors {
                errors.push(format!(
                    "wall '{}': floor_index {} is out of bounds ({} floors defined)",
                    w.tag, idx, n_floors
                ));
            }
        }
        match w.wall_type {
            WallElementType::FoundationWall | WallElementType::FloorWalls => {
                if w.floor_index.is_none() {
                    errors.push(format!(
                        "wall '{}': type {:?} requires floor_index", w.tag, w.wall_type
                    ));
                }
            }
            WallElementType::Double => {
                if w.floor_index.is_none() && w.wall_length_m.is_none() {
                    errors.push(format!(
                        "wall '{}': double wall requires floor_index or wall_length_m", w.tag
                    ));
                }
            }
        }
        if let Some(tag) = &w.cement_tag {
            if !known_cements.contains(&tag.as_str()) {
                errors.push(format!(
                    "wall '{}': cement_tag '{}' not in materials.toml", w.tag, tag
                ));
            }
        }
        if let Some(tag) = &w.sand_tag {
            if !known_sands.contains(&tag.as_str()) {
                errors.push(format!(
                    "wall '{}': sand_tag '{}' not in materials.toml", w.tag, tag
                ));
            }
        }
        if let Some(tag) = &w.mortar_tag {
            if !known_mortars.contains(&tag.as_str()) {
                errors.push(format!(
                    "wall '{}': mortar_tag '{}' not in mortars.toml", w.tag, tag
                ));
            }
        }
    }

    errors
}

fn check_default_tags(
    materials: &MaterialsProductConfig,
    mortars: &MortarsConfig,
    errors: &mut Vec<String>,
) {
    if !materials.cement().iter().any(|c| c.tag == materials.default_cement) {
        errors.push(format!(
            "materials.toml: default_cement '{}' has no matching [[cement]] entry",
            materials.default_cement
        ));
    }
    if !materials.sand().iter().any(|s| s.tag == materials.default_sand) {
        errors.push(format!(
            "materials.toml: default_sand '{}' has no matching [[sand]] entry",
            materials.default_sand
        ));
    }
    if !materials.steel().iter().any(|s| s.tag == materials.default_steel) {
        errors.push(format!(
            "materials.toml: default_steel '{}' has no matching [[steel]] entry",
            materials.default_steel
        ));
    }
    if !mortars.mortars.iter().any(|m| m.mix_type == mortars.default_mortar) {
        errors.push(format!(
            "mortars.toml: default_mortar '{}' has no matching [[mortars]] entry",
            mortars.default_mortar
        ));
    }
}

fn check_unique_tags(kind: &str, tags: &[&str], errors: &mut Vec<String>) {
    for (i, tag) in tags.iter().enumerate() {
        if tags[..i].contains(tag) {
            errors.push(format!("duplicate {} tag '{}'", kind, tag));
        }
    }
}

/// The CLI entry point. Loads every config file, runs validate_configs, and
/// prints the result. Returns an ExitCode so `main` can propagate it.
pub fn run_validate() -> ExitCode {
    let bricks = load_bricks_config(Path::new("data/materials/bricks.toml"))
        .expect("Failed to load bricks.toml");
    let walls = load_walls_config(Path::new("data/components/walls.toml"))
        .expect("Failed to load walls.toml");
    let mortars = load_mortars_config(Path::new("data/materials/mortars.toml"))
        .expect("Failed to load mortars.toml");
    let materials = load_materials_config(Path::new("data/materials/materials.toml"))
        .expect("Failed to load materials.toml");
    let slabs = load_slabs_config(Path::new("data/components/slabs.toml"))
        .expect("Failed to load slabs.toml");
    let concrete_mixes = load_concrete_mixes_config(Path::new("data/materials/concrete_mixes.toml"))
        .expect("Failed to load concrete_mixes.toml");
    let beams = load_beams_config(Path::new("data/components/beams.toml"))
        .expect("Failed to load beams.toml");
    let stairs = load_stairs_config(Path::new("data/components/stairs.toml"))
        .expect("Failed to load stairs.toml");
    let house = load_house_config(Path::new("data/project/house.toml"))
        .expect("Failed to load house.toml");

    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks,
        &concrete_mixes, &materials, &mortars,
    );

    if errors.is_empty() {
        println!("All configuration files are valid.");
        ExitCode::SUCCESS
    } else {
        eprintln!("Found {} problem(s):\n", errors.len());
        for err in &errors {
            eprintln!("  - {}", err);
        }
        eprintln!();
        ExitCode::FAILURE
    }
}
