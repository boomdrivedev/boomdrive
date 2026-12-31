//! Whether one tool reads what another prints. The tool that prints keeps
//! a folder of its answers, each one file as it printed it; the tool that
//! reads gives its own reader over such a folder; and [`check`] names the
//! tool, the reader, the file and the field of each answer that the reader
//! does not read. `README.md` holds the recipe and the list of who reads
//! what.
//!
//! A file is `<command>/<state>.json` where the command exited 0, and
//! `<command>/<state>.exit-<n>.json` where it exited `<n>`.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde_json::Value;

/// What a reader says of one file of a folder: none where it read it as
/// what it is, a refusal read as a refusal among them, else its words.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Said {
    /// The file within its folder.
    pub file: String,
    pub refused: Option<String>,
}

/// A tool's own reader of another tool's answers.
pub trait Reader {
    /// What it says of each file of `folder` whose command it reads, or
    /// why it could not say.
    fn read(&self, folder: &Path) -> Result<Vec<Said>, String>;
}

/// A reader as a program, built from its tool's source: it takes the
/// folder and the version of the tool that printed, and prints one [`Said`]
/// a line, as JSON.
#[derive(Clone, Debug)]
pub struct Program {
    pub path: PathBuf,
    pub printed_by: String,
}

impl Reader for Program {
    fn read(&self, folder: &Path) -> Result<Vec<Said>, String> {
        let named = self.path.display();
        let output = Command::new(&self.path)
            .arg(folder)
            .arg(&self.printed_by)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("{named} does not run: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "{named} ended with {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|line| {
                serde_json::from_str(line)
                    .map_err(|error| format!("{named} printed {line:?}: {error}"))
            })
            .collect()
    }
}

/// A tool at a version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    pub name: String,
    pub version: String,
}

impl fmt::Display for Tool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.name, self.version)
    }
}

/// One tool that reads another's answers, to each of `commands`.
#[derive(Clone, Debug)]
pub struct Pair {
    pub tool: Tool,
    pub reader: Tool,
    pub commands: Vec<String>,
}

/// An answer that a reader does not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub tool: Tool,
    pub reader: Tool,
    pub file: String,
    /// The field that it stops at, as `sends[].notes[].note`, or none where
    /// neither a trial nor the reader's words name one.
    pub field: Option<String>,
    pub words: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Finding {
            tool,
            reader,
            file,
            field,
            words,
        } = self;
        write!(f, "{reader} does not read {file} of {tool}, ")?;
        match field {
            Some(field) => write!(f, "at the field {field}: {words}"),
            None => write!(f, "and names no field: {words}"),
        }
    }
}

/// Each answer of `folder` to a command of `pair` that `reader` does not
/// read, and each command that the folder holds no answer to, so that a
/// folder with nothing in it never passes. An error is a folder that could
/// not be read or a reader that gave no answer.
pub fn check(pair: &Pair, folder: &Path, reader: &dyn Reader) -> Result<Vec<Finding>, String> {
    let finding = |file: &str, field: Option<String>, words: String| Finding {
        tool: pair.tool.clone(),
        reader: pair.reader.clone(),
        file: file.to_owned(),
        field,
        words,
    };
    let said = reader.read(folder)?;
    let mut findings = Vec::new();
    for command in &pair.commands {
        let files = files(folder, command)?;
        if files.is_empty() {
            let words = "the folder holds no answer to it".to_owned();
            findings.push(finding(command, None, words));
        }
        for file in files {
            match said.iter().find(|said| said.file == file) {
                None => {
                    let words = "the reader says nothing of it".to_owned();
                    findings.push(finding(&file, None, words));
                }
                Some(Said {
                    refused: Some(words),
                    ..
                }) => {
                    let field = field(&folder.join(&file), &file, words, reader)?;
                    findings.push(finding(&file, field, words.clone()));
                }
                Some(_) => {}
            }
        }
    }
    Ok(findings)
}

