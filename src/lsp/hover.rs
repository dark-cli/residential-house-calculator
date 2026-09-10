//! Hover: what does the field under the cursor mean?
//!
//! Given the buffer text plus a cursor position, look for a schema field at
//! the cursor. If we find one, hand back a small markdown block: name,
//! required/optional, expected type, allowed values if it's an enum, and
//! the doc string from the schema.

use crate::lsp::context::current_section;
use crate::lsp::schema::{FieldKind, FieldSpec, Section};

/// A hover reply, ready to be shipped in `Hover`. The `line`/`col_range`
/// tell the LSP where to draw the underline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoverInfo {
    pub markdown: String,
    pub line: usize,
    pub col_range: std::ops::Range<usize>,
}

/// Find the field the cursor is on and return a hover blurb. Returns None
/// if the cursor isn't on a schema-known key.
pub fn hover_at(text: &str, line: usize, col: usize) -> Option<HoverInfo> {
    let section = current_section(text, line)?;
    let line_text = text.lines().nth(line)?;

    let (key, key_range) = key_at_line(line_text, col)?;
    let field = section.fields().iter().find(|f| f.name == key)?;

    Some(HoverInfo {
        markdown: render(section, field),
        line,
        col_range: key_range,
    })
}

/// Return the key name on this line if the cursor sits on or after it.
/// The col isn't strictly checked; we just want the field name.
fn key_at_line(line: &str, _col: usize) -> Option<(String, std::ops::Range<usize>)> {
    let eq = line.find('=')?;
    let key_part = &line[..eq];
    let trimmed = key_part.trim();
    if trimmed.is_empty() || trimmed.contains(' ') {
        return None;
    }
    let start = line.find(trimmed).unwrap_or(0);
    Some((trimmed.to_string(), start..(start + trimmed.len())))
}

fn render(section: Section, field: &FieldSpec) -> String {
    let type_str = match field.kind {
        FieldKind::Text => "text".to_string(),
        FieldKind::Phase => "text (phase label)".to_string(),
        FieldKind::Integer => "integer".to_string(),
        FieldKind::Number => "number".to_string(),
        FieldKind::Enum(f) => format!("one of: {}", f().join(", ")),
        FieldKind::TagRef(k) => format!("tag from `{}`", k.file()),
    };
    let requirement = if field.required { "**required**" } else { "*optional*" };
    format!(
        "**`{}`** — {}\n\n\
         *Type:* {}\n\n\
         *Section:* `{:?}`\n\n\
         {}",
        field.name, requirement, type_str, section, field.doc
    )
}

// ─────────────────────────── tests ──────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    const HOUSE: &str = "\
[[house.elements.slabs]]
tag = \"foundation_raft\"
template_ref = \"slab_raft_40cm_c30_12mm_20cm\"
floor_index = 0
";

    #[test]
    fn hover_on_known_key_returns_info() {
        let h = hover_at(HOUSE, 1, 1).unwrap();
        assert!(h.markdown.contains("`tag`"));
        assert!(h.markdown.contains("**required**"));
    }

    #[test]
    fn hover_on_template_ref_mentions_the_catalog_file() {
        let h = hover_at(HOUSE, 2, 3).unwrap();
        assert!(h.markdown.contains("data/components/slabs.toml"));
    }

    #[test]
    fn hover_on_integer_field_says_integer() {
        let h = hover_at(HOUSE, 3, 3).unwrap();
        assert!(h.markdown.contains("integer"));
    }

    #[test]
    fn hover_on_unknown_key_returns_none() {
        let text = "[[house.elements.slabs]]\nbogus = 1\n";
        assert!(hover_at(text, 1, 3).is_none());
    }

    #[test]
    fn hover_outside_a_section_returns_none() {
        assert!(hover_at("foo = 1", 0, 0).is_none());
    }

    #[test]
    fn hover_on_enum_field_lists_variants() {
        let text = "[[house.elements.walls]]\nbrick_type = \"grade_a\"\n";
        let h = hover_at(text, 1, 3).unwrap();
        assert!(h.markdown.contains("grade_a"));
        assert!(h.markdown.contains("red_brick"));
    }
}
