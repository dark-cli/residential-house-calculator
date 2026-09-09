/// Output/Formatting Layer
///
/// Final boundary layer - converts validated types to human-readable output.
/// All display logic lives here. Business logic never calls println!
/// Use this module to format and display results only.

use crate::CalculatedElement;

#[allow(dead_code)]
pub struct OutputFormatter;

#[allow(dead_code)]
impl OutputFormatter {
    /// Display project information summary
    pub fn print_project_info(
        description: &str,
        total_ground_area: f64,
        number_of_floors: usize,
        total_built_area: f64,
        first_floor_area: Option<f64>,
        total_cost: f64,
    ) {
        println!("\n# PROJECT INFORMATION\n");
        println!("**Description:** {}", description);
        println!("**Total Ground Area:** {:.0}m²", total_ground_area);
        println!("**Number of Floors:** {}", number_of_floors);
        println!("**Total Built Area:** {:.0}m²", total_built_area);

        if let Some(area) = first_floor_area {
            println!("**Plot Dimensions (estimated):** {:.1}m × {:.1}m",
                area.sqrt() * 2.0,
                area.sqrt() / 2.0
            );
        }

        println!("**Total Project Cost:** {} IQD", Self::format_number_with_spaces(total_cost));
        println!("\n");
    }

    /// Display detailed calculations section header
    pub fn print_detailed_calcs_header() {
        println!("\n# DETAILED CALCULATIONS (Construction Order)\n");
    }

    /// Display section header for element
    pub fn print_element_header(tag: &str, _element_type: &str, name: &str) {
        println!("\n# {} - {}\n", tag, name);
    }

    /// Display slab calculation details
    pub fn print_slab_details(
        area_m2: f64,
        thickness_cm: f64,
        bar_diameter_mm: Option<f64>,
        spacing_cm: Option<f64>,
        layers: Option<usize>,
        steel_weight: f64,
    ) {
        println!("  Materials: Concrete (C30)");
        println!("  Area: {:.2}m², Thickness: {}cm", area_m2, thickness_cm as i32);
        if let (Some(dia), Some(spacing)) = (bar_diameter_mm, spacing_cm) {
            let num_layers = layers.unwrap_or(2);
            println!("  Reinforcement: {}mm bars @ {}cm spacing ({} layers)",
                dia as i32, spacing as i32, num_layers);
        }
        println!("  Steel Reinforcement Weight: {:.4} tonnes\n", steel_weight);
    }

    /// Display cost breakdown
    pub fn print_cost_breakdown(
        concrete_m3: f64,
        concrete_price: f64,
        concrete_cost: f64,
        steel_weight: f64,
        steel_material_rate: f64,
        steel_labor_rate: f64,
        steel_cost: f64,
        formwork_area: f64,
        formwork_rate: f64,
        formwork_cost: f64,
        total_cost: f64,
    ) {
        println!("### COST BREAKDOWN\n");
        println!("     Concrete: {:.3}m³ × {:.0} IQD/m³ = {} IQD",
            concrete_m3, concrete_price, Self::format_number_with_spaces(concrete_cost));
        println!("     Steel:    {:.4}t × ({:.0} material + {:.0} labor) = {} IQD",
            steel_weight, steel_material_rate, steel_labor_rate,
            Self::format_number_with_spaces(steel_cost));
        println!("     Formwork: {:.2}m² × {:.0} IQD/m² = {} IQD",
            formwork_area, formwork_rate, Self::format_number_with_spaces(formwork_cost));
        println!("     TOTAL: {} IQD", Self::format_number_with_spaces(total_cost));
        println!("\n---\n");
    }

    /// Display project summary by phase
    pub fn print_project_summary(summary_by_phase: &[(String, Vec<CalculatedElement>, f64)], grand_total: f64) {
        println!("# PROJECT SUMMARY\n");

        for (phase, elements, subtotal) in summary_by_phase {
            println!("**{}**\n", phase);
            println!("| Element | Type | Qty | Unit | Cost (IQD) |");
            println!("|---------|------|-----|------|------------|");

            for elem in elements {
                println!("| {} | {} | {} | {} | {} |",
                    elem.tag,
                    elem.element_type,
                    elem.quantity as i32,
                    elem.unit,
                    Self::format_number_with_spaces(elem.total_cost_iqd)
                );
            }

            println!("| | **Subtotal** | | | **{} IQD** |\n",
                Self::format_number_with_spaces(*subtotal));
        }

        println!("**GRAND TOTAL: {} IQD**", Self::format_number_with_spaces(grand_total));
    }

    /// Format number with spaces for readability (1000000 → 1 000 000)
    pub fn format_number_with_spaces(num: f64) -> String {
        let formatted = format!("{:.0}", num);
        let mut result = String::new();
        let mut count = 0;

        for ch in formatted.chars().rev() {
            if count > 0 && count % 3 == 0 {
                result.insert(0, ' ');
            }
            result.insert(0, ch);
            count += 1;
        }

        result
    }
}
