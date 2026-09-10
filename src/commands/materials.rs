use std::path::Path;

use prettytable::{format, row, Table};

use crate::commands::format_iqd;
use crate::layers::input::{
    load_bricks_config, load_concrete_mixes_config, load_materials_config, load_mortars_config,
};

pub fn run_materials(category: Option<&str>) {
    println!("\n# MATERIALS SUMMARY\n");

    let filter = category.map(|s| s.to_lowercase());
    let show = |cat: &str| filter.as_deref().map_or(true, |f| f == cat);

    if show("bricks") {
        print_bricks();
    }
    if show("cement") {
        print_cement();
    }
    if show("sand") {
        print_sand();
    }
    if show("steel") {
        print_steel();
    }
    if show("concrete") {
        print_concrete();
    }
    if show("mortar") {
        print_mortar();
    }
}

fn print_bricks() {
    let bricks_config = load_bricks_config(Path::new("data/materials/bricks.toml"))
        .expect("Failed to load bricks.toml");

    println!("## Bricks\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row![
        "Tag", "Name", "Dimensions (H×L×W cm)", "Damage %", "Price (IQD)", "Bricks/Unit", "Worker (IQD/m³)"
    ]);
    for b in &bricks_config.bricks {
        table.add_row(row![
            b.tag,
            b.name,
            format!("{:.1} × {:.1} × {:.1}", b.height_cm, b.length_cm, b.width_cm),
            format!("{:.1}%", b.damage_percentage),
            format_iqd(b.price_iqd),
            format!("{:.0}", b.bricks_per_unit),
            format_iqd(b.workers_price_iqd_per_m3),
        ]);
    }
    table.printstd();
    println!();
}

fn print_cement() {
    let materials = load_materials_config(Path::new("data/materials/materials.toml"))
        .expect("Failed to load materials.toml");

    println!("## Cement\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Tag", "Name", "Bag Weight (kg)", "Density (kg/m³)", "Price (IQD)", "Unit"]);
    for c in materials.cement() {
        table.add_row(row![
            c.tag,
            c.name,
            c.weight_per_bag_kg.map_or("-".to_string(), |v| format!("{:.0}", v)),
            c.density_kg_per_m3.map_or("-".to_string(), |v| format!("{:.0}", v)),
            format_iqd(c.price_iqd),
            c.unit,
        ]);
    }
    table.printstd();
    println!();
}

fn print_sand() {
    let materials = load_materials_config(Path::new("data/materials/materials.toml"))
        .expect("Failed to load materials.toml");

    println!("## Sand\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Tag", "Name", "Density (kg/m³)", "Price (IQD)", "Unit"]);
    for s in materials.sand() {
        table.add_row(row![
            s.tag,
            s.name,
            s.density_kg_per_m3.map_or("-".to_string(), |v| format!("{:.0}", v)),
            format_iqd(s.price_iqd),
            s.unit,
        ]);
    }
    table.printstd();
    println!();
}

fn print_steel() {
    let materials = load_materials_config(Path::new("data/materials/materials.toml"))
        .expect("Failed to load materials.toml");

    println!("## Steel / Rebar\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Tag", "Name", "Description", "Vendor", "Price (IQD)", "Unit"]);
    for s in materials.steel() {
        table.add_row(row![s.tag, s.name, s.description, s.vendor, format_iqd(s.price_iqd), s.unit]);
    }
    table.printstd();
    println!();
}

fn print_concrete() {
    let mixes = load_concrete_mixes_config(Path::new("data/materials/concrete_mixes.toml"))
        .expect("Failed to load concrete_mixes.toml");

    println!("## Concrete Mixes\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row![
        "Code", "Name", "Cement:Sand:Aggregate", "Price (IQD/m³)", "Usage"
    ]);
    for m in &mixes.concrete_mixes {
        table.add_row(row![
            m.code,
            m.name,
            format!("{}:{}:{}", m.cement_ratio_parts, m.sand_ratio_parts, m.aggregate_ratio_parts),
            format_iqd(m.price_iqd_per_m3),
            m.usage,
        ]);
    }
    table.printstd();
    println!();
}

fn print_mortar() {
    let mortars = load_mortars_config(Path::new("data/materials/mortars.toml"))
        .expect("Failed to load mortars.toml");

    println!("## Mortars\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row![
        "Mix Type", "Name", "Cement:Sand:Water (parts)", "Cement (m³)", "Sand (m³)", "Water (m³)"
    ]);
    for m in &mortars.mortars {
        table.add_row(row![
            m.mix_type,
            m.name,
            format!("{}:{}:{}", m.cement_ratio_parts, m.sand_ratio_parts, m.water_ratio_parts),
            format!("{:.3}", m.cement_volume_per_m3),
            format!("{:.3}", m.sand_volume_per_m3),
            format!("{:.3}", m.water_volume_per_m3),
        ]);
    }
    table.printstd();
    println!();
}
