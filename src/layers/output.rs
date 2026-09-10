use crate::app_config::AppConfig;
use crate::layers::business::CalculatedElement;

pub struct OutputFormatter;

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

    /// Display project summary by phase, applying section/phase filters from AppConfig
    pub fn print_project_summary(
        calculated_elements: &[CalculatedElement],
        config: &AppConfig,
        grand_total: f64,
    ) {
        println!("# PROJECT SUMMARY\n");

        let mut phases: Vec<(String, Vec<&CalculatedElement>)> = Vec::new();

        for element in calculated_elements {
            if let Some(ref section) = config.section {
                if element.tag != *section {
                    continue;
                }
            }

            if let Some(ref phase) = config.phase {
                if element.phase.as_ref().map(|p| p.as_str()) != Some(phase.as_str()) {
                    continue;
                }
            }

            let phase_key = element.phase.clone().unwrap_or_else(|| "Other".to_string());
            if let Some(pos) = phases.iter().position(|(p, _)| p == &phase_key) {
                phases[pos].1.push(element);
            } else {
                phases.push((phase_key, vec![element]));
            }
        }

        for (phase, elements) in phases {
            println!("**{}**\n", phase);
            println!("| Element | Type | Qty | Unit | Cost (IQD) |");
            println!("|---------|------|-----|------|------------|");

            let mut phase_total = 0.0;
            for element in elements {
                println!("| {} | {} | {:.0} | {} | {} |",
                    element.tag,
                    element.element_type,
                    element.quantity,
                    element.unit,
                    Self::format_number_with_spaces(element.total_cost_iqd)
                );
                phase_total += element.total_cost_iqd;
            }
            println!("| | **Subtotal** | | | **{} IQD** |", Self::format_number_with_spaces(phase_total));
            println!();
        }

        println!("**GRAND TOTAL: {} IQD**", Self::format_number_with_spaces(grand_total));
        println!();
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
