//! Buffer-based diagnostics.
//!
//! `validate_configs` (in `commands::validate`) does the cross-file work:
//! "does this template_ref point at a real template?" That takes the *saved*
//! files and cares about whole-project consistency.
//!
//! This module does the complementary local job: given the raw text of one
//! open buffer, find:
//!   * keys that aren't part of the current section's schema (typos), and
//!   * string values that don't match the field's declared enum variants.
//!
//! Reports are line-precise, tolerant of half-typed syntax, and don't
//! require any TOML parser.

use crate::lsp::schema::{FieldKind, FieldSpec, Section};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

/// A single diagnostic. `line` is 0-based. `col_range` spans byte columns
/// on that line (`start..end`, half-open).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferDiagnostic {
    pub line: usize,
    pub col_range: std::ops::Range<usize>,
    pub severity: Severity,
    pub message: String,
}

/// Walk the buffer top to bottom, tracking the current section from
/// `[[...]]` / `[...]` headers, and emit a diagnostic for every key or
/// enum value that doesn't fit the section's schema.
pub fn diagnose(text: &str) -> Vec<BufferDiagnostic> {
    let mut diagnostics = Vec::new();
    let mut current: Option<Section> = None;

    for (line_idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // Section header?
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            current = Section::from_header(trimmed);
            continue;
        }

        // key = value line?
        let Some(section) = current else { continue };
        let Some(eq_at) = line.find('=') else { continue };

        let key = line[..eq_at].trim();
        if key.is_empty() {
            continue;
        }

        // Unknown key?
        let fields = section.fields();
        let matched: Option<&FieldSpec> = fields.iter().find(|f| f.name == key);
        if matched.is_none() {
            // Column range of the key itself, so the squiggle lands under the typo.
            let key_start = line.find(key).unwrap_or(0);
            diagnostics.push(BufferDiagnostic {
                line: line_idx,
                col_range: key_start..(key_start + key.len()),
                severity: Severity::Warning,
                message: format!(
                    "unknown field `{}` for this section (see schema; run `cargo run validate` for full check)",
                    key
                ),
            });
            continue;
        }

        // Known key. Check enum values.
        if let Some(field) = matched {
            if let FieldKind::Enum(variants_fn) = field.kind {
                if let Some(value_span) = string_literal_after_eq(line, eq_at) {
                    let value = &line[value_span.clone()];
                    let variants = variants_fn();
                    if !variants.contains(&value) {
                        diagnostics.push(BufferDiagnostic {
                            line: line_idx,
                            col_range: value_span,
                            severity: Severity::Error,
                            message: format!(
                                "`{}` is not a valid `{}` value. Expected one of: {}",
                                value, field.name, variants.join(", ")
                            ),
                        });
                    }
                }
            }
        }
    }

    diagnostics
}

/// Find a double-quoted string literal on `line` after byte position `after`.
/// Returns the byte range of the CONTENT between the quotes (exclusive of quotes).
fn string_literal_after_eq(line: &str, after: usize) -> Option<std::ops::Range<usize>> {
    let tail = &line[after + 1..];
    let quote_1 = tail.find('"')?;
    let content_start_local = quote_1 + 1;
    let quote_2_rel = tail[content_start_local..].find('"')?;
    let content_start = after + 1 + content_start_local;
    let content_end = content_start + quote_2_rel;
    Some(content_start..content_end)
}

// ─────────────────────────── tests ──────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_keys_produce_no_diagnostics() {
        let text = "\
[[house.elements.slabs]]
tag = \"foundation_raft\"
template_ref = \"slab_raft_40cm_c30_12mm_20cm\"
floor_index = 0
order = 1
phase = \"Foundation\"
";
        assert!(diagnose(text).is_empty());
    }

    #[test]
    fn unknown_key_produces_a_warning() {
        let text = "\
[[house.elements.slabs]]
tag = \"foundation_raft\"
templte_ref = \"typo\"
";
        let ds = diagnose(text);
        assert_eq!(ds.len(), 1);
        assert_eq!(ds[0].line, 2);
        assert_eq!(ds[0].severity, Severity::Warning);
        assert!(ds[0].message.contains("templte_ref"));
    }

    #[test]
    fn unknown_enum_value_produces_an_error() {
        let text = "\
[[house.elements.walls]]
brick_type = \"grade_x\"
";
        let ds = diagnose(text);
        assert_eq!(ds.len(), 1);
        assert_eq!(ds[0].line, 1);
        assert_eq!(ds[0].severity, Severity::Error);
        assert!(ds[0].message.contains("grade_x"));
        assert!(ds[0].message.contains("grade_a"));
    }

    #[test]
    fn valid_enum_value_produces_nothing() {
        let text = "[[house.elements.walls]]\nbrick_type = \"grade_a\"\n";
        assert!(diagnose(text).is_empty());
    }

    #[test]
    fn keys_outside_known_sections_are_ignored() {
        // `[house]` isn't in our schema — no diagnostics inside it.
        let text = "[house]\nfoo = \"bar\"\n";
        assert!(diagnose(text).is_empty());
    }

    #[test]
    fn column_range_points_at_the_key_or_value() {
        let text = "[[house.elements.slabs]]\n  bogus = 1\n";
        let ds = diagnose(text);
        assert_eq!(ds.len(), 1);
        // The key 'bogus' starts at column 2 (two-space indent).
        assert_eq!(ds[0].col_range, 2..7);
    }

    #[test]
    fn header_switches_reset_section_tracking() {
        let text = "\
[[house.elements.slabs]]
tag = \"a\"
[[house.elements.walls]]
tag = \"b\"
";
        // Both 'tag' entries are valid in their respective sections.
        assert!(diagnose(text).is_empty());
    }
}
