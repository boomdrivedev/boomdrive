//! The calls of git and recfix that the code under test starts, whichever
//! crate starts them: a `git` and a `recfix` first on the test's `PATH`
//! write their arguments to a log, then run the real one. Each test runs
//! in a process of its own under nextest, so the `PATH` is that test's
//! alone.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// The log of each `git` and `recfix` started since [`Calls::counted`].
pub struct Calls {
    dir: TempDir,
}

impl Calls {
    /// Counts each `git` and `recfix` this process and its children start
    /// from now on by their names on the `PATH`. A test asks once.
    pub fn counted() -> Calls {
        let dir = tempfile::Builder::new()
            .prefix("boomdrive-calls-")
            .tempdir()
            .expect("a folder for the counted programs");
        let calls = Calls { dir };
        let path = std::env::var_os("PATH").expect("a PATH");
        for name in ["git", "recfix"] {
            let real = std::env::split_paths(&path)
                .map(|folder| folder.join(name))
                .find(|program| program.is_file())
                .unwrap_or_else(|| panic!("no {name} on the PATH"));
            let program = calls.folder().join(name);
            // One `printf` of one line, so two calls at once write a line
            // each.
            let text = format!(
                "#!/bin/sh\nprintf '%s\\n' \"{name} $*\" >> '{}'\nexec '{}' \"$@\"\n",
                calls.log().display(),
                real.display()
            );
            std::fs::write(&program, text).expect("the counted program");
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
                .expect("it runs");
        }
        let folders = std::iter::once(calls.folder().to_path_buf());
        let counted = std::env::join_paths(folders.chain(std::env::split_paths(&path)));
        std::env::set_var("PATH", counted.expect("a PATH"));
        calls
    }

    fn folder(&self) -> &Path {
        self.dir.path()
    }

    fn log(&self) -> PathBuf {
        self.folder().join("log")
    }

    /// Each call since the last read, in order, by its verb: `git fetch`,
    /// or `recfix`, which has none.
    pub fn read(&self) -> Vec<String> {
        let log = std::fs::read_to_string(self.log()).unwrap_or_default();
        std::fs::write(self.log(), "").expect("the log emptied");
        log.lines().map(verb).collect()
    }
}

/// How many of `calls` are `verb`.
pub fn count(calls: &[String], verb: &str) -> usize {
    calls.iter().filter(|call| *call == verb).count()
}

/// A logged call's program and verb: git's first argument after the folder
/// that `--git-dir` names.
fn verb(line: &str) -> String {
    let mut words = line.split(' ');
    let program = words.next().unwrap_or_default();
    if program != "git" {
        return program.to_string();
    }
    let verb = match words.next() {
        Some("--git-dir") => words.nth(1),
        other => other,
    };
    format!("git {}", verb.unwrap_or_default())
}
