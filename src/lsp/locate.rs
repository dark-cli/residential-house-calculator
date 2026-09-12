//! Map a `validate_configs` error string back to a buffer position.
//!
//! `validate_configs` returns free-text errors like
//!   "slab 'foundation_raft': template_ref 'X' not found in slabs.toml"
//! For the LSP, we want the diagnostic to land on the specific line where
//! the problem is — the `template_ref` line inside the matching slab
//! element block — not on line 1.
//!
//! This module does a targeted scan of the buffer text to find:
//!   1. the section block for the element ('foundation_raft'),
//!   2. the offending field line inside that block ('template_ref').
//!
//! If either can't be resolved, we fall back to the top of the file so
//! the diagnostic is still visible.

use crate::lsp::schema::Section;

/// The location an error should be attached to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub line: usize,
    pub col_range: std::ops::Range<usize>,
}

impl Location {
    /// Sentinel used when nothing better can be figured out.
    pub fn top_of_file() -> Self {
        Self { line: 0, col_range: 0..0 }
    }
}

/// Try to locate the buffer position for a single error message.
pub fn locate(text: &str, error: &str) -> Location {
    let Some(hint) = parse_error(error) else {
        return Location::top_of_file();
    };

    // Find the block for this element.
    let Some(block) = find_element_block(text, hint.section, &hint.element_tag) else {
        return Location::top_of_file();
    };

    // If we know a specific field, try to place the diagnostic on that line.
    if let Some(field) = hint.field.as_deref() {
        if let Some(loc) = find_field_line(text, &block, field) {
            return loc;
        }
    }

    // Otherwise, put the diagnostic on the tag line (start of the block).
    Location { line: block.tag_line, col_range: block.tag_col_range }
}

/// The section a validate-error refers to and the specific element+field
/// (if extractable).
#[derive(Debug, Clone, PartialEq, Eq)]
struct ErrorHint {
    section: Section,
    element_tag: String,
    field: Option<String>,
}

fn parse_error(error: &str) -> Option<ErrorHint> {
    // Formats we know how to handle look like:
    //   "<kind> '<tag>': <field> ..."
    // Kinds we care about: slab, beam, stairs, wall (element-level errors).
    let (kind_word, rest) = error.split_once(' ')?;
    let section = match kind_word {
        "slab" => Section::SlabElement,
        "beam" => Section::BeamElement,
        "stairs" => Section::StairsElement,
        "wall" => Section::WallElement,
        _ => return None,
    };

    // rest starts with "'<tag>':"
    let rest = rest.trim_start_matches('\'');
    let (element_tag, rest) = rest.split_once('\'')?;
    let rest = rest.trim_start_matches(':').trim_start();

    // First word of rest is the field name — but only if we recognize it as
    // an actual field of the section. This filters out messages that don't
    // point at a single field (e.g. "needs either area_m2 or floor_index").
    let field_candidate = rest.split(|c: char| !c.is_alphanumeric() && c != '_').next()?;
    let field = if section.fields().iter().any(|f| f.name == field_candidate) {
        Some(field_candidate.to_string())
    } else {
        None
    };

    Some(ErrorHint {
        section,
        element_tag: element_tag.to_string(),
        field,
    })
}

/// A resolved block: the section header line, the tag-line coordinates,
/// and the exclusive end of the block (line index).
struct BlockLocation {
    tag_line: usize,
    tag_col_range: std::ops::Range<usize>,
    body_end: usize,
}

/// Find the block within `text` for the element whose tag matches
/// `element_tag` under the given section. Returns None if there is no
/// such block.
fn find_element_block(text: &str, section: Section, element_tag: &str) -> Option<BlockLocation> {
    let lines: Vec<&str> = text.lines().collect();
    let mut in_section: bool = false;
    let mut block_start: Option<usize> = None;

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = Section::from_header(trimmed) == Some(section);
            if in_section {
                block_start = Some(i);
            } else {
                block_start = None;
            }
            continue;
        }

        if !in_section {
            continue;
        }

        // Is this the tag line?
        if let Some((key, value)) = key_and_string_value(line) {
            if key == "tag" && value == element_tag {
                let tag_col_range = string_value_col_range(line)?;
                let block_body_start = block_start.unwrap_or(i);
                // Find the end: the next section header or EOF.
                let mut body_end = lines.len();
                for j in (i + 1)..lines.len() {
                    let t = lines[j].trim();
                    if t.starts_with('[') && t.ends_with(']') {
                        body_end = j;
                        break;
                    }
                }
                let _ = block_body_start;
                return Some(BlockLocation {
                    tag_line: i,
                    tag_col_range,
                    body_end,
                });
            }
        }
    }
    None
}

