// منسق النتائج - Results Formatter
// Formats and displays calculation results as tables and detailed steps

use prettytable::{Table, Row, Cell, format};
use crate::app_config::AppConfig;

fn format_number(value: f64) -> String {
    format!("{:.0}", value)
        .chars()
        .rev()
        .collect::<Vec<_>>()
        .chunks(3)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join(",")
        .chars()
        .rev()
        .collect()
}

pub struct ResultsFormatter;

impl ResultsFormatter {
    /// طباعة جدول تكلفة الجدار - Print wall cost summary table
    pub fn print_wall_cost_summary(
        config: &AppConfig,
        brick_name: &str,
        wall_type: &str,
        brick_material_cost: f64,
        brick_labor_cost: f64,
        mortar_volume: f64,
        mortar_cost: f64,
        total_cost: f64,
    ) {
        if !config.should_show_table() {
            return;
        }

        let mut table = Table::new();
        table.set_format(*format::consts::FORMAT_BOX_CHARS);

        table.add_row(Row::new(vec![
            Cell::new("البند - Item").style_spec("Fb"),
            Cell::new("الحساب - Calculation").style_spec("Fb"),
            Cell::new("التكلفة بالدينار - Cost (IQD)").style_spec("Fb"),
        ]));

        table.add_row(Row::new(vec![
            Cell::new(&format!("الطابوق (مادة) - {}", brick_name)),
            Cell::new("bricks × price per brick"),
            Cell::new(&format_number(brick_material_cost)),
        ]));

        table.add_row(Row::new(vec![
            Cell::new("الطابوق (أجور) - Bricks (labor)"),
            Cell::new("50,000 IQD/m³"),
            Cell::new(&format_number(brick_labor_cost)),
        ]));

        table.add_row(Row::new(vec![
            Cell::new(&format!("المونة - Mortar ({:.3} m³)", mortar_volume)),
            Cell::new("cement + sand"),
            Cell::new(&format_number(mortar_cost)),
        ]));

        table.add_row(Row::new(vec![
            Cell::new("الإجمالي لـ 1 م³ - TOTAL per 1 m³").style_spec("Fb"),
            Cell::new(&format!("{}wall", wall_type)).style_spec("Fb"),
            Cell::new(&format_number(total_cost)).style_spec("Fb"),
        ]));

        println!("\n=== جدول تكلفة الجدار - Wall Cost Summary ===");
        println!("Brick Type: {} | Wall Type: {}\n", brick_name, wall_type);
        table.printstd();
    }

    /// طباعة خطوات الحسابات - Print calculation steps in detail
    pub fn print_calculation_steps(config: &AppConfig, step: usize, description: &str, value: f64, unit: &str) {
        if !config.should_print_steps() {
            return;
        }

        println!("[Step {}] {}: {:.4} {}", step, description, value, unit);
    }

    /// طباعة رسالة تصحيح - Print debug message
    pub fn print_debug(config: &AppConfig, message: &str) {
        if !config.should_debug() {
            return;
        }

        println!("[DEBUG] {}", message);
    }

    /// طباعة جدول أنواع الطابوق والأسعار - Print brick types and prices table
    pub fn print_brick_types_table(config: &AppConfig, bricks_data: Vec<(String, f64, f64, f64)>) {
        if !config.should_show_table() {
            return;
        }

        let mut table = Table::new();
        table.set_format(*format::consts::FORMAT_BOX_CHARS);

        table.add_row(Row::new(vec![
            Cell::new("نوع الطابوق - Brick Type").style_spec("Fb"),
            Cell::new("السعر الفعلي - Effective Price (IQD/brick)").style_spec("Fb"),
            Cell::new("تكلفة المادة - Material Cost (IQD/m³)").style_spec("Fb"),
            Cell::new("الإجمالي - Total Cost (IQD/m³)").style_spec("Fb"),
        ]));

        for (brick_name, effective_price, material_cost, total_cost) in bricks_data {
            table.add_row(Row::new(vec![
                Cell::new(&brick_name),
                Cell::new(&format!("{:.2}", effective_price)),
                Cell::new(&format_number(material_cost)),
                Cell::new(&format_number(total_cost)),
            ]));
        }

        println!("\n=== جدول أنواع الطابوق - Brick Types Comparison ===\n");
        table.printstd();
    }
}
