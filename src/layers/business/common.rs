use crate::types;

#[derive(Debug, Clone)]
pub struct CalculatedElement {
    pub tag: String,
    pub element_type: String,
    pub quantity: f64,
    pub unit: String,
    pub total_cost_iqd: f64,
    pub phase: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ProjectElement {
    Slab(types::SlabElement),
    Beam(types::BeamElement),
    Stairs(types::StairsElement),
    Wall(types::WallElement),
}

impl ProjectElement {
    /// Construction order of this element (used when sorting for display).
    /// Elements without an explicit `order` sort to the end.
    pub fn order(&self) -> usize {
        match self {
            ProjectElement::Slab(e) => e.order.unwrap_or(usize::MAX),
            ProjectElement::Beam(e) => e.order.unwrap_or(usize::MAX),
            ProjectElement::Stairs(e) => e.order.unwrap_or(usize::MAX),
            ProjectElement::Wall(e) => e.order.unwrap_or(usize::MAX),
        }
    }
}

pub fn calculate_perimeter_from_area(area_m2: f64) -> f64 {
    // For 2:1 aspect ratio rectangle: P = 6√(A/2)
    6.0 * (area_m2 / 2.0).sqrt()
}

pub fn get_floor_wall_length(floor: &types::FloorConfig) -> f64 {
    if let Some(exact_length) = floor.perimeter_m {
        exact_length
    } else {
        2.0 * calculate_perimeter_from_area(floor.area_m2)
    }
}

pub fn get_strip_foundation_length(floor: &types::FloorConfig) -> f64 {
    if let Some(exact_length) = floor.perimeter_m {
        exact_length
    } else {
        let floor_wall_length = get_floor_wall_length(floor);
        let corner_bends = 4.0 * 1.0;
        let lap_overlap = 2.0;
        floor_wall_length + corner_bends + lap_overlap
    }
}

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
