use crate::CalculatedElement;
use crate::types::BeamElement;

pub fn process_beam(
    beam_element: &BeamElement,
) -> CalculatedElement {
    // TODO: Implement beam processing logic
    CalculatedElement {
        tag: beam_element.tag.clone(),
        element_type: "Beam".to_string(),
        quantity: 0.0,
        unit: "m³".to_string(),
        total_cost_iqd: 0.0,
        phase: beam_element.phase.clone(),
    }
}
