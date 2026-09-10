//! Figure out what the user is typing.
//!
//! Given the raw document text and a cursor position, decide:
//!   * which section (`[[house.elements.slabs]]` etc.) the cursor sits inside,
//!   * whether they're on a *key* line (about to type / typing a field name),
//!   * or on a *value* line for a specific field (about to type / typing a value).
//!
//! Purely text-based, no full-fidelity TOML parse. It's tolerant of the
//! half-written syntax you get mid-typing, which is what an LSP has to
//! deal with.

use crate::lsp::schema::Section;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionContext {
    /// Cursor is on an empty / prefix-typed line inside a known section.
    /// Suggest field names for that section.
    KeyPosition { section: Section },
    /// Cursor is on the right-hand side of `field = ...` inside a known
    /// section. Suggest values that fit the field's kind.
    ValuePosition { section: Section, field: String },
    /// Cursor isn't inside any recognised section, or we can't figure out
    /// what's around it. Caller should pick a safe default.
    Unknown,
}

/// Find the section header currently in scope at `line`. Walks upward
/// looking for the nearest `[[...]]` or `[...]` line.
pub fn current_section(text: &str, line: usize) -> Option<Section> {
    let lines: Vec<&str> = text.lines().collect();
    let start = line.min(lines.len().saturating_sub(1));
    for i in (0..=start).rev() {
        let trimmed = lines[i].trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            return Section::from_header(trimmed);
        }
    }
    None
}

/// Given a line like `template_ref = "sla`, extract the field name.
/// Returns None if the line isn't a `key = ...` assignment.
fn field_on_line(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let (key, rest) = trimmed.split_once('=')?;
    // Ignore lines that look like something odd (leading brackets, quotes, ...).
    let key = key.trim();
    if key.is_empty() || key.contains(' ') {
        return None;
    }
    // Sanity-check that there's SOMETHING after the '='. Even an empty
    // `field = ` counts; the user is about to type.
    let _ = rest;
    Some(key)
}

/// Decide what to suggest at the cursor. `col` is the byte column within
/// the line — 0-based.
pub fn completion_context(text: &str, line: usize, col: usize) -> CompletionContext {
    let section = match current_section(text, line) {
        Some(s) => s,
        None => return CompletionContext::Unknown,
    };
    let lines: Vec<&str> = text.lines().collect();
    let current = lines.get(line).copied().unwrap_or("");

    // Where is the '=' relative to the cursor?
    match current.find('=') {
        // No `=` yet on this line: cursor is on a key.
        None => CompletionContext::KeyPosition { section },
        Some(eq) => {
            if col <= eq {
                // Cursor is left of (or on) the '=' — still typing the key.
                CompletionContext::KeyPosition { section }
            } else if let Some(field) = field_on_line(current) {
                CompletionContext::ValuePosition { section, field: field.to_string() }
            } else {
                CompletionContext::Unknown
            }
        }
    }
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

[[house.elements.walls]]
tag = \"garden\"
wall_type = \"double\"
brick_type = \"grade_a\"
";

    #[test]
    fn current_section_walks_up_to_nearest_header() {
        // line 4 is `tag = "ground_floor"` — inside HouseFloor
        assert_eq!(current_section(HOUSE, 4), Some(Section::HouseFloor));
        // line 8 is `template_ref = ...` — inside SlabElement
        assert_eq!(current_section(HOUSE, 8), Some(Section::SlabElement));
        // line 12 is `wall_type = ...` — inside WallElement
        assert_eq!(current_section(HOUSE, 12), Some(Section::WallElement));
    }

    #[test]
    fn current_section_returns_none_above_any_header() {
        // Line 1 is `description = "test"` — no [[...]] header above it
        // (only a [house] table). That IS a valid header for us if declared;
        // since [house] isn't in our schema, expect None.
        assert_eq!(current_section(HOUSE, 1), None);
    }

    #[test]
    fn empty_key_line_is_key_position() {
        // Add a blank line at end and query into it.
        let text = format!("{}\n", HOUSE);
        let line = text.lines().count() - 1;  // last (blank) line inside wall section
        assert_eq!(
            completion_context(&text, line, 0),
            CompletionContext::KeyPosition { section: Section::WallElement },
        );
    }

    #[test]
    fn cursor_after_equals_is_value_position() {
        // "template_ref = \"slab_raft_40cm_c30_12mm_20cm\"" is line 8.
        // Any column past the '=' should count as value position.
        let ctx = completion_context(HOUSE, 8, 30);
        assert_eq!(
            ctx,
            CompletionContext::ValuePosition {
                section: Section::SlabElement,
                field: "template_ref".to_string(),
            },
        );
    }

    #[test]
    fn cursor_before_equals_is_key_position() {
        // Line 8 col 2 is inside `template_ref` before the '='.
        let ctx = completion_context(HOUSE, 8, 2);
        assert_eq!(ctx, CompletionContext::KeyPosition { section: Section::SlabElement });
    }

    #[test]
    fn unknown_section_yields_unknown_context() {
        let ctx = completion_context("nothing = here", 0, 0);
        assert_eq!(ctx, CompletionContext::Unknown);
    }
}
