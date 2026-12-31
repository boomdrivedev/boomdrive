//! The answers of the set's Boom: the folder `answers/` of its source, or,
//! at a version that keeps none, the same folder made here by the set's
//! Boom itself, which answers from the example ledgers that its source
//! publishes in `examples/`, written into a scratch store. No answer is
//! written by hand.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use rusqlite::Connection;
use serde_json::Value;
use tempfile::TempDir;

/// Boom's answers, in a scratch folder where they were made here.
pub struct Answers {
    folder: PathBuf,
    _scratch: Option<TempDir>,
}

impl Answers {
    pub fn folder(&self) -> &Path {
        &self.folder
    }
}

/// Each answer that a tool of the set reads: its command, its state, the
/// example whose store answers, `none` one of no example, and the call.
const CALLS: [(&str, &str, &str, &[&str]); 11] = [
    (
        "query",
        "a-repository",
        "claims",
        &["query", "--json", "--repository", "shop"],
    ),
    ("query", "refused", "claims", &["query", "--json"]),
    (
        "sends",
        "two-notes",
        "sends",
        &["sends", "--after", "0", "--json"],
    ),
    (
        "sends",
        "none",
        "sends",
        &["sends", "--after", "8", "--json"],
    ),
    (
        "sends",
        "refused",
        "sends",
        &["sends", "--after", "900", "--json"],
    ),
    (
        "wait",
        "accepted",
        "rounds",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "boom-end-to-end@b34689a95f6c",
        ],
    ),
    (
        "wait",
        "sent-back-with-notes",
        "rounds",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "boom-end-to-end@b93106b35811",
        ],
    ),
    (
        "wait",
        "sent-back-with-a-reason",
        "rounds",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "amounts-are-floats@179cd6126557",
        ],
    ),
    (
        "wait",
        "dropped",
        "rounds",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "money-has-currency@c9eb54c4520d",
        ],
    ),
    (
        "wait",
        "waiting",
        "claims",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "amounts-fit-in-128-bits@520fbe65609d",
        ],
    ),
    (
        "wait",
        "not-run",
        "none",
        &[
            "wait",
            "--origin",
            "elaboration:shop/study",
            "--timeout",
            "0s",
            "--json",
        ],
    ),
];

/// The answers of the Boom at `program`, whose source is `source`.
pub fn answers(program: &Path, source: &Path) -> Answers {
    let kept = source.join("answers");
    if kept.is_dir() {
        return Answers {
            folder: kept,
            _scratch: None,
        };
    }
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let boom = Boom {
        program,
        root: scratch.path(),
    };
    for example in ["claims", "rounds", "sends"] {
        boom.hold(example, &source.join(format!("examples/{example}.json")));
    }
    let folder = scratch.path().join("answers");
    for (command, state, drive, call) in CALLS {
        let (exit, printed) = boom.run(drive, call);
        let exit = match exit {
            0 => String::new(),
            exit => format!(".exit-{exit}"),
        };
        let of = folder.join(command);
        std::fs::create_dir_all(&of).expect("the command's folder");
        std::fs::write(of.join(format!("{state}{exit}.json")), printed).expect("the answer");
    }
    Answers {
        folder,
        _scratch: Some(scratch),
    }
}

/// Boom in a home of the test's own.
struct Boom<'a> {
    program: &'a Path,
    root: &'a Path,
}

impl Boom<'_> {
    /// Boom's exit and what it printed, asked `call` of the drive `drive`,
    /// with nothing of the test's own environment but its `PATH`.
    fn run(&self, drive: &str, call: &[&str]) -> (i32, Vec<u8>) {
        let home = self.root.join("home");
        std::fs::create_dir_all(&home).expect("the home");
        let output = Command::new(self.program)
            .arg("--store")
            .arg(self.root.join("boom"))
            .args(["--drive", drive])
            .args(call)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", &home)
            .env("TMPDIR", &home)
            .current_dir(&home)
            .stdin(Stdio::null())
            .output()
            .expect("the set's boom runs");
        let exit = output.status.code().expect("boom's exit");
        (exit, output.stdout)
    }

    /// Makes the store of the drive `drive` hold the events of the example
    /// `example`. Boom makes the event log's tables in an empty file; its
    /// tables of the empty log go, so that it makes them again from the
    /// events, and `boom verify` then holds the log to its tree.
    fn hold(&self, drive: &str, example: &Path) {
        let store = self.root.join(format!("boom/stores/boom_{drive}"));
        std::fs::create_dir_all(&store).expect("the store's folder");
        let log = store.join("eventlog.db");
        std::fs::write(&log, "").expect("an empty event log");
        self.run(drive, &["verify"]);

        let text = std::fs::read_to_string(example)
            .unwrap_or_else(|error| panic!("{}: {error}", example.display()));
        let example: Value = serde_json::from_str(&text).expect("the example's JSON");
        let log = Connection::open(&log).expect("the event log");
        for event in example["events"].as_array().expect("its events") {
            let number = |field: &str| event[field].as_i64().expect("a number");
            let words = |field: &str| event[field].as_str().expect("words");
            log.execute(
                "INSERT INTO eventlog (seqNumGlobal, seqNumClient, seqNumRebaseGeneration, \
                 parentSeqNumGlobal, parentSeqNumClient, parentSeqNumRebaseGeneration, name, \
                 argsJson, clientId, sessionId, schemaHash, syncMetadataJson) \
                 VALUES (?1, 0, 0, ?2, 0, 0, ?3, ?4, ?5, ?6, 0, 'null')",
                (
                    number("number"),
                    number("parent"),
                    words("name"),
                    event["args"].to_string(),
                    words("client"),
                    words("session"),
                ),
            )
            .expect("the event is written");
        }
        drop(log);
        for entry in std::fs::read_dir(&store).expect("the store's folder") {
            let entry = entry.expect("an entry");
            if entry.file_name().to_string_lossy().starts_with("state") {
                std::fs::remove_file(entry.path()).expect("the tables of the empty log");
            }
        }
        let (exit, _) = self.run(drive, &["verify"]);
        assert_eq!(exit, 0, "boom verify of the example {drive}");
    }
}
