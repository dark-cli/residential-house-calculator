//! Compact schema describing every element that appears in the project's
//! TOML files. The schema powers three LSP features:
//!
//!   * field-name completion (which keys make sense in this section?)
//!   * enum-value completion (which strings are allowed for this field?)
//!   * "unknown key" diagnostics (does this key belong here?)
//!
//! Field names and short descriptions are written by hand — Rust does not
//! reflect struct fields at runtime. Enum variant lists come from the type
//! definitions themselves (each enum has a `variants()` method), so the
//! type is the single source of truth for allowed values.

use crate::types::{
    BrickVariant, ConcreteMixType, SteelVariant, WallElementType, WallVariant,
};

/// Where in the project file tree a section lives, and which element it
/// describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    /// `[[house.floors]]` in `data/project/house.toml`
    HouseFloor,
    /// `[[house.elements.slabs]]`
    SlabElement,
    /// `[[house.elements.beams]]`
    BeamElement,
    /// `[[house.elements.stairs]]`
    StairsElement,
    /// `[[house.elements.walls]]`
    WallElement,
}

impl Section {
    /// Detect the section from a raw TOML header line like `[[house.elements.slabs]]`.
    pub fn from_header(header: &str) -> Option<Self> {
        let s = header.trim();
        let inner = s.trim_start_matches('[').trim_end_matches(']').trim();
        Self::all().iter().copied().find(|sec| sec.header_path() == inner)
    }

    /// Return the schema entries that apply to this section.
    pub fn fields(&self) -> &'static [FieldSpec] {
        match self {
            Section::HouseFloor => FLOOR_FIELDS,
            Section::SlabElement => SLAB_ELEMENT_FIELDS,
            Section::BeamElement => BEAM_ELEMENT_FIELDS,
            Section::StairsElement => STAIRS_ELEMENT_FIELDS,
            Section::WallElement => WALL_ELEMENT_FIELDS,
        }
    }

    /// Dotted TOML path this section is known by. Used for header completion.
    pub fn header_path(&self) -> &'static str {
        match self {
            Section::HouseFloor => "house.floors",
            Section::SlabElement => "house.elements.slabs",
            Section::BeamElement => "house.elements.beams",
            Section::StairsElement => "house.elements.stairs",
            Section::WallElement => "house.elements.walls",
        }
    }

    /// One-line description used as the completion detail.
    pub fn description(&self) -> &'static str {
        match self {
            Section::HouseFloor => "One floor of the house (repeatable)",
            Section::SlabElement => "One concrete slab instance (repeatable)",
            Section::BeamElement => "One beam instance (repeatable)",
            Section::StairsElement => "One stairs instance (repeatable)",
            Section::WallElement => "One wall instance (repeatable)",
        }
    }

    /// All sections known to the schema. Order is stable for predictable
    /// completion lists.
    pub fn all() -> &'static [Section] {
        &[
            Section::HouseFloor,
            Section::SlabElement,
            Section::BeamElement,
            Section::StairsElement,
            Section::WallElement,
        ]
    }
}

/// One field a section can contain.
pub struct FieldSpec {
    pub name: &'static str,
    pub required: bool,
    pub kind: FieldKind,
    pub doc: &'static str,
}

/// What a field's value should look like.
pub enum FieldKind {
    /// Free-form text.
    Text,
    /// A construction-phase label; free text but conventionally one of a few.
    Phase,
    /// A non-negative integer, e.g. `floor_index`, `order`.
    Integer,
    /// A floating-point number (metres, cm², IQD, ...).
    Number,
    /// One of an enum's variants — the list is pulled from the type at runtime.
    Enum(fn() -> &'static [&'static str]),
    /// A tag pointing at another catalog entry.
    TagRef(TagKind),
}

/// Which catalog a `TagRef` field points at. The LSP resolves this to the
/// catalog file at completion time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TagKind {
    SlabTemplate,
    BeamTemplate,
    StairsTemplate,
    Cement,
    Sand,
    Steel,
    Mortar,
}

impl TagKind {
    pub fn file(&self) -> &'static str {
        match self {
            TagKind::SlabTemplate => "data/components/slabs.toml",
            TagKind::BeamTemplate => "data/components/beams.toml",
            TagKind::StairsTemplate => "data/components/stairs.toml",
            TagKind::Cement | TagKind::Sand | TagKind::Steel => "data/materials/materials.toml",
            TagKind::Mortar => "data/materials/mortars.toml",
        }
    }
}

