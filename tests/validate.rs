//! Tests for the `validate` command's pure validation logic.
//!
//! Loads the real fixtures once and checks they are clean, then
//! mutates copies in memory to prove each error path fires with the
//! expected message.

use std::path::Path;

use house_calculator::commands::validate::validate_configs;
use house_calculator::layers::input::*;
use house_calculator::types::{BrickVariant, WallElement, WallElementType};

fn load_all() -> (
    house_calculator::types::HouseConfig,
    house_calculator::types::SlabsConfig,
    house_calculator::types::BeamsConfig,
    house_calculator::types::StairsesConfig,
    house_calculator::types::WallsConfig,
    house_calculator::types::BricksConfig,
    house_calculator::types::ConcreteMixesConfig,
    house_calculator::types::MaterialsProductConfig,
    house_calculator::types::MortarsConfig,
) {
    let bricks = load_bricks_config(Path::new("data/materials/bricks.toml")).unwrap();
    let walls = load_walls_config(Path::new("data/components/walls.toml")).unwrap();
    let mortars = load_mortars_config(Path::new("data/materials/mortars.toml")).unwrap();
    let materials = load_materials_config(Path::new("data/materials/materials.toml")).unwrap();
    let slabs = load_slabs_config(Path::new("data/components/slabs.toml")).unwrap();
    let concrete_mixes = load_concrete_mixes_config(Path::new("data/materials/concrete_mixes.toml")).unwrap();
    let beams = load_beams_config(Path::new("data/components/beams.toml")).unwrap();
    let stairs = load_stairs_config(Path::new("data/components/stairs.toml")).unwrap();
    let house = load_house_config(Path::new("data/project/house.toml")).unwrap();
    (house, slabs, beams, stairs, walls, bricks, concrete_mixes, materials, mortars)
}

#[test]
fn real_fixtures_pass_validation() {
    let (house, slabs, beams, stairs, walls, bricks, mixes, materials, mortars) = load_all();
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.is_empty(),
        "expected clean fixtures, got errors:\n{}",
        errors.join("\n")
    );
}

#[test]
fn bad_slab_template_ref_is_flagged() {
    let (mut house, slabs, beams, stairs, walls, bricks, mixes, materials, mortars) = load_all();
    house.house.elements.slabs[0].template_ref = "does_not_exist".into();
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.iter().any(|e| e.contains("template_ref 'does_not_exist' not found in slabs.toml")),
        "expected slab template error, got: {:?}", errors
    );
}

#[test]
fn out_of_bounds_floor_index_is_flagged() {
    let (mut house, slabs, beams, stairs, walls, bricks, mixes, materials, mortars) = load_all();
    house.house.elements.slabs[0].floor_index = Some(99);
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.iter().any(|e| e.contains("floor_index 99 is out of bounds")),
        "expected floor_index error, got: {:?}", errors
    );
}

#[test]
fn slab_missing_both_area_and_floor_index_is_flagged() {
    let (mut house, slabs, beams, stairs, walls, bricks, mixes, materials, mortars) = load_all();
    house.house.elements.slabs[0].area_m2 = None;
    house.house.elements.slabs[0].floor_index = None;
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.iter().any(|e| e.contains("needs either `area_m2` or `floor_index`")),
        "expected area/floor_index error, got: {:?}", errors
    );
}

#[test]
fn bad_slab_steel_tag_is_flagged() {
    let (mut house, slabs, beams, stairs, walls, bricks, mixes, materials, mortars) = load_all();
    house.house.elements.slabs[0].steel_tag = Some("no_such_steel".into());
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.iter().any(|e| e.contains("steel_tag 'no_such_steel' not in materials.toml")),
        "expected steel_tag error, got: {:?}", errors
    );
}

#[test]
fn bad_wall_cement_tag_is_flagged() {
    let (mut house, slabs, beams, stairs, walls, bricks, mixes, materials, mortars) = load_all();
    // Pick any wall and set a bogus cement_tag.
    house.house.elements.walls[0].cement_tag = Some("no_cement".into());
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.iter().any(|e| e.contains("cement_tag 'no_cement' not in materials.toml")),
        "expected cement_tag error, got: {:?}", errors
    );
}

#[test]
fn duplicate_element_tag_is_flagged() {
    let (mut house, slabs, beams, stairs, walls, bricks, mixes, materials, mortars) = load_all();
    // Duplicate the first slab's tag onto the second.
    let first_tag = house.house.elements.slabs[0].tag.clone();
    house.house.elements.slabs[1].tag = first_tag.clone();
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.iter().any(|e| e.contains(&format!("duplicate slab tag '{}'", first_tag))),
        "expected duplicate tag error, got: {:?}", errors
    );
}

#[test]
fn default_cement_missing_from_materials_is_flagged() {
    let (house, slabs, beams, stairs, walls, bricks, mixes, mut materials, mortars) = load_all();
    materials.default_cement = "no_such_cement".into();
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.iter().any(|e| e.contains("default_cement 'no_such_cement' has no matching")),
        "expected default_cement error, got: {:?}", errors
    );
}

#[test]
fn default_mortar_missing_is_flagged() {
    let (house, slabs, beams, stairs, walls, bricks, mixes, materials, mut mortars) = load_all();
    mortars.default_mortar = "no_such_mortar".into();
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.iter().any(|e| e.contains("default_mortar 'no_such_mortar' has no matching")),
        "expected default_mortar error, got: {:?}", errors
    );
}

#[test]
fn foundation_wall_without_floor_index_is_flagged() {
    let (mut house, slabs, beams, stairs, walls, bricks, mixes, materials, mortars) = load_all();
    house.house.elements.walls.push(WallElement {
        tag: "bad_foundation".into(),
        wall_type: WallElementType::FoundationWall,
        brick_type: BrickVariant::GradeA,
        wall_length_m: Some(10.0),
        masonry_height_m: 1.0,
        floor_index: None,
        order: None,
        phase: None,
        cement_tag: None,
        sand_tag: None,
        mortar_tag: None,
    });
    let errors = validate_configs(
        &house, &slabs, &beams, &stairs, &walls, &bricks, &mixes, &materials, &mortars,
    );
    assert!(
        errors.iter().any(|e| e.contains("bad_foundation") && e.contains("requires floor_index")),
        "expected floor_index-required error, got: {:?}", errors
    );
}