/// The files of `folder` that answer `command`, each within the folder, in
/// the order of their names; none where it holds no folder of the command.
fn files(folder: &Path, command: &str) -> Result<Vec<String>, String> {
    let of = folder.join(command);
    if !of.is_dir() {
        return Ok(Vec::new());
    }
    let unread = |error: std::io::Error| format!("{}: {error}", of.display());
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&of).map_err(unread)? {
        let name = entry.map_err(unread)?.file_name();
        let name = name.to_string_lossy();
        if name.ends_with(".json") {
            files.push(format!("{command}/{name}"));
        }
    }
    files.sort();
    Ok(files)
}

/// One step into a JSON value: a member by its name, or each item of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    Member(String),
    Items,
}

/// The field that `reader` stops at in the answer `path`, `file` in its
/// folder: the deepest whose removal alone makes the answer read, which
/// finds a field that the reader refuses, also where its words name none;
/// else the one that its `words` name, as serde names a field that lacks.
fn field(
    path: &Path,
    file: &str,
    words: &str,
    reader: &dyn Reader,
) -> Result<Option<String>, String> {
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let Ok(answer) = serde_json::from_str::<Value>(&text) else {
        return Ok(None);
    };
    let mut fields = Vec::new();
    fields_of(&answer, &mut Vec::new(), &mut fields);
    let unwritten = |error: std::io::Error| format!("a trial of {file}: {error}");
    let trials = tempfile::tempdir().map_err(unwritten)?;
    let (command, name) = file.split_once('/').unwrap_or(("", file));
    let trial = |number: usize| format!("{command}/{number}-{name}");
    std::fs::create_dir_all(trials.path().join(command)).map_err(unwritten)?;
    for (number, field) in fields.iter().enumerate() {
        let mut without = answer.clone();
        remove(&mut without, field);
        std::fs::write(trials.path().join(trial(number)), without.to_string())
            .map_err(unwritten)?;
    }
    let said = reader.read(trials.path())?;
    let reads: Vec<&Vec<Step>> = fields
        .iter()
        .enumerate()
        .filter(|(number, _)| {
            let file = trial(*number);
            said.iter()
                .any(|said| said.file == file && said.refused.is_none())
        })
        .map(|(_, field)| field)
        .collect();
    let deepest = reads.iter().filter(|field| {
        !reads
            .iter()
            .any(|other| other.len() > field.len() && other.starts_with(field))
    });
    let deepest: Vec<String> = deepest.map(|field| written(field)).collect();
    if deepest.is_empty() {
        Ok(named(words))
    } else {
        Ok(Some(deepest.join(", ")))
    }
}

/// Each field of `value`, at `at`, once, those of a list's items together.
fn fields_of(value: &Value, at: &mut Vec<Step>, into: &mut Vec<Vec<Step>>) {
    match value {
        Value::Object(members) => {
            for (name, member) in members {
                at.push(Step::Member(name.clone()));
                if !into.contains(at) {
                    into.push(at.clone());
                }
                fields_of(member, at, into);
                at.pop();
            }
        }
        Value::Array(items) => {
            at.push(Step::Items);
            for item in items {
                fields_of(item, at, into);
            }
            at.pop();
        }
        _ => {}
    }
}

/// Takes the field at `field` out of `value`, out of each item of a list.
fn remove(value: &mut Value, field: &[Step]) {
    match (field, value) {
        ([Step::Member(name)], Value::Object(members)) => {
            members.remove(name);
        }
        ([Step::Member(name), rest @ ..], Value::Object(members)) => {
            if let Some(member) = members.get_mut(name) {
                remove(member, rest);
            }
        }
        ([Step::Items, rest @ ..], Value::Array(items)) => {
            for item in items {
                remove(item, rest);
            }
        }
        _ => {}
    }
}

/// `field` as a person reads it, `sends[].notes[].note`.
fn written(field: &[Step]) -> String {
    let mut written = String::new();
    for step in field {
        match step {
            Step::Items => written.push_str("[]"),
            Step::Member(name) => {
                if !written.is_empty() {
                    written.push('.');
                }
                written.push_str(name);
            }
        }
    }
    written
}

/// The field that serde's words name, as "missing field `head`" does.
fn named(words: &str) -> Option<String> {
    let (_, from) = words.split_once("field `")?;
    let (name, _) = from.split_once('`')?;
    Some(name.to_owned())
}
