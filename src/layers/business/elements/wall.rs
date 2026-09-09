use crate::CalculatedElement;
use crate::types::WallElement;

pub fn process_wall(
    wall_element: &WallElement,
) -> CalculatedElement {
    // TODO: Implement wall processing logic
    CalculatedElement {
        tag: wall_element.tag.clone(),
        element_type: "Wall".to_string(),
        quantity: 0.0,
        unit: "m³".to_string(),
        total_cost_iqd: 0.0,
        phase: wall_element.phase.clone(),
    }
}
