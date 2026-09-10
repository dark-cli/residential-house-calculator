pub mod calc;
pub mod prices;
pub mod materials;
pub mod labor;
pub mod fixed_costs;
pub mod validate;

pub use calc::run_calc;
pub use fixed_costs::run_fixed_costs;
pub use labor::run_labor;
pub use materials::run_materials;
pub use prices::run_prices;
pub use validate::run_validate;

/// Format an IQD amount with space thousands separators.
pub fn format_iqd(n: f64) -> String {
    let s = format!("{:.0}", n);
    let bytes = s.as_bytes();
    let mut result = String::new();
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            result.push(' ');
        }
        result.push(b as char);
    }
    result
}
