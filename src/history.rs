//! Keeps timing analyses on disk, so progress stays visible over weeks.
//!
//! The file holds one analysis per line in JSON. New ones are appended, which cannot damage
//! older entries even if the computer fails while writing.

use crate::analysis::Analysis;
use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

/// A kept analysis.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    /// Milliseconds since 1970, also identifies the session.
    pub at: i64,
    pub analysis: Analysis,
}

impl Session {
    pub fn date(&self) -> String {
        self.format("%d.%m.%Y, %H:%M")
    }

    pub fn short_date(&self) -> String {
        self.format("%d.%m.")
    }

    fn format(&self, pattern: &str) -> String {
        DateTime::from_timestamp_millis(self.at)
            .map(|time| time.with_timezone(&Local).format(pattern).to_string())
            .unwrap_or_default()
    }
}

/// All kept analyses, oldest first.
#[derive(Debug, Default)]
pub struct History {
    /// None keeps everything in memory only.
    path: Option<PathBuf>,
    pub sessions: Vec<Session>,
}

impl History {
    /// Reads the file if there is one. Lines that cannot be read are skipped.
    pub fn load(path: PathBuf) -> Result<Self> {
        let text = match std::fs::read(&path) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error).context("Der Verlauf lässt sich nicht lesen"),
        };
        let mut sessions: Vec<Session> = text.lines().filter_map(parse).collect();
        sessions.sort_by_key(|s| s.at);
        Ok(Self {
            path: Some(path),
            sessions,
        })
    }

    /// Adds an analysis. It stays available until the end of the program if writing fails.
    pub fn add(&mut self, analysis: Analysis, now: DateTime<Local>) -> Result<()> {
        let last = self.sessions.last().map_or(i64::MIN, |s| s.at);
        let session = Session {
            at: now.timestamp_millis().max(last.saturating_add(1)),
            analysis,
        };
        let written = self.path.as_deref().map(|path| append(path, &session));
        self.sessions.push(session);
        written
            .unwrap_or(Ok(()))
            .context("Die Taktanalyse lässt sich nicht speichern")
    }

    pub fn remove(&mut self, at: i64) -> Result<()> {
        if let Some(path) = &self.path {
            remove_line(path, at).context("Die Taktanalyse lässt sich nicht löschen")?;
        }
        self.sessions.retain(|s| s.at != at);
        Ok(())
    }

    pub fn get(&self, at: i64) -> Option<&Session> {
        self.sessions.iter().find(|s| s.at == at)
    }

    /// Everything that was practised, latest first.
    pub fn exercises(&self) -> Vec<&Analysis> {
        let mut found: Vec<&Analysis> = Vec::new();
        for session in self.sessions.iter().rev() {
            let exercise = &session.analysis.exercise;
            if !found.iter().any(|a| a.exercise == *exercise) {
                found.push(&session.analysis);
            }
        }
        found
    }

    /// Sessions of an exercise, oldest first.
    pub fn of<'a>(&'a self, exercise: &'a str) -> impl Iterator<Item = &'a Session> {
        let sessions = self.sessions.iter();
        sessions.filter(move |s| s.analysis.exercise == exercise)
    }
}

fn parse(line: &str) -> Option<Session> {
    serde_json::from_str(line).ok()
}

fn append(path: &Path, session: &Session) -> Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    // A line break first keeps the entry apart from a line that was cut off.
    let line = format!("\n{}", serde_json::to_string(session)?);
    let mut options = std::fs::OpenOptions::new();
    let mut file = options.create(true).append(true).open(path)?;
    file.write_all(line.as_bytes())?;
    Ok(())
}

/// Rewrites the file without one session. Other lines are kept even if they are unreadable.
fn remove_line(path: &Path, at: i64) -> Result<()> {
    let bytes = std::fs::read(path)?;
    let text = String::from_utf8_lossy(&bytes);
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| !line.is_empty() && parse(line).is_none_or(|s| s.at != at))
        .collect();
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, kept.join("\n"))?;
    std::fs::rename(&temporary, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{Mark, Outcome};

    fn analysis(exercise: &str) -> Analysis {
        let outcomes = [
            Outcome::Timed(-12.5),
            Outcome::Wrong(Some(60)),
            Outcome::Wrong(None),
            Outcome::Missed,
        ];
        let marks = outcomes.iter().enumerate().map(|(index, outcome)| Mark {
            time: index as f64 * 0.5,
            pitch: 60,
            outcome: *outcome,
        });
        Analysis {
            exercise: exercise.to_owned(),
            tempo: "70 % Tempo".to_owned(),
            spelling: -1,
            marks: marks.collect(),
        }
    }

    #[test]
    fn sessions_survive_a_restart() {
        let folder =
            std::env::temp_dir().join(format!("miditieren-history-{}", std::process::id()));
        let path = folder.join("data/analysen.jsonl");
        let mut history = History::load(path.clone()).unwrap();
        let now = Local::now();
        for name in ["A", "B", "A"] {
            history.add(analysis(name), now).unwrap();
        }
        let loaded = History::load(path.clone()).unwrap();
        assert_eq!(loaded.sessions, history.sessions);
        let names: Vec<&str> = loaded
            .exercises()
            .iter()
            .map(|a| a.exercise.as_str())
            .collect();
        assert_eq!(names, ["A", "B"]);
        assert_eq!(loaded.of("A").count(), 2);

        // A damaged line costs only itself and survives deleting another one.
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str("\n{\"at\": 12, \"ana");
        std::fs::write(&path, text).unwrap();
        let mut history = History::load(path.clone()).unwrap();
        history.add(analysis("C"), now).unwrap();
        let first = history.sessions[0].at;
        history.remove(first).unwrap();
        let loaded = History::load(path.clone()).unwrap();
        assert_eq!(loaded.sessions, history.sessions);
        assert_eq!(loaded.sessions.len(), 3);
        assert!(loaded.get(first).is_none());
        assert!(std::fs::read_to_string(&path).unwrap().contains("\"ana"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
