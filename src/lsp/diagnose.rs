//! Buffer-based diagnostics.
//!
//! `validate_configs` (in `commands::validate`) does the cross-file work:
//! "does this template_ref point at a real template?" That takes the *saved*
//! files and cares about whole-project consistency.
//!
//! This module does the complementary local job: given the raw text of one
//! open buffer, find:
//!   * keys that aren't part of the current section's schema (typos),
//!   * string values that don't match the field's declared enum variants,
//!   * `template_ref`-style tag values that don't exist in the catalog
//!     (when a catalog is supplied by the caller).
//!
//! Reports are line-precise, tolerant of half-typed syntax, and don't
//! require any TOML parser.

use std::collections::HashMap;

use crate::lsp::schema::{FieldKind, FieldSpec, Section, TagKind};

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

/// Known valid tags for each `TagKind`, gathered from the on-disk catalog
/// files. The LSP loads these once and hands them to `diagnose_with_catalog`.
#[derive(Debug, Default, Clone)]
pub struct Catalog {
    pub tags: HashMap<TagKind, Vec<String>>,
}

impl Catalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, kind: TagKind, tags: Vec<String>) {
        self.tags.insert(kind, tags);
    }

    pub fn contains(&self, kind: TagKind, value: &str) -> bool {
        self.tags
            .get(&kind)
            .map(|v| v.iter().any(|t| t == value))
            .unwrap_or(true) // absent = catalog not loaded → don't warn
    }

    pub fn known(&self, kind: TagKind) -> Vec<String> {
        self.tags.get(&kind).cloned().unwrap_or_default()
    }
}

/// Walk the buffer and emit the schema-only checks (unknown keys, invalid
/// enum values). Kept for callers that don't have a catalog handy.
pub fn diagnose(text: &str) -> Vec<BufferDiagnostic> {
    diagnose_with_catalog(text, &Catalog::new())
}

/// Same as `diagnose`, but also flags `template_ref` / `steel_tag` / etc.
/// whose value isn't in the supplied catalog.
pub fn diagnose_with_catalog(text: &str, catalog: &Catalog) -> Vec<BufferDiagnostic> {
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
        let Some(field) = matched else {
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
        };

        match field.kind {
            FieldKind::Enum(variants_fn) => {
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
            FieldKind::TagRef(kind) => {
                if let Some(value_span) = string_literal_after_eq(line, eq_at) {
                    let value = &line[value_span.clone()];
                    if !catalog.contains(kind, value) {
                        let known = catalog.known(kind);
                        let hint = if known.is_empty() {
                            "".to_string()
                        } else {
                            let mut suggestions = known.clone();
                            suggestions.sort_by_key(|s| levenshtein(value, s));
                            suggestions.truncate(3);
                            format!(" Did you mean: {}?", suggestions.join(", "))
                        };
                        diagnostics.push(BufferDiagnostic {
                            line: line_idx,
                            col_range: value_span,
                            severity: Severity::Warning,
                            message: format!(
                                "`{}` isn't a known {} tag (in `{}`).{}",
                                value, tag_kind_label(kind), kind.file(), hint
                            ),
                        });
                    }
                }
            }
            _ => {}
        }
    }

    diagnostics
}

fn tag_kind_label(kind: TagKind) -> &'static str {
    match kind {
        TagKind::SlabTemplate => "slab template",
        TagKind::BeamTemplate => "beam template",
        TagKind::StairsTemplate => "stairs template",
        TagKind::Cement => "cement",
        TagKind::Sand => "sand",
        TagKind::Steel => "steel",
        TagKind::Mortar => "mortar",
    }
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

/// Standard Levenshtein distance (edit distance), used only to rank typo
/// suggestions.
fn levenshtein(a: &str, b: &str) -> usize {
    let a = a.as_bytes();
    let b = b.as_bytes();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        curr[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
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
        assert!(diagnose(text).is_empty());
    }

    // ── TagRef checks ───────────────────────────────────────────────────

    fn catalog_with_slab_templates(names: &[&str]) -> Catalog {
        let mut c = Catalog::new();
        c.insert(TagKind::SlabTemplate, names.iter().map(|s| s.to_string()).collect());
        c
    }

    #[test]
    fn tagref_absent_catalog_stays_silent() {
        // Empty Catalog → assume the LSP hasn't loaded catalogs yet;
        // don't emit false positives.
        let text = "[[house.elements.slabs]]\ntemplate_ref = \"anything\"\n";
        assert!(diagnose(text).is_empty());
    }

    #[test]
    fn tagref_known_value_is_silent() {
        let text = "[[house.elements.slabs]]\ntemplate_ref = \"good\"\n";
        let catalog = catalog_with_slab_templates(&["good"]);
        assert!(diagnose_with_catalog(text, &catalog).is_empty());
    }

    #[test]
    fn tagref_unknown_value_warns_and_suggests() {
        let text = "[[house.elements.slabs]]\ntemplate_ref = \"slap_raft_40cm\"\n";
        let catalog = catalog_with_slab_templates(&[
            "slab_raft_40cm_c30_12mm_20cm",
            "slab_floor_20cm_c30_12mm_15cm",
        ]);
        let ds = diagnose_with_catalog(text, &catalog);
        assert_eq!(ds.len(), 1);
        assert_eq!(ds[0].severity, Severity::Warning);
        assert!(ds[0].message.contains("slap_raft_40cm"));
        // Nearest match by edit distance is the raft one.
        assert!(ds[0].message.contains("slab_raft_40cm_c30_12mm_20cm"));
    }

    #[test]
    fn tagref_col_range_covers_just_the_value() {
        let text = "[[house.elements.slabs]]\ntemplate_ref = \"nope\"\n";
        let catalog = catalog_with_slab_templates(&["yep"]);
        let ds = diagnose_with_catalog(text, &catalog);
        assert_eq!(ds.len(), 1);
        // The value is at col 16..20 (after `template_ref = "`).
        assert_eq!(ds[0].col_range, 16..20);
    }
}
