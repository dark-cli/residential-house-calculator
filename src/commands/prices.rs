use std::path::Path;

use prettytable::{format, row, Table};

use crate::commands::format_iqd;
use crate::layers::input::{
    load_bricks_config, load_concrete_mixes_config, load_materials_config, load_mortars_config,
};

pub fn run_prices(category: Option<&str>) {
    println!("\n# PRICES SUMMARY\n");

    let filter = category.map(|s| s.to_lowercase());
    let show = |cat: &str| filter.as_deref().map_or(true, |f| f == cat);

    if show("bricks") {
        print_bricks_prices();
    }
    if show("cement") {
        print_cement_prices();
    }
    if show("sand") {
        print_sand_prices();
    }
    if show("steel") {
        print_steel_prices();
    }
    if show("concrete") {
        print_concrete_prices();
    }
    if show("mortar") {
        print_mortar_prices();
    }
}

fn print_bricks_prices() {
    let bricks_config = load_bricks_config(Path::new("data/materials/bricks.toml"))
        .expect("Failed to load bricks.toml");

    println!("## Bricks\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Tag", "Name", "Price (IQD)", "Bricks/Unit", "Worker (IQD/m³)"]);
    for b in &bricks_config.bricks {
        table.add_row(row![
            b.tag,
            b.name,
            format_iqd(b.price_iqd),
            format!("{:.0}", b.bricks_per_unit),
            format_iqd(b.workers_price_iqd_per_m3),
        ]);
    }
    table.printstd();
    println!();
}

fn print_cement_prices() {
    let materials = load_materials_config(Path::new("data/materials/materials.toml"))
        .expect("Failed to load materials.toml");

    println!("## Cement\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Tag", "Name", "Price (IQD)", "Unit"]);
    for c in materials.cement() {
        table.add_row(row![c.tag, c.name, format_iqd(c.price_iqd), c.unit]);
    }
    table.printstd();
    println!();
}

fn print_sand_prices() {
    let materials = load_materials_config(Path::new("data/materials/materials.toml"))
        .expect("Failed to load materials.toml");

    println!("## Sand\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Tag", "Name", "Price (IQD)", "Unit"]);
    for s in materials.sand() {
        table.add_row(row![s.tag, s.name, format_iqd(s.price_iqd), s.unit]);
    }
    table.printstd();
    println!();
}

fn print_steel_prices() {
    let materials = load_materials_config(Path::new("data/materials/materials.toml"))
        .expect("Failed to load materials.toml");

    println!("## Steel / Rebar\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Tag", "Name", "Vendor", "Price (IQD)", "Unit"]);
    for s in materials.steel() {
        table.add_row(row![s.tag, s.name, s.vendor, format_iqd(s.price_iqd), s.unit]);
    }
    table.printstd();
    println!();
}

fn print_concrete_prices() {
    let mixes = load_concrete_mixes_config(Path::new("data/materials/concrete_mixes.toml"))
        .expect("Failed to load concrete_mixes.toml");

    println!("## Concrete Mixes\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Code", "Name", "Price (IQD/m³)", "Usage"]);
    for m in &mixes.concrete_mixes {
        table.add_row(row![m.code, m.name, format_iqd(m.price_iqd_per_m3), m.usage]);
    }
    table.printstd();
    println!();
}

fn print_mortar_prices() {
    let mortars = load_mortars_config(Path::new("data/materials/mortars.toml"))
        .expect("Failed to load mortars.toml");

    println!("## Mortars (composition per m³)\n");
    let mut table = Table::new();
    table.set_format(*format::consts::FORMAT_BOX_CHARS);
    table.set_titles(row!["Mix Type", "Name", "Cement (m³)", "Sand (m³)", "Water (m³)"]);
    for m in &mortars.mortars {
        table.add_row(row![
            m.mix_type,
            m.name,
            format!("{:.3}", m.cement_volume_per_m3),
            format!("{:.3}", m.sand_volume_per_m3),
            format!("{:.3}", m.water_volume_per_m3),
        ]);
    }
    table.printstd();
    println!();
}
