//! Renders the DetailLog attached to each CalculatedElement.
//! The calculation trace was captured during business processing; this module
//! decides what to print and how, based on CLI flags.

use crate::app_config::CalcArgs;
use crate::layers::business::CalculatedElement;
use crate::layers::business::common::LogEntry;

/// Render the detail log of each element, applying the same section/phase
/// filters used by the summary table.
pub fn render_all_details(elements: &[CalculatedElement], config: &CalcArgs) {
    for element in elements {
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

        render_element_details(element);
    }
}

fn render_element_details(element: &CalculatedElement) {
    for entry in &element.details.entries {
        match entry {
            LogEntry::Header { title, level } => {
                let hashes = "#".repeat(*level as usize);
                println!("\n{} {}\n", hashes, title);
            }
            LogEntry::Line { text, .. } => {
                println!("{}", text);
            }
            LogEntry::Blank => {
                println!();
            }
        }
    }
    println!("\n---\n");
}
