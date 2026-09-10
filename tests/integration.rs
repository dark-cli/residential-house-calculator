//! End-to-end test.
//!
//! Loads the real TOML fixtures under `data/`, runs the full pipeline
//! (collect → sort → process), and asserts:
//!
//! * the grand total matches the known-good value,
//! * every phase's subtotal matches expectations,
//! * every element produces a non-empty DetailLog.
//!
//! Regression signal: any subtle change in a formula, template, or config
//! file will move at least one of these numbers.

use std::collections::BTreeMap;
use std::path::Path;

use house_calculator::app_config::CalcArgs;
use house_calculator::layers::business::{collect_elements, process_all_elements, ProcessContext};
use house_calculator::layers::input::*;
use house_calculator::types::WallVariant;

const EXPECTED_GRAND_TOTAL_IQD: f64 = 65_632_750.0;

fn expected_phase_totals() -> BTreeMap<&'static str, f64> {
    let mut m = BTreeMap::new();
    m.insert("Foundation", 11_533_735.0);
    m.insert("Structure", 44_696_671.0);
    m.insert("Exterior", 6_768_438.0);
    m.insert("Roof Access", 2_633_906.0);
    m
}

#[test]
fn full_pipeline_produces_expected_totals() {
    let bricks_config = load_bricks_config(Path::new("data/materials/bricks.toml"))
        .expect("load bricks.toml");
    let walls_config = load_walls_config(Path::new("data/components/walls.toml"))
        .expect("load walls.toml");
    let mortars_config = load_mortars_config(Path::new("data/materials/mortars.toml"))
        .expect("load mortars.toml");
    let materials_config = load_materials_config(Path::new("data/materials/materials.toml"))
        .expect("load materials.toml");
    let slabs_config = load_slabs_config(Path::new("data/components/slabs.toml"))
        .expect("load slabs.toml");
    let concrete_mixes_config = load_concrete_mixes_config(Path::new("data/materials/concrete_mixes.toml"))
        .expect("load concrete_mixes.toml");
    let labor_rates_config = load_labor_rates_config(Path::new("data/pricing/labor_rates.toml"))
        .expect("load labor_rates.toml");
    let beams_config = load_beams_config(Path::new("data/components/beams.toml"))
        .expect("load beams.toml");
    let stairs_config = load_stairs_config(Path::new("data/components/stairs.toml"))
        .expect("load stairs.toml");
    let fixed_costs_config = load_fixed_costs_config(Path::new("data/pricing/fixed_costs.toml"))
        .expect("load fixed_costs.toml");
    let house_config = load_house_config(Path::new("data/project/house.toml"))
        .expect("load house.toml");

    let mut elements = collect_elements(&house_config);
    elements.sort_by_key(|e| e.order());

    let ctx = ProcessContext {
        house_config: &house_config,
        slabs_config: &slabs_config,
        beams_config: &beams_config,
        stairs_config: &stairs_config,
        walls_config: &walls_config,
        bricks: &bricks_config.bricks,
        concrete_mixes_config: &concrete_mixes_config,
        materials_config: &materials_config,
        labor_rates_config: &labor_rates_config,
        fixed_costs_config: &fixed_costs_config,
        mortars_config: &mortars_config,
        selected_wall_type: WallVariant::Double,
    };

    let calculated = process_all_elements(&ctx, &elements);

    // ── grand total ─────────────────────────────────────────────────────────
    let grand_total: f64 = calculated.iter().map(|e| e.total_cost_iqd).sum();
    assert!(
        (grand_total - EXPECTED_GRAND_TOTAL_IQD).abs() < 1.0,
        "grand total drifted: expected {:.0} IQD, got {:.0} IQD",
        EXPECTED_GRAND_TOTAL_IQD, grand_total
    );

    // ── per-phase subtotals ─────────────────────────────────────────────────
    let mut actual_phase_totals: BTreeMap<String, f64> = BTreeMap::new();
    for e in &calculated {
        let phase = e.phase.clone().unwrap_or_else(|| "Other".to_string());
        *actual_phase_totals.entry(phase).or_insert(0.0) += e.total_cost_iqd;
    }
    for (phase, expected) in expected_phase_totals() {
        let actual = actual_phase_totals.get(phase).copied().unwrap_or(0.0);
        assert!(
            (actual - expected).abs() < 1.0,
            "phase '{}' drifted: expected {:.0}, got {:.0}",
            phase, expected, actual
        );
    }

    // ── every element has a non-empty detail log ───────────────────────────
    for e in &calculated {
        assert!(
            !e.details.entries.is_empty(),
            "element '{}' produced no detail entries", e.tag
        );
    }

    // ── expected element count matches the config ──────────────────────────
    let n_expected = house_config.house.elements.slabs.len()
        + house_config.house.elements.beams.len()
        + house_config.house.elements.stairs.len()
        + house_config.house.elements.walls.len();
    assert_eq!(calculated.len(), n_expected);
}

#[test]
fn all_elements_have_a_phase_assigned() {
    // Sanity check for the config: every element in house.toml should
    // declare its construction phase.
    let house_config = load_house_config(Path::new("data/project/house.toml")).unwrap();
    let elements = collect_elements(&house_config);
    for e in &elements {
        let phase_absent = match e {
            house_calculator::layers::business::common::ProjectElement::Slab(s) => s.phase.is_none(),
            house_calculator::layers::business::common::ProjectElement::Beam(b) => b.phase.is_none(),
            house_calculator::layers::business::common::ProjectElement::Stairs(s) => s.phase.is_none(),
            house_calculator::layers::business::common::ProjectElement::Wall(w) => w.phase.is_none(),
        };
        assert!(!phase_absent, "element without a phase in config");
    }
}

#[test]
fn calc_args_default_yields_no_filter() {
    // Ensures we can construct default CalcArgs (used by the calc command
    // as a lightweight config bundle).
    let args = CalcArgs {
        wall_type: WallVariant::Double,
        no_logs: false,
        section: None,
        phase: None,
        format: house_calculator::app_config::OutputFormat::Terminal,
    };
    assert!(args.section.is_none());
    assert!(args.phase.is_none());
}