/// Look inside a resolved block for `field = ...` and return that line.
fn find_field_line(text: &str, block: &BlockLocation, field: &str) -> Option<Location> {
    let lines: Vec<&str> = text.lines().collect();
    for i in block.tag_line..block.body_end.min(lines.len()) {
        let line = lines[i];
        let Some(eq_at) = line.find('=') else { continue };
        let key = line[..eq_at].trim();
        if key == field {
            // Prefer highlighting the value; fall back to highlighting the key.
            if let Some(v) = string_value_col_range(line) {
                return Some(Location { line: i, col_range: v });
            }
            let key_start = line.find(key).unwrap_or(0);
            return Some(Location { line: i, col_range: key_start..(key_start + key.len()) });
        }
    }
    None
}

/// Parse `key = "value"`. Returns (key, string_value) when the line is
/// well-formed enough to extract both.
fn key_and_string_value(line: &str) -> Option<(&str, &str)> {
    let eq_at = line.find('=')?;
    let key = line[..eq_at].trim();
    if key.is_empty() {
        return None;
    }
    let range = string_value_col_range(line)?;
    Some((key, &line[range]))
}

fn string_value_col_range(line: &str) -> Option<std::ops::Range<usize>> {
    let eq_at = line.find('=')?;
    let tail = &line[eq_at + 1..];
    let q1 = tail.find('"')?;
    let content_start_local = q1 + 1;
    let q2_rel = tail[content_start_local..].find('"')?;
    let content_start = eq_at + 1 + content_start_local;
    let content_end = content_start + q2_rel;
    Some(content_start..content_end)
}

// ─────────────────────────── tests ──────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    const HOUSE: &str = "\
[house]
description = \"test\"

[[house.floors]]
tag = \"ground_floor\"

[[house.elements.slabs]]
tag = \"foundation_raft\"
template_ref = \"slab_raft_40cm_c30_12mm_20cm\"
floor_index = 0

[[house.elements.slabs]]
tag = \"ground_floor\"
template_ref = \"slab_floor_20cm_c30_12mm_15cm\"
floor_index = 0
";

    #[test]
    fn locates_template_ref_line_for_named_slab() {
        let loc = locate(
            HOUSE,
            "slab 'foundation_raft': template_ref 'nope' not found in slabs.toml",
        );
        // The template_ref line for foundation_raft is line 8 (0-based).
        assert_eq!(loc.line, 8);
        // The value column range covers "slab_raft_40cm_c30_12mm_20cm".
        assert_eq!(&HOUSE.lines().nth(8).unwrap()[loc.col_range.clone()],
                   "slab_raft_40cm_c30_12mm_20cm");
    }

    #[test]
    fn locates_floor_index_line_when_thats_the_field() {
        let loc = locate(
            HOUSE,
            "slab 'foundation_raft': floor_index 99 is out of bounds (2 floors defined)",
        );
        // Line 9 has `floor_index = 0`.
        assert_eq!(loc.line, 9);
    }

    #[test]
    fn falls_back_to_tag_line_when_no_specific_field() {
        let loc = locate(
            HOUSE,
            "slab 'foundation_raft': needs either `area_m2` or `floor_index`",
        );
        // No specific field name that's part of the schema; we should
        // land on the tag line (line 7 in this fixture).
        assert_eq!(loc.line, 7);
    }

    #[test]
    fn distinguishes_multiple_blocks_by_tag() {
        let loc = locate(
            HOUSE,
            "slab 'ground_floor': template_ref 'X' not found in slabs.toml",
        );
        // The 'ground_floor' slab is the second block; its template_ref
        // line is line 13.
        assert_eq!(loc.line, 13);
    }

    #[test]
    fn falls_back_to_top_when_element_tag_missing() {
        let loc = locate(HOUSE, "slab 'nonexistent': template_ref 'X' not found");
        assert_eq!(loc, Location::top_of_file());
    }

    #[test]
    fn falls_back_to_top_for_unrecognised_error_format() {
        let loc = locate(HOUSE, "materials.toml: default_cement 'X' has no matching entry");
        assert_eq!(loc, Location::top_of_file());
    }
}
