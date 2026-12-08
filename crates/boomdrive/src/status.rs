//! The runner's status
//! (the-runner-names-each-view-it-leaves-and-boomdrive-status-lists-them):
//! each kept repository's view that the runner leaves away from origin's
//! default branch, in the configuration's order, with the commit it
//! stands at and how far behind origin it is as of the runner's last pass,
//! and each kept repository whose clone the last pass that tried it could
//! not make, with the words the pass named the failure with
//! (a-connected-host-clones-each-repository-registered-to-its-drives).
//! The runner keeps it at `<data>/status.json`, outside every clone,
//! written whole through a temporary file and a rename and only where it
//! differs. A pass reads it to name each view it leaves once, and
//! `boomdrive status` prints it, reading neither git nor the forge, taking
//! no lock and writing nothing.

use crate::config::{self, Env};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The runner's status: each view it leaves, and each repository whose
/// clone it could not make, each in the configuration's order of kept
/// repositories.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    /// Each view the runner leaves.
    pub left: Vec<Left>,
    /// Each kept repository whose clone the last pass that tried it could
    /// not make: left out of the file where there is none, and read as
    /// none where the file holds none, so a status written before reads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_cloned: Vec<NotCloned>,
}

/// A kept repository whose clone could not be made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotCloned {
    /// The repository's `<owner>/<name>`.
    pub address: String,
    /// The words the pass named the failure with, git's then the mint's
    /// where a mint was refused.
    pub why: String,
}

/// A view the runner leaves away from origin's default branch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Left {
    /// The repository's `<owner>/<name>`.
    pub address: String,
    /// The view's path.
    pub view: PathBuf,
    /// The whole commit of the view's HEAD.
    pub at: String,
    /// The count of commits `origin/<default>` reaches and the view's HEAD
    /// does not.
    pub behind: u64,
    /// origin's default branch.
    pub default: String,
}

/// The runner's status file in `data`, `<data>/status.json`.
pub fn file(data: &Path) -> PathBuf {
    data.join("status.json")
}

/// The runner's status in `data`, none where the file is missing, or why
/// it cannot be read or is not the runner's object.
pub fn read(data: &Path) -> Result<Option<Status>, String> {
    let text = match fs::read_to_string(file(data)) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| format!("it is not the runner's status: {error}"))
}

/// The bytes the runner writes of `status`: its object on one line, as
/// `serde_json` writes it, then a newline.
fn bytes(status: &Status) -> Vec<u8> {
    let mut text = serde_json::to_string(status).expect("a status is written as JSON");
    text.push('\n');
    text.into_bytes()
}

/// Writes `status` to the runner's status file in `data`, only where its
/// bytes differ from the file's: whole, to `status.json.partial` beside
/// it, synced, then renamed over it, so the file holds one status or the
/// one before. Or why it cannot be written.
pub fn write(data: &Path, status: &Status) -> Result<(), String> {
    let file = file(data);
    let wanted = bytes(status);
    if fs::read(&file).is_ok_and(|held| held == wanted) {
        return Ok(());
    }
    let partial = file.with_extension("json.partial");
    let written = || -> io::Result<()> {
        fs::create_dir_all(data)?;
        let mut out = File::create(&partial)?;
        out.write_all(&wanted)?;
        out.sync_all()?;
        fs::rename(&partial, &file)
    };
    written().map_err(|error| error.to_string())
}

/// The line naming the view `left`: `<address>: view left at <view>, at
/// <commit>, <n> commits behind origin/<default>`, the commit at seven
/// characters. The pass and `boomdrive status` both say it, so the two
/// never name a view differently.
pub fn line(left: &Left) -> String {
    format!(
        "{}: view left at {}, at {}, {} behind origin/{}",
        left.address,
        left.view.display(),
        &left.at[..left.at.len().min(7)],
        counted(left.behind, "commit"),
        left.default
    )
}

/// The line naming a repository whose clone could not be made,
/// `<address>: not cloned: <why>`: the words the pass said it with.
pub fn not_cloned_line(entry: &NotCloned) -> String {
    format!("{}: not cloned: {}", entry.address, entry.why)
}

/// What `boomdrive status` answers: its exit code, and the words of its
/// standard output and standard error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The exit code.
    pub code: u8,
    /// What standard output says.
    pub stdout: String,
    /// What standard error says.
    pub stderr: String,
}

/// What `boomdrive status` answers from the runner's status in `data`:
/// each view's [`line`], then each repository's [`not_cloned_line`], one
/// to a line, or, where `json`, the status on
/// one line as `serde_json` writes it, exit 0; and where the file is
/// missing, cannot be read or is not the runner's object, nothing on
/// standard output, the file and why on standard error, exit 1. It reads
/// the file alone.
pub fn answer(data: &Path, json: bool) -> Answer {
    let shown = file(data).display().to_string();
    let refused = |stderr: String| Answer {
        code: 1,
        stdout: String::new(),
        stderr,
    };
    match read(data) {
        Ok(Some(status)) => {
            let stdout = if json {
                let mut text = serde_json::to_string(&status).expect("a status is written as JSON");
                text.push('\n');
                text
            } else {
                let views = status.left.iter().map(line);
                let not_cloned = status.not_cloned.iter().map(not_cloned_line);
                views.chain(not_cloned).map(|line| line + "\n").collect()
            };
            Answer {
                code: 0,
                stdout,
                stderr: String::new(),
            }
        }
        Ok(None) => refused(format!(
            "boomdrive status: status missing at {shown}: the runner has made no pass with this \
             data directory\n"
        )),
        Err(why) => refused(format!(
            "boomdrive status: status not read at {shown}: {why}\n"
        )),
    }
}

