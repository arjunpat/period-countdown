//! Loading every school listed in a data directory.

use std::{
    fmt, io,
    path::{Path, PathBuf},
};

use indexmap::IndexMap;
use serde::Deserialize;

use crate::{Diagnostic, Source, model::SchoolData, parse_school};

/// A school as served by the API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct School {
    /// The id used in URLs and stored in user preferences, such as `mvhs`.
    pub id: String,
    /// The name shown to users, such as `Mountain View High School, CA`.
    pub name: String,
    pub data: SchoolData,
}

/// Every live school in a data directory, in directory order.
#[derive(Debug, Clone)]
pub struct Dataset {
    pub schools: Vec<School>,
}

/// One entry of `directory.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectoryEntry {
    name: String,
    /// The data folder, when it differs from the id. Lets schools share data.
    folder: Option<String>,
    /// Schools with `"live": false` are validated but not served.
    #[serde(default = "default_live")]
    live: bool,
}

fn default_live() -> bool {
    true
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("could not read {}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("invalid {}: {source}", path.display())]
    Directory {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("{}", InvalidSummary(.0))]
    Invalid(Vec<Diagnostic>),
}

struct InvalidSummary<'a>(&'a [Diagnostic]);

impl fmt::Display for InvalidSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let files: Vec<&str> = self.0.iter().map(|d| d.file.as_str()).collect();
        write!(f, "invalid school data in {}", files.join(", "))
    }
}

impl Dataset {
    /// Loads and validates every school listed in `dir/directory.json`.
    ///
    /// Each school's files are `dir/{folder}/school.txt` and
    /// `dir/{folder}/schedule.txt`. Fails if any listed school, live or not,
    /// has errors; [`LoadError::Invalid`] has one diagnostic per bad school.
    pub fn load(dir: &Path) -> Result<Self, LoadError> {
        let directory_path = dir.join("directory.json");
        let directory_text =
            std::fs::read_to_string(&directory_path).map_err(|source| LoadError::Io {
                path: directory_path.clone(),
                source,
            })?;
        let directory: IndexMap<String, DirectoryEntry> = serde_json::from_str(&directory_text)
            .map_err(|source| LoadError::Directory {
                path: directory_path,
                source,
            })?;

        let mut schools = Vec::new();
        let mut diagnostics = Vec::new();

        for (id, entry) in directory {
            let folder = dir.join(entry.folder.as_deref().unwrap_or(&id));
            let read = |name: &str| {
                let path = folder.join(name);
                Source::from_file(&path).map_err(|source| LoadError::Io { path, source })
            };

            match parse_school(&read("school.txt")?, &read("schedule.txt")?) {
                Ok(data) if entry.live => schools.push(School {
                    id,
                    name: entry.name,
                    data,
                }),
                // Schools sharing a folder share its errors; report them once.
                Err(diagnostic) if !diagnostics.contains(&diagnostic) => {
                    diagnostics.push(diagnostic);
                }
                Ok(_) | Err(_) => {}
            }
        }

        if diagnostics.is_empty() {
            Ok(Self { schools })
        } else {
            Err(LoadError::Invalid(diagnostics))
        }
    }

    pub fn get(&self, id: &str) -> Option<&School> {
        self.schools.iter().find(|school| school.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCHOOL: &str =
        "* periods\nPeriod 1\n\n* schedule weekend \"Weekend\"\n8:00 Period 1\n9:00 Free\n";
    const SCHEDULE: &str = "* repeat 2021/8/8\nweekend\n";

    fn write_school(dir: &Path, folder: &str, school: &str) {
        let folder = dir.join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("school.txt"), school).unwrap();
        std::fs::write(folder.join("schedule.txt"), SCHEDULE).unwrap();
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("timing-data-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn keeps_directory_order_follows_folders_and_hides_unlisted() {
        let dir = temp_dir("order");
        write_school(&dir, "zeta", SCHOOL);
        write_school(&dir, "alpha", SCHOOL);
        write_school(&dir, "hidden", SCHOOL);
        std::fs::write(
            dir.join("directory.json"),
            r#"{
                "zeta": {"name": "Zeta High"},
                "alpha": {"name": "Alpha High"},
                "alias": {"name": "Alias High", "folder": "alpha"},
                "hidden": {"name": "Hidden High", "live": false}
            }"#,
        )
        .unwrap();

        let dataset = Dataset::load(&dir).unwrap();
        let ids: Vec<_> = dataset.schools.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["zeta", "alpha", "alias"]);
        assert_eq!(dataset.get("alias").unwrap().name, "Alias High");
        assert!(dataset.get("hidden").is_none());
    }

    #[test]
    fn reports_every_invalid_school_including_hidden_ones() {
        let dir = temp_dir("invalid");
        write_school(&dir, "good", SCHOOL);
        write_school(&dir, "bad", &SCHOOL.replace("Period 1", "Lunch"));
        write_school(&dir, "hidden", &SCHOOL.replace("Period 1", "Lunch"));
        std::fs::write(
            dir.join("directory.json"),
            r#"{"good": {"name": "G"}, "bad": {"name": "B"}, "hidden": {"name": "H", "live": false}}"#,
        )
        .unwrap();

        let Err(LoadError::Invalid(diagnostics)) = Dataset::load(&dir) else {
            panic!("expected invalid data");
        };
        assert_eq!(diagnostics.len(), 2);
        assert!(diagnostics[0].file.ends_with("bad/school.txt"));
    }

    #[test]
    fn reports_a_shared_folder_once() {
        let dir = temp_dir("shared");
        write_school(&dir, "bad", &SCHOOL.replace("Period 1", "Lunch"));
        std::fs::write(
            dir.join("directory.json"),
            r#"{"bad": {"name": "B"}, "alias": {"name": "A", "folder": "bad"}}"#,
        )
        .unwrap();

        let Err(LoadError::Invalid(diagnostics)) = Dataset::load(&dir) else {
            panic!("expected invalid data");
        };
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn rejects_unknown_directory_fields() {
        let dir = temp_dir("fields");
        std::fs::write(
            dir.join("directory.json"),
            r#"{"a": {"name": "A", "lve": false}}"#,
        )
        .unwrap();
        assert!(matches!(
            Dataset::load(&dir),
            Err(LoadError::Directory { .. })
        ));
    }
}