// ─────────────────────────── field tables ───────────────────────────────

const FLOOR_FIELDS: &[FieldSpec] = &[
    FieldSpec { name: "tag", required: true, kind: FieldKind::Text,
        doc: "Unique identifier for this floor (e.g. \"ground_floor\")." },
    FieldSpec { name: "name", required: true, kind: FieldKind::Text,
        doc: "Human-readable name shown in reports." },
    FieldSpec { name: "area_m2", required: true, kind: FieldKind::Number,
        doc: "Floor area in square metres." },
    FieldSpec { name: "masonry_height_m", required: true, kind: FieldKind::Number,
        doc: "Wall height for this floor, in metres." },
    FieldSpec { name: "brick_type", required: true, kind: FieldKind::Enum(BrickVariant::variants),
        doc: "Brick grade to use on this floor." },
    FieldSpec { name: "perimeter_m", required: false, kind: FieldKind::Number,
        doc: "Optional exact perimeter. Falls back to a 2:1-aspect estimate if omitted." },
    FieldSpec { name: "has_roof", required: false, kind: FieldKind::Text,
        doc: "Whether a floor sits above this one (true/false)." },
];

const SLAB_ELEMENT_FIELDS: &[FieldSpec] = &[
    FieldSpec { name: "tag", required: true, kind: FieldKind::Text,
        doc: "Unique identifier for this slab instance." },
    FieldSpec { name: "template_ref", required: true,
        kind: FieldKind::TagRef(TagKind::SlabTemplate),
        doc: "Slab template tag from data/components/slabs.toml." },
    FieldSpec { name: "area_m2", required: false, kind: FieldKind::Number,
        doc: "Manual area override. If unset, taken from the floor at floor_index." },
    FieldSpec { name: "floor_index", required: false, kind: FieldKind::Integer,
        doc: "Which floor this slab sits on (0-based). Required if area_m2 is unset." },
    FieldSpec { name: "order", required: false, kind: FieldKind::Integer,
        doc: "Construction order (lower = earlier). Only affects display order." },
    FieldSpec { name: "phase", required: false, kind: FieldKind::Phase,
        doc: "Construction phase label used to group elements in the summary." },
    FieldSpec { name: "steel_tag", required: false, kind: FieldKind::TagRef(TagKind::Steel),
        doc: "Steel variant override; defaults to materials.toml default_steel." },
];

const BEAM_ELEMENT_FIELDS: &[FieldSpec] = &[
    FieldSpec { name: "tag", required: true, kind: FieldKind::Text,
        doc: "Unique identifier for this beam instance." },
    FieldSpec { name: "template_ref", required: true,
        kind: FieldKind::TagRef(TagKind::BeamTemplate),
        doc: "Beam template code from data/components/beams.toml." },
    FieldSpec { name: "length_m", required: false, kind: FieldKind::Number,
        doc: "Manual length override. If unset, derived from floor_index." },
    FieldSpec { name: "floor_index", required: false, kind: FieldKind::Integer,
        doc: "Which floor this beam belongs to (0-based). Required if length_m is unset." },
    FieldSpec { name: "order", required: false, kind: FieldKind::Integer,
        doc: "Construction order (lower = earlier)." },
    FieldSpec { name: "phase", required: false, kind: FieldKind::Phase,
        doc: "Construction phase label used to group elements in the summary." },
];

const STAIRS_ELEMENT_FIELDS: &[FieldSpec] = &[
    FieldSpec { name: "tag", required: true, kind: FieldKind::Text,
        doc: "Unique identifier for this stairs instance." },
    FieldSpec { name: "template_ref", required: true,
        kind: FieldKind::TagRef(TagKind::StairsTemplate),
        doc: "Stairs template code from data/components/stairs.toml." },
    FieldSpec { name: "order", required: false, kind: FieldKind::Integer,
        doc: "Construction order (lower = earlier)." },
    FieldSpec { name: "phase", required: false, kind: FieldKind::Phase,
        doc: "Construction phase label used to group elements in the summary." },
    FieldSpec { name: "steel_tag", required: false, kind: FieldKind::TagRef(TagKind::Steel),
        doc: "Steel variant override; defaults to materials.toml default_steel." },
];

