//! Go-to-definition support.
//!
//! Given the buffer text plus a cursor position, decide whether the cursor
//! is sitting on a TagRef value (e.g. `template_ref = "slab_raft_..."`).
//! If it is, tell the caller which catalog file to open and which line to
//! land on.
//!
//! The lookup in the catalog is line-based (find `tag = "..."` or
//! `code = "..."` in the target file), so it works without a TOML parser
//! and copes with slightly broken files while typing.

use std::path::{Path, PathBuf};

use crate::lsp::context::current_section;
use crate::lsp::schema::{FieldKind, TagKind};

/// Where to jump to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionTarget {
    /// Absolute path to the file that defines the target.
    pub path: PathBuf,
    /// 0-based line in that file.
    pub line: usize,
    /// Byte column range on that line — highlights the tag itself.
    pub col_range: std::ops::Range<usize>,
}

/// Try to resolve a definition for the cursor. `workspace_root` is used
/// to turn the catalog's relative path (`data/components/slabs.toml`) into
/// an absolute one.
pub fn goto_definition_at(
    text: &str,
    line: usize,
    _col: usize,
    workspace_root: &Path,
    load_catalog_contents: impl FnOnce(&Path) -> Option<String>,
) -> Option<DefinitionTarget> {
    let section = current_section(text, line)?;
    let line_text = text.lines().nth(line)?;

    // Figure out which field this line is; it must be a TagRef.
    let eq_at = line_text.find('=')?;
    let key = line_text[..eq_at].trim();
    let field = section.fields().iter().find(|f| f.name == key)?;
    let FieldKind::TagRef(kind) = field.kind else {
        return None;
    };

    // Grab the value between the quotes.
    let value_range = string_value_col_range(line_text)?;
    let value = &line_text[value_range];

    // Resolve the catalog file and look for the tag inside it.
    let catalog_path = workspace_root.join(kind.file());
    let contents = load_catalog_contents(&catalog_path)?;
    let (target_line, target_col_range) = find_tag_in_catalog(&contents, kind, value)?;

    Some(DefinitionTarget {
        path: catalog_path,
        line: target_line,
        col_range: target_col_range,
    })
}

/// Scan a catalog file's text for the given `tag_value`. The key that
/// declares a tag is normally `tag = "..."`, but a few catalogs use
/// `code = "..."`. Try both.
fn find_tag_in_catalog(
    contents: &str,
    kind: TagKind,
    tag_value: &str,
) -> Option<(usize, std::ops::Range<usize>)> {
    let key_names = tag_key_names(kind);
    for (i, line) in contents.lines().enumerate() {
        let Some(eq_at) = line.find('=') else { continue };
        let key = line[..eq_at].trim();
        if !key_names.iter().any(|k| *k == key) {
            continue;
        }
        let Some(range) = string_value_col_range(line) else { continue };
        if &line[range.clone()] == tag_value {
            return Some((i, range));
        }
    }
    None
}

fn tag_key_names(kind: TagKind) -> &'static [&'static str] {
    match kind {
        // slabs.toml, materials.toml, mortars.toml declare items via `tag = "..."`
        TagKind::SlabTemplate | TagKind::Cement | TagKind::Sand | TagKind::Steel => &["tag"],
        TagKind::Mortar => &["mix_type"],
        // beams.toml and stairs.toml declare items via `code = "..."`
        TagKind::BeamTemplate | TagKind::StairsTemplate => &["code"],
    }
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
    use std::path::PathBuf;

    const HOUSE: &str = "\
[[house.elements.slabs]]
tag = \"foundation_raft\"
template_ref = \"slab_raft_40cm_c30_12mm_20cm\"
";

    const SLABS: &str = "\
[[slabs]]
name = \"Some other slab\"
tag = \"slab_floor_20cm_c30_12mm_15cm\"
thickness_cm = 20.0

[[slabs]]
name = \"The raft\"
tag = \"slab_raft_40cm_c30_12mm_20cm\"
thickness_cm = 40.0
";

    fn root() -> PathBuf {
        PathBuf::from("/tmp/fake_root")
    }

    #[test]
    fn resolves_template_ref_to_the_tag_line_in_slabs_toml() {
        let target = goto_definition_at(
            HOUSE, 2, 15, &root(), |_| Some(SLABS.to_string()),
        ).unwrap();

        assert_eq!(target.path, root().join("data/components/slabs.toml"));
        // The matching `tag = "slab_raft_40cm_c30_12mm_20cm"` is on line 7 of SLABS.
        assert_eq!(target.line, 7);
        let target_line_text = SLABS.lines().nth(7).unwrap();
        assert_eq!(&target_line_text[target.col_range.clone()], "slab_raft_40cm_c30_12mm_20cm");
    }

    #[test]
    fn returns_none_when_cursor_isnt_on_a_tag_ref_field() {
        // Line 1 is `tag = "foundation_raft"`. That's just `Text`, not a TagRef.
        let target = goto_definition_at(
            HOUSE, 1, 0, &root(), |_| Some(SLABS.to_string()),
        );
        assert!(target.is_none());
    }

    #[test]
    fn returns_none_when_value_not_in_catalog() {
        let text = "[[house.elements.slabs]]\ntemplate_ref = \"missing\"\n";
        let target = goto_definition_at(
            text, 1, 15, &root(), |_| Some(SLABS.to_string()),
        );
        assert!(target.is_none());
    }

    #[test]
    fn resolves_beam_template_via_code_key() {
        let beams = "\
[[beams]]
name = \"Beam A\"
code = \"beam_wall_250w_500h_12mm\"
";
        let text = "[[house.elements.beams]]\ntemplate_ref = \"beam_wall_250w_500h_12mm\"\n";
        let target = goto_definition_at(
            text, 1, 15, &root(), |_| Some(beams.to_string()),
        ).unwrap();
        assert_eq!(target.line, 2);
    }

    #[test]
    fn returns_none_when_workspace_load_fails() {
        let target = goto_definition_at(
            HOUSE, 2, 15, &root(), |_| None,
        );
        assert!(target.is_none());
    }
}
