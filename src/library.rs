//! Finds MIDI files in folders chosen by the user and groups them by subfolder.

use anyhow::{bail, Context, Result};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Group of files that were added one by one.
pub const SINGLE_FILES: &str = "Eigene Stücke";
/// Protects against choosing a whole drive by accident.
const MAX_FILES: usize = 50_000;

/// A MIDI file in the song list. Its contents are only read when it is opened.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryFile {
    pub path: PathBuf,
    pub title: String,
    /// Lower-case title for searching and sorting.
    key: String,
    /// Usually the genre, taken from the folder names.
    pub group: String,
    /// Chosen folder that contains the file, None for single files.
    pub root: Option<PathBuf>,
}

impl LibraryFile {
    pub fn single(path: &Path) -> Self {
        Self::new(path.to_owned(), SINGLE_FILES.to_owned(), None)
    }

    fn new(path: PathBuf, group: String, root: Option<PathBuf>) -> Self {
        let title = title_of(&path);
        Self {
            key: title.to_lowercase(),
            path,
            title,
            group,
            root,
        }
    }

    /// Checks the title against a lower-case search text.
    pub fn matches(&self, search: &str) -> bool {
        self.key.contains(search)
    }
}

/// Readable title from a file name.
pub fn title_of(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map_or_else(|| "MIDI-Datei".into(), |s| s.to_string_lossy());
    // Braces mark tone names in titles, see `music::Names::text`.
    stem.replace('_', " ")
        .replace('{', "(")
        .replace('}', ")")
        .trim()
        .to_owned()
}

fn is_midi(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["mid", "midi", "kar"].contains(&e.to_lowercase().as_str()))
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(|| path.to_string_lossy(), |n| n.to_string_lossy())
        .into_owned()
}

/// Lists all MIDI files below a folder. Subfolders become groups such as "Rock / 80er".
pub fn scan(root: &Path) -> Result<Vec<LibraryFile>> {
    let mut files = Vec::new();
    let mut open = vec![(root.to_owned(), String::new())];
    while let Some((folder, group)) = open.pop() {
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if folder == root => {
                return Err(error)
                    .with_context(|| format!("\"{}\" lässt sich nicht lesen", root.display()));
            }
            // A protected subfolder must not hide the rest of the collection.
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            // Links are skipped because they could lead in circles.
            if kind.is_dir() {
                let name = folder_name(&path);
                let group = if group.is_empty() {
                    name
                } else {
                    format!("{group} / {name}")
                };
                open.push((path, group));
            } else if kind.is_file() && is_midi(&path) {
                if files.len() == MAX_FILES {
                    bail!(
                        "\"{}\" enthält mehr als {MAX_FILES} MIDI-Dateien. Wähl bitte einzelne \
                         Unterordner.",
                        root.display()
                    );
                }
                let group = if group.is_empty() {
                    folder_name(root)
                } else {
                    group.clone()
                };
                files.push(LibraryFile::new(path, group, Some(root.to_owned())));
            }
        }
    }
    Ok(files)
}

/// Result of reading all chosen folders.
#[derive(Default)]
pub struct ScanResult {
    /// Sorted by group and title, without duplicates.
    pub files: Vec<LibraryFile>,
    pub problems: Vec<String>,
}

pub fn scan_all(roots: &[PathBuf], singles: &[PathBuf]) -> ScanResult {
    let mut result = ScanResult::default();
    for root in roots {
        match scan(root) {
            Ok(files) => result.files.extend(files),
            Err(error) => result.problems.push(format!("{error:#}")),
        }
    }
    result
        .files
        .extend(singles.iter().map(|p| LibraryFile::single(p)));
    sort(&mut result.files);
    result
}

/// Sorts by group and title and keeps the first of several equal paths.
pub fn sort(files: &mut Vec<LibraryFile>) {
    let mut known = HashSet::new();
    files.retain(|file| known.insert(file.path.clone()));
    files.sort_by_cached_key(|f| (f.group.to_lowercase(), f.group.clone(), f.key.clone()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_become_groups() {
        let root = std::env::temp_dir().join(format!("miditieren-library-{}", std::process::id()));
        for (folder, name) in [
            ("", "Lose_Datei.mid"),
            ("Rock", "b.MID"),
            ("Rock", "A.midi"),
            ("Rock", "cover.jpg"),
            ("Rock/80er", "c.kar"),
            ("jazz", "d.mid"),
        ] {
            let folder = root.join(folder);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join(name), b"").unwrap();
        }
        let single = root.join("Rock").join("b.MID");
        let missing = root.join("fehlt");
        let result = scan_all(&[root.clone(), missing], &[single]);
        std::fs::remove_dir_all(&root).unwrap();

        let found: Vec<(&str, &str)> = result
            .files
            .iter()
            .map(|f| (f.group.as_str(), f.title.as_str()))
            .collect();
        let base = folder_name(&root);
        let expected = [
            ("jazz", "d"),
            (base.as_str(), "Lose Datei"),
            ("Rock", "A"),
            ("Rock", "b"),
            ("Rock / 80er", "c"),
        ];
        assert_eq!(found, expected);
        assert_eq!(result.problems.len(), 1);
        assert!(result.files[3].matches("b") && !result.files[3].matches("x"));
    }

    #[test]
    fn titles_are_readable() {
        assert_eq!(title_of(Path::new("x/My_{Song}.mid")), "My (Song)");
    }
}