const WALL_ELEMENT_FIELDS: &[FieldSpec] = &[
    FieldSpec { name: "tag", required: true, kind: FieldKind::Text,
        doc: "Unique identifier for this wall instance." },
    FieldSpec { name: "wall_type", required: true, kind: FieldKind::Enum(WallElementType::variants),
        doc: "Kind of wall: foundation_wall / floor_walls / double." },
    FieldSpec { name: "brick_type", required: true, kind: FieldKind::Enum(BrickVariant::variants),
        doc: "Brick grade to use." },
    FieldSpec { name: "wall_length_m", required: false, kind: FieldKind::Number,
        doc: "Manual length override. If unset, derived from the wall type and floor." },
    FieldSpec { name: "masonry_height_m", required: true, kind: FieldKind::Number,
        doc: "Height of the masonry portion of the wall, in metres." },
    FieldSpec { name: "floor_index", required: false, kind: FieldKind::Integer,
        doc: "Floor this wall sits on (0-based). Required for foundation_wall / floor_walls." },
    FieldSpec { name: "order", required: false, kind: FieldKind::Integer,
        doc: "Construction order (lower = earlier)." },
    FieldSpec { name: "phase", required: false, kind: FieldKind::Phase,
        doc: "Construction phase label used to group elements in the summary." },
    FieldSpec { name: "cement_tag", required: false, kind: FieldKind::TagRef(TagKind::Cement),
        doc: "Cement override; defaults to materials.toml default_cement." },
    FieldSpec { name: "sand_tag", required: false, kind: FieldKind::TagRef(TagKind::Sand),
        doc: "Sand override; defaults to materials.toml default_sand." },
    FieldSpec { name: "mortar_tag", required: false, kind: FieldKind::TagRef(TagKind::Mortar),
        doc: "Mortar override; defaults to mortars.toml default_mortar." },
];

// Enum wiring is used indirectly through FieldKind::Enum(fn()); import
// suppression is intentional to keep the enum types in the doc/type-check.
#[allow(dead_code)]
fn _keep_enum_imports_used() {
    let _ = (BrickVariant::GradeA, WallElementType::Double);
    let _ = (ConcreteMixType::C30, SteelVariant::RebarRolled, WallVariant::Double);
}

// ─────────────────────────── tests ──────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn section_from_header_understands_double_bracket_arrays() {
        assert_eq!(Section::from_header("[[house.elements.slabs]]"),
                   Some(Section::SlabElement));
        assert_eq!(Section::from_header("  [[house.floors]]  "),
                   Some(Section::HouseFloor));
    }

    #[test]
    fn section_from_header_understands_single_bracket_tables() {
        // We don't currently have any single-bracket top-level tables of
        // interest, but the parser should accept them.
        assert_eq!(Section::from_header("[house.elements.walls]"),
                   Some(Section::WallElement));
    }

    #[test]
    fn section_from_header_returns_none_for_unknown() {
        assert_eq!(Section::from_header("[[nonsense]]"), None);
        assert_eq!(Section::from_header("not a header"), None);
    }

    #[test]
    fn every_section_has_at_least_one_field() {
        for section in [
            Section::HouseFloor,
            Section::SlabElement,
            Section::BeamElement,
            Section::StairsElement,
            Section::WallElement,
        ] {
            assert!(!section.fields().is_empty(), "empty schema for {:?}", section);
        }
    }

    #[test]
    fn enum_kinds_expose_type_defined_variants() {
        // Find the wall_element brick_type entry and confirm its variants
        // match BrickVariant's own list. This is what keeps the types as
        // the single source of truth for enum values.
        let field = Section::WallElement.fields().iter().find(|f| f.name == "brick_type").unwrap();
        match field.kind {
            FieldKind::Enum(f) => assert_eq!(f(), BrickVariant::variants()),
            _ => panic!("expected brick_type to be an enum"),
        }
    }

    #[test]
    fn tagref_kinds_point_at_the_right_catalog_file() {
        let field = Section::SlabElement.fields().iter().find(|f| f.name == "template_ref").unwrap();
        match field.kind {
            FieldKind::TagRef(k) => assert_eq!(k.file(), "data/components/slabs.toml"),
            _ => panic!("expected template_ref to be a TagRef"),
        }
    }
}
