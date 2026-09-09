use crate::CalculatedElement;
use crate::types::StairsElement;

pub fn process_stairs(
    stairs_element: &StairsElement,
) -> CalculatedElement {
    // TODO: Implement stairs processing logic
    CalculatedElement {
        tag: stairs_element.tag.clone(),
        element_type: "Stairs".to_string(),
        quantity: 0.0,
        unit: "m³".to_string(),
        total_cost_iqd: 0.0,
        phase: stairs_element.phase.clone(),
    }
}
