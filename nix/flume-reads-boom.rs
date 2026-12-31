//! The set's Flume's own reader of Boom's answers, over a folder of them:
//! Flume's claims profile, `flume::profiles::claims::boom`, given each file
//! in the place of a run of `boom`, with the exit that the file's name
//! gives. It is built inside Flume's crate at the set's tag
//! (nix/flume-programs.nix), so the reader is that Flume's and no copy, and
//! it runs neither `flume` nor `boom`.
//!
//! `flume-reads-boom <folder> <boom's version>` prints one line for each
//! file of `query/`, `sends/` and `wait/`, `{"file": …, "refused": …}`:
//! null where Flume reads the answer, or reads a refusal in Boom's words,
//! else Flume's words (crates/boomdrive-answers).

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use flume::profiles::claims::boom::{Boom, BoomCall, BoomRuns};
use flume_seams::{ClaimStore, OriginNamed, RoundRead, SendsRead};
use serde_json::{json, Value};

/// One answer of Boom's, given to each call.
#[derive(Debug)]
struct Printed {
    exit: i32,
    text: String,
    version: String,
}

impl BoomRuns for Printed {
    fn run(&self, _: &BoomCall<'_>) -> Result<(Option<i32>, String, String), String> {
        Ok((Some(self.exit), self.text.clone(), String::new()))
    }

    fn version(&self, _: &BoomCall<'_>) -> Option<String> {
        Some(self.version.clone())
    }
}

/// The exit in a file's name, `<state>.exit-<n>.json`, and 0 where it
/// names none.
fn exit_of(name: &str) -> Result<i32, String> {
    let state = name.trim_end_matches(".json");
    match state.rsplit_once(".exit-") {
        None => Ok(0),
        Some((_, exit)) => exit.parse().map_err(|_| format!("{name} names no exit")),
    }
}

/// What Flume's reader makes of `printed`, the answer to `command`: nothing
/// where it reads it, else its words.
fn read(command: &str, printed: Printed) -> Result<(), String> {
    let boom = Boom::new().with_runs(Arc::new(printed));
    match command {
        "query" => match boom.origin(".", "drive", "study") {
            OriginNamed::Named(_) => Ok(()),
            OriginNamed::Refused { reason } => Err(reason),
        },
        "sends" => match boom.sends("drive", 0) {
            SendsRead::Read { .. } => Ok(()),
            SendsRead::CouldNotRead { reason } => Err(reason),
        },
        _ => match boom.round("elaboration:shop/study", "drive") {
            RoundRead::CouldNotRead { reason } => Err(reason),
            _ => Ok(()),
        },
    }
}

/// Boom's reason in an answer that refuses or that did not run.
fn reason_of(text: &str) -> Option<String> {
    let answer: Value = serde_json::from_str(text).ok()?;
    ["refused", "not_run"]
        .iter()
        .find_map(|key| Some(answer.get(key)?.get("reason")?.as_str()?.to_owned()))
}

fn say(folder: &Path, version: &str) -> Result<(), String> {
    for command in ["query", "sends", "wait"] {
        let of = folder.join(command);
        if !of.is_dir() {
            continue;
        }
        let unread = |error: std::io::Error| format!("{}: {error}", of.display());
        for entry in std::fs::read_dir(&of).map_err(unread)? {
            let entry = entry.map_err(unread)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".json") {
                continue;
            }
            let text = std::fs::read_to_string(entry.path()).map_err(unread)?;
            let reason = reason_of(&text);
            let read = read(
                command,
                Printed {
                    exit: exit_of(&name)?,
                    text,
                    version: version.to_owned(),
                },
            );
            let refused = match (reason, read) {
                (None, Ok(())) => None,
                (None, Err(words)) => Some(words),
                (Some(reason), Err(words)) if words.contains(&reason) => None,
                (Some(_), Err(words)) => Some(format!("not in boom's words: {words}")),
                (Some(_), Ok(())) => Some("it reads the refusal as an answer".to_owned()),
            };
            let file = format!("{command}/{name}");
            println!("{}", json!({ "file": file, "refused": refused }));
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let said = match &args[..] {
        [folder, version] => say(Path::new(folder), version),
        _ => Err("takes a folder of boom's answers and boom's version".into()),
    };
    match said {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("flume-reads-boom: {why}");
            ExitCode::FAILURE
        }
    }
}