/// `boomdrive status [--json]`: the runner's data directory found as
/// `boomdrive run` finds it, from the process's environment, and the
/// [`answer`] from its status printed. `HOME` unset is named on standard
/// error, exit 2. It takes no lock and writes nothing, so it answers
/// while the runner runs.
pub fn main(json: bool) -> ExitCode {
    let env = match Env::read(|name| std::env::var_os(name)) {
        Ok(env) => env,
        Err(why) => {
            eprintln!("boomdrive status: {why}");
            return ExitCode::from(2);
        }
    };
    let answer = answer(&config::data_dir(&env), json);
    // A reader gone from either stream leaves nothing to tell.
    let _ = io::stdout().lock().write_all(answer.stdout.as_bytes());
    let _ = io::stderr().lock().write_all(answer.stderr.as_bytes());
    ExitCode::from(answer.code)
}

/// `count` of `thing`, `1 <thing>` for one and `<count> <thing>s` for any
/// other.
pub(crate) fn counted(count: u64, thing: &str) -> String {
    match count {
        1 => format!("1 {thing}"),
        count => format!("{count} {thing}s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    /// The view of `agentplot/flume` left at a commit of `c1…`, `behind`
    /// commits behind `origin/main`.
    fn flume(behind: u64) -> Left {
        Left {
            address: "agentplot/flume".to_string(),
            view: PathBuf::from("/h/Code/agentplot/flume"),
            at: "c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1".to_string(),
            behind,
            default: "main".to_string(),
        }
    }

    /// A left view's line names its commit and how far behind origin it
    /// is: the commit at seven characters, and `1 commit` where the count
    /// is one.
    #[test]
    fn a_line_names_its_commit_and_count() {
        for (behind, count) in [(0, "0 commits"), (1, "1 commit"), (2, "2 commits")] {
            assert_eq!(
                line(&flume(behind)),
                format!(
                    "agentplot/flume: view left at /h/Code/agentplot/flume, at c1c1c1c, {count} \
                     behind origin/main"
                )
            );
        }
    }

    /// The runner writes its status whole, only where it differs: a second
    /// write of the same status leaves the file's modified time and bytes
    /// as they were, and no partial file.
    #[test]
    fn a_status_is_written_only_where_it_differs() {
        let data = tempfile::tempdir().expect("a data directory");
        let status = Status {
            left: vec![flume(1)],
            not_cloned: vec![],
        };
        write(data.path(), &status).expect("the status written");
        let file = file(data.path());
        let long_ago = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        File::options()
            .write(true)
            .open(&file)
            .expect("the status")
            .set_modified(long_ago)
            .expect("its modified time");
        let before = fs::read(&file).expect("the status");

        write(data.path(), &status).expect("the status written again");

        assert_eq!(fs::read(&file).expect("the status"), before);
        assert_eq!(
            fs::metadata(&file)
                .expect("the status")
                .modified()
                .expect("its modified time"),
            long_ago,
            "the status was written again"
        );
        assert_eq!(read(data.path()), Ok(Some(status)));
        let names: Vec<_> = fs::read_dir(data.path())
            .expect("the data directory")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(names, ["status.json"], "a partial file is left");
    }

    /// The table of cases of what `boomdrive status` answers from the
    /// status it reads, `tests/status-cases/`
    /// (wrong-input-is-one-table-of-cases-for-each-input,
    /// an-example-a-test-checks-is-a-file-of-its-own): each case's
    /// `status.json`, missing in one, in a data directory of its own, its
    /// `args`, and its `answer`, `exit <n>`, then `--- stdout` and standard
    /// output's words, then `--- stderr` and standard error's words, the
    /// data directory written `<data>`, compared byte for byte.
    #[test]
    fn status_cases() {
        let table = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/status-cases");
        let mut cases: Vec<PathBuf> = fs::read_dir(&table)
            .expect("the table of cases")
            .map(|entry| entry.expect("a case").path())
            .collect();
        cases.sort();
        let names: Vec<_> = cases
            .iter()
            .map(|case| case.file_name().expect("a case's name").to_owned())
            .collect();
        assert_eq!(
            names,
            [
                "no-status",
                "no-view-left",
                "not-json",
                "not-the-runners-form",
                "one-view-left",
                "one-view-left-as-json",
            ]
        );
        for case in cases {
            let data = tempfile::tempdir().expect("a data directory");
            let held = case.join("status.json");
            if held.exists() {
                fs::copy(&held, file(data.path())).expect("the case's status");
            }
            let args = fs::read_to_string(case.join("args")).expect("the case's args");
            let json = match args.split_whitespace().collect::<Vec<_>>()[..] {
                [] => false,
                ["--json"] => true,
                ref other => panic!("{}: args {other:?}", case.display()),
            };

            let answered = answer(data.path(), json);

            let shown = format!(
                "exit {}\n--- stdout\n{}--- stderr\n{}",
                answered.code, answered.stdout, answered.stderr
            )
            .replace(&data.path().display().to_string(), "<data>");
            assert_eq!(
                shown,
                fs::read_to_string(case.join("answer")).expect("the case's answer"),
                "{}",
                case.display()
            );
        }
    }
}
