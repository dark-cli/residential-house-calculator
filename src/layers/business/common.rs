use crate::types;

#[derive(Debug, Clone)]
pub struct CalculatedElement {
    pub tag: String,
    pub element_type: String,
    pub quantity: f64,
    pub unit: String,
    pub total_cost_iqd: f64,
    pub phase: Option<String>,
    /// Structured trace of the calculation. The business layer writes here
    /// during processing; the output layer decides what to render.
    pub details: DetailLog,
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

/// A tagged entry in a calculation trace.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum LogEntry {
    /// A heading. `level` mirrors markdown depth (1 = `#`, 2 = `##`, ...).
    Header { title: String, level: u8 },
    /// A line of text, optionally scoped to a section for later filtering.
    Line { section: Option<String>, text: String },
    /// A blank spacer line.
    Blank,
}

/// A structured log of what happened during a calculation. Business code
/// writes to this; the output layer reads and formats it.
#[derive(Debug, Clone, Default)]
pub struct DetailLog {
    pub entries: Vec<LogEntry>,
    current_section: Option<String>,
}

#[allow(dead_code)]
impl DetailLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// Push a top-level heading and reset the "current section" pointer.
    pub fn header(&mut self, title: impl Into<String>, level: u8) {
        self.entries.push(LogEntry::Header { title: title.into(), level });
        self.current_section = None;
    }

    /// Start a new section. Subsequent `line` calls tag lines with this section
    /// until another `section` (or `header`) is called.
    pub fn section(&mut self, title: impl Into<String>) {
        let title = title.into();
        self.entries.push(LogEntry::Header { title: title.clone(), level: 3 });
        self.current_section = Some(title);
    }

    /// Push a line, tagged with the current section (if any).
    pub fn line(&mut self, text: impl Into<String>) {
        self.entries.push(LogEntry::Line {
            section: self.current_section.clone(),
            text: text.into(),
        });
    }

    /// Push a line under an explicit section, without changing the current one.
    pub fn line_in(&mut self, section: impl Into<String>, text: impl Into<String>) {
        self.entries.push(LogEntry::Line {
            section: Some(section.into()),
            text: text.into(),
        });
    }

    /// Push a blank spacer line.
    pub fn blank(&mut self) {
        self.entries.push(LogEntry::Blank);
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
