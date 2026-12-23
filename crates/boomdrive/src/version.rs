//! What the runner says of itself: the revision its binary was built
//! from and the build that made it, in place of any version
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
//! `timbers-binary-names-its-revision-and-its-build`). `build.rs` gives
//! both. This file is boomdrivedev/flume's `crates/flume/src/version.rs`
//! at `b3eee8ab`, named for boomdrive.

/// The revision this binary was built from: the build's
/// `BOOMDRIVE_REVISION` where it was given one, else the commit its
/// checkout was at, else `unknown`. A host holding two builds tells them
/// apart by it.
pub const REVISION: &str = env!("BOOMDRIVE_REVISION");

/// The build that made these bytes: the compiler's `rustc -V` and the
/// target.
pub const BUILD: &str = env!("BOOMDRIVE_BUILD");

/// What `boomdrive --version` prints after the name: the revision the
/// binary was built from and the build that made it, and no version.
pub const LINE: &str = concat!(
    "revision ",
    env!("BOOMDRIVE_REVISION"),
    ", built by ",
    env!("BOOMDRIVE_BUILD")
);

/// The build script's reading of a checkout's revision, which the tests
/// run: included at the file's level, as a `#[path]` inside `tests`
/// resolves under `src/version/`.
#[cfg(test)]
#[path = "../build/revision.rs"]
mod build_revision;

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::build_revision as revision;

    /// git with none of the user's configuration and no credential, which
    /// finds no repository above the test's scratch folder.
    fn git() -> Command {
        let mut command = Command::new("git");
        for name in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
            "GIT_OBJECT_DIRECTORY",
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            "GIT_ASKPASS",
            "SSH_ASKPASS",
        ] {
            command.env_remove(name);
        }
        command
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
            .args(["-c", "credential.helper="]);
        command
    }

    /// A scratch folder of its own for `test`, under the system's
    /// temporary folder, which no checkout holds.
    fn scratch(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bv-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the test's scratch");
        std::fs::canonicalize(&dir).expect("the scratch's path")
    }

    /// git run in `dir` by the tests' own user, giving what it prints.
    fn git_in(dir: &Path, args: &[&str]) -> String {
        let out = git()
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=boomdrive tests"])
            .args(["-c", "user.email=tests@boomdrive.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A commit on `dir`'s checkout, and its id.
    fn commit(dir: &Path, message: &str) -> String {
        git_in(dir, &["commit", "-q", "--allow-empty", "-m", message]);
        git_in(dir, &["rev-parse", "HEAD"])
    }

    /// A build names the revision it is given, else its checkout's commit,
    /// else `unknown`.
    #[test]
    fn a_revision_is_given_or_the_checkouts_or_unknown() {
        let dir = scratch("given");
        let checkout_dir = dir.join("checkout");
        std::fs::create_dir_all(&checkout_dir).unwrap();
        git_in(&checkout_dir, &["init", "-q", "-b", "main"]);
        let c = commit(&checkout_dir, "C");
        assert_eq!(c.len(), 40, "a commit: {c}");
        let d = "0123456789abcdef0123456789abcdef01234567";

        assert_eq!(revision::chosen(None, git, &checkout_dir), c);
        assert_eq!(revision::chosen(Some(d), git, &checkout_dir), d);
        assert_eq!(revision::chosen(Some(""), git, &checkout_dir), c);

        let outside = dir.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        assert_eq!(revision::chosen(None, git, &outside), "unknown");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A build watches HEAD's file and the branch's, so a commit on the
    /// branch or a checkout of another builds the line again; on a
    /// detached HEAD it watches HEAD's file alone.
    #[test]
    fn a_commit_or_a_checkout_builds_the_line_again() {
        let dir = scratch("watched");
        git_in(&dir, &["init", "-q", "-b", "main"]);
        let c = commit(&dir, "C");
        let d = commit(&dir, "D");
        assert_ne!(c, d);
        assert_eq!(revision::head(git, &dir), Some(d));

        let git_dir = dir.join(".git");
        assert_eq!(
            revision::watched(git, &dir),
            vec![git_dir.join("HEAD"), git_dir.join("refs/heads/main")]
        );

        git_in(&dir, &["checkout", "-q", "--detach", &c]);
        assert_eq!(revision::head(git, &dir), Some(c));
        assert_eq!(revision::watched(git, &dir), vec![git_dir.join("HEAD")]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
