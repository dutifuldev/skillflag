//! Skills compiled into the embedding program.
//!
//! A program that ships as a single binary has no `skills/` directory beside
//! it, so it hands the producer a static table of files instead (see
//! `Options::embedded_skills`). The table behaves like a virtual skills
//! directory. Entries use normalized modes: 0644 for files and 0755 for
//! directories, because the embedding mechanism (`include_bytes!`) does not
//! preserve on-disk modes.

use std::fmt;

/// One file of an embedded skill, addressed relative to the embedded skills
/// root (`<skill-id>/<relative-path>`, forward slashes).
///
/// Build it with [`EmbeddedFile::new`], which works in a `const` table.
#[derive(Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct EmbeddedFile {
    pub path: &'static str,
    pub contents: &'static [u8],
}

impl EmbeddedFile {
    pub const fn new(path: &'static str, contents: &'static [u8]) -> Self {
        Self { path, contents }
    }
}

impl fmt::Debug for EmbeddedFile {
    /// Shows the length of the contents in place of the bytes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmbeddedFile")
            .field("path", &self.path)
            .field("len", &self.contents.len())
            .finish()
    }
}

/// Sorted ids of the skills in `files` (top-level directories with a
/// `SKILL.md`).
pub fn skill_ids(files: &[EmbeddedFile]) -> Vec<&'static str> {
    let mut ids: Vec<&'static str> = Vec::new();
    for file in files {
        if let Some((top, rest)) = file.path.split_once('/') {
            if rest == "SKILL.md" && !ids.contains(&top) {
                ids.push(top);
            }
        }
    }
    ids.sort_unstable();
    ids
}

pub fn has_skill(files: &[EmbeddedFile], id: &str) -> bool {
    skill_md(files, id).is_some()
}

/// Contents of `<id>/SKILL.md`, when `files` holds the skill.
pub fn skill_md(files: &[EmbeddedFile], id: &str) -> Option<&'static [u8]> {
    files.iter().find_map(|file| {
        let (top, rest) = file.path.split_once('/')?;
        (top == id && rest == "SKILL.md").then_some(file.contents)
    })
}

/// All files in `files` that live under `<id>/`.
pub fn files_for(files: &[EmbeddedFile], id: &str) -> Vec<EmbeddedFile> {
    files
        .iter()
        .filter(|file| file.path.split_once('/').is_some_and(|(top, _)| top == id))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: &[EmbeddedFile] = &[
        EmbeddedFile::new("zeta/SKILL.md", b"zeta"),
        EmbeddedFile::new("alpha/notes/a.txt", b"a"),
        EmbeddedFile::new("alpha/SKILL.md", b"alpha"),
        EmbeddedFile::new("loose/notes.txt", b"no SKILL.md beside it"),
        EmbeddedFile::new("README.md", b"not inside a skill"),
    ];

    #[test]
    fn skills_are_the_directories_with_a_skill_md() {
        assert_eq!(skill_ids(FILES), vec!["alpha", "zeta"]);
        assert!(has_skill(FILES, "alpha"));
        assert!(!has_skill(FILES, "loose"));
        assert!(!has_skill(FILES, "README.md"));
        assert_eq!(skill_md(FILES, "zeta"), Some(&b"zeta"[..]));
        assert_eq!(skill_md(FILES, "nope"), None);
    }

    #[test]
    fn files_for_keeps_only_one_skill() {
        let paths: Vec<&str> = files_for(FILES, "alpha").iter().map(|f| f.path).collect();
        assert_eq!(paths, vec!["alpha/notes/a.txt", "alpha/SKILL.md"]);
        assert!(files_for(FILES, "alph").is_empty());
    }

    #[test]
    fn debug_shows_a_length_in_place_of_the_bytes() {
        assert_eq!(
            format!("{:?}", FILES[0]),
            "EmbeddedFile { path: \"zeta/SKILL.md\", len: 4 }"
        );
    }
}
