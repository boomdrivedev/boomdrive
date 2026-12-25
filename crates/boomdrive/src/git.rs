//! Every git call the runner makes, by git's command line and never
//! through a library (flume-host-changes-a-clone-only-through-the-hosts-git).
//! Each runs at a bare repository or a folder, never asks anyone, and
//! holds no credential of its own on its command line. A failure is named
//! by the last line git wrote on standard error.
//!
//! A call to a remote is given a [`Credential`]: the host's own credential
//! helpers, as the host's git configuration names them; or, where the
//! configuration names the Boomdrive App, the App's token alone, every
//! helper of the host's emptied for that call and its one helper,
//! [`TOKEN_HELPER`], reading the token from that call's environment, so no
//! process listing shows it; or no credential, every helper of the host's
//! emptied.
//!
//! Each call runs through the runner's child call, weir-resident's, as
//! the leader of a process group of its own with its record in the data
//! directory's `children/`, under the runner's bound
//! (the-runners-processes-go-through-weir-residents-child-call). A call
//! that reaches a remote, a clone's fetch, is bounded: its child call's
//! limit is the git's, thirty seconds, at which it is stopped with
//! everything it started, failing with words that name its command, its
//! remote and the limit. It runs through the runner's halting call, so it
//! also ends at the runner's halt, which the runner's stop sets, as at its
//! limit, failing with words that say it was stopped as its caller asked;
//! one begun with the halt set runs no git. weir's crate `weir-bounded`
//! holds the limit and the words
//! (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds). Every
//! other call reaches no remote, takes no limit and runs to its end,
//! whatever the halt says.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::Path;
use std::process::{Command, ExitStatus, Output, Stdio};
use std::sync::Arc;
use std::time::Duration;

use weir_bounded::{Stopped, TRY_FOR};
use weir_resident::children::{Call, Run};

/// The least git the runner runs with: 2.48, the first whose fetch keeps
/// origin's HEAD current (`remote.origin.followRemoteHEAD`).
pub const LEAST: (u32, u32, u32) = (2, 48, 0);

/// The variables that would send a call somewhere other than where it
/// names, removed so each runs where its `--git-dir` or `-C` says.
const ELSEWHERE: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// The variable the call's own helper reads the App's token from, set in
/// that call's environment alone.
const TOKEN_VAR: &str = "BOOMDRIVE_FORGE_TOKEN";

/// The call's own credential helper, in git's shell form: it reads what git
/// sends to its end, answers a `get` with the App's token from the call's
/// environment, and answers nothing else, `store` and `erase` among them.
pub const TOKEN_HELPER: &str = "!f() { cat >/dev/null; test \"$1\" != get || printf \
     'username=x-access-token\\npassword=%s\\n' \"$BOOMDRIVE_FORGE_TOKEN\"; }; f";

/// What a call to a remote is given to answer git's ask for a credential.
/// Its `Debug` never shows a token.
#[derive(Clone, PartialEq, Eq)]
pub enum Credential {
    /// The host's own helpers, as the host's git configuration names
    /// them: no argument names a credential.
    Host,
    /// The Boomdrive App's token alone: `-c credential.helper=` empties
    /// every helper the host's configuration names, its URL-scoped ones
    /// among them, then `-c credential.helper=<TOKEN_HELPER>` reads the
    /// token from the call's environment.
    Token(String),
    /// No credential: `-c credential.helper=` alone, so git asks no helper
    /// and, never prompting, goes without one.
    Nothing,
}

impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Credential::Host => "Host",
            Credential::Token(_) => "Token(..)",
            Credential::Nothing => "Nothing",
        })
    }
}

/// Where a call runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At<'a> {
    /// A bare repository, by `--git-dir`.
    GitDir(&'a Path),
    /// A folder, by `-C`: a worktree, or where a repository is made.
    Dir(&'a Path),
}

impl At<'_> {
    /// Names where `command` runs.
    fn set(self, command: &mut Command) {
        match self {
            At::GitDir(dir) => command.arg("--git-dir").arg(dir),
            At::Dir(dir) => command.arg("-C").arg(dir),
        };
    }
}

/// Why a call failed: git's last line on standard error, or why git did
/// not run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words(pub String);

impl fmt::Display for Words {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// git as the runner runs it: the host's, under the caller's environment
/// overlay, which is empty on a host and holds the scratch git
/// configuration in a test, each call through the runner's child call,
/// its call to a remote stopped at its limit or at the runner's halt,
/// whichever comes first.
#[derive(Clone)]
pub struct Git {
    overlay: Vec<(OsString, OsString)>,
    /// How long one try of a call to a remote may take: [`TRY_FOR`], or a
    /// test's.
    try_for: Duration,
    /// The child call each call that reaches no remote runs through.
    run: Arc<dyn Run>,
    /// The child call a call to a remote runs through: the runner's
    /// halting call, which also ends it at the runner's halt, or `run`.
    remote: Arc<dyn Run>,
}

impl fmt::Debug for Git {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Git")
            .field("overlay", &self.overlay)
            .field("try_for", &self.try_for)
            .finish_non_exhaustive()
    }
}

impl Git {
    /// git with `overlay` added to its environment, each call through
    /// `run`, its call to a remote stopped at [`TRY_FOR`] and never
    /// halted.
    pub fn new(run: Arc<dyn Run>, overlay: Vec<(OsString, OsString)>) -> Git {
        Git {
            overlay,
            try_for: TRY_FOR,
            remote: run.clone(),
            run,
        }
    }

    /// This git, its call to a remote stopped at `limit`: a test's
    /// shorter limit, which no host sets. It keeps this git's calls.
    pub fn trying_for(self, limit: Duration) -> Git {
        Git {
            try_for: limit,
            ..self
        }
    }

    /// This git, its call to a remote run through `halting`: the runner's
    /// halting call, which also ends it at the runner's halt, which its
    /// stop sets. It keeps this git's limit.
    pub fn halted_by(self, halting: Arc<dyn Run>) -> Git {
        Git {
            remote: halting,
            ..self
        }
    }

    /// git's standard output from `args` at `at`, a call that reaches
    /// `remote` given `credential`, or its words where it failed. It runs
    /// in a process group of its own and is stopped at this git's limit
    /// or its halt, whichever comes first, with everything it started; a
    /// call stopped at its limit fails naming its command, `remote` and
    /// the limit, and one ended at the halt naming its command and
    /// `remote` as stopped as its caller asked, each after git's last line
    /// on standard error where git wrote one, and its standard output is
    /// not read. A call begun with the halt set runs no git and fails with
    /// the halted words alone.
    pub fn call_remote<I, S>(
        &self,
        at: At,
        remote: &str,
        args: I,
        credential: &Credential,
    ) -> Result<String, Words>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let args: Vec<OsString> = args
            .into_iter()
            .map(|arg| arg.as_ref().to_os_string())
            .collect();
        let call = match args.first() {
            Some(verb) => format!("git {}", verb.to_string_lossy()),
            None => "git".to_string(),
        };
        let command = self.remote_command(at, &args, credential);
        bounded(&*self.remote, command, &call, remote, self.try_for)
    }

    /// The call to a remote `args` at `at`, given `credential`, would
    /// make: its helpers set before the call names where it runs, and the
    /// App's token in its environment alone.
    fn remote_command<I, S>(&self, at: At, args: I, credential: &Credential) -> Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = self.bare_command();
        command.env_remove(TOKEN_VAR);
        match credential {
            Credential::Host => {}
            Credential::Token(token) => {
                command
                    .args(["-c", "credential.helper="])
                    .arg("-c")
                    .arg(format!("credential.helper={TOKEN_HELPER}"))
                    .env(TOKEN_VAR, token);
            }
            Credential::Nothing => {
                command.args(["-c", "credential.helper="]);
            }
        }
        at.set(&mut command);
        command.args(args);
        command
    }

    /// git's standard output from `args` at `at`, or its words where it
    /// failed.
    pub fn run<I, S>(&self, at: At, args: I) -> Result<String, Words>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        output(&*self.run, self.command(at, args))
    }

    /// git's standard output from `args` at `at`, given `input` on its
    /// standard input, or its words where it failed. The input is handed
    /// over from an unnamed temporary file, never a pipe, which a large one
    /// fills while git's own answer waits to be read.
    pub fn run_given<I, S>(
        &self,
        at: At,
        args: I,
        input: impl Into<Vec<u8>>,
    ) -> Result<String, Words>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let call = Call::new("git", self.command(at, args)).with_input(input);
        said(spawn(&*self.run, call)?)
    }

    /// git's standard output from `args` at `at`, the bytes as git wrote
    /// them, or its words where it failed.
    pub fn bytes<I, S>(&self, at: At, args: I) -> Result<Vec<u8>, Words>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let output = spawn(&*self.run, Call::new("git", self.command(at, args)))?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        Err(failure(&output))
    }

    /// git's standard output from `args` at `at` where git answers yes
    /// (exits 0), none where it answers no (exits 1), as `rev-parse
    /// --verify --quiet`, `symbolic-ref --quiet` and `config --get`
    /// answer; its words where it failed otherwise.
    pub fn ask<I, S>(&self, at: At, args: I) -> Result<Option<String>, Words>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        answer(&*self.run, self.command(at, args))
    }

    /// Refused where git cannot be run or is older than the least the
    /// runner runs with.
    pub fn check_version(&self) -> Result<(), String> {
        let mut command = self.bare_command();
        command.arg("--version");
        let said = output(&*self.run, command).map_err(|Words(words)| words)?;
        starts_with(&said)
    }

    /// The call `args` at `at` would make.
    fn command<I, S>(&self, at: At, args: I) -> Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = self.bare_command();
        at.set(&mut command);
        command.args(args);
        command
    }

    /// git, its environment set, at nowhere yet. The overlay goes first,
    /// so nothing in it can let git ask anyone.
    fn bare_command(&self) -> Command {
        let mut command = Command::new("git");
        for name in ELSEWHERE {
            command.env_remove(name);
        }
        command
            .envs(self.overlay.iter().map(|(name, value)| (name, value)))
            .env("GIT_TERMINAL_PROMPT", "0")
            .env_remove("GIT_ASKPASS")
            .env_remove("SSH_ASKPASS")
            .stdin(Stdio::null());
        command
    }
}

/// `command`'s standard output through `run`, or its words where it
/// failed.
fn output(run: &dyn Run, command: Command) -> Result<String, Words> {
    said(spawn(run, Call::new("git", command))?)
}

/// The standard output of a call that ended, or its words where it failed.
fn said(output: Output) -> Result<String, Words> {
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    Err(failure(&output))
}

/// `command`'s standard output through `run` where it exits 0, none where
/// it exits 1, or its words where it failed otherwise.
fn answer(run: &dyn Run, command: Command) -> Result<Option<String>, Words> {
    let output = spawn(run, Call::new("git", command))?;
    match output.status.code() {
        Some(0) => Ok(Some(String::from_utf8_lossy(&output.stdout).into_owned())),
        Some(1) => Ok(None),
        _ => Err(failure(&output)),
    }
}

/// `command`, the call `call` to `remote`, run through `run` to `limit`,
/// or to the runner's halt where `run` is the runner's halting call,
/// whichever comes first: its standard output where it ended by itself and
/// succeeded, its words otherwise, a call stopped at its limit naming
/// `call`, `remote` and `limit`, and one ended at the halt, or begun with
/// it set, `call` and `remote` as stopped as its caller asked, in
/// `weir-bounded`'s words.
fn bounded(
    run: &dyn Run,
    command: Command,
    call: &str,
    remote: &str,
    limit: Duration,
) -> Result<String, Words> {
    let ended = run
        .output(Call::new("git", command).with_limit(limit))
        .map_err(|error| Words(format!("git could not run: {error}")))?;
    let stopped = match ended.stopped {
        Some(Stopped::AtLimit) => Some(weir_bounded::stopped(call, remote, limit)),
        Some(Stopped::Halted) => Some(weir_bounded::halted(call, remote)),
        None => None,
    };
    if let Some(stopped) = stopped {
        let stderr = String::from_utf8_lossy(&ended.stderr);
        return Err(Words(match last_line(&stderr) {
            Some(line) => format!("{line}; {stopped}"),
            None => stopped,
        }));
    }
    let Some(status) = ended.status else {
        return Err(Words(format!(
            "git could not run: {call} with {remote} gave no exit"
        )));
    };
    said(output_of(status, ended.stdout, ended.stderr))
}

/// `call` run through `run` to its end, with no limit, or why it could not
/// run.
fn spawn(run: &dyn Run, call: Call) -> Result<Output, Words> {
    let ended = run
        .output(call)
        .map_err(|error| Words(format!("git could not run: {error}")))?;
    let status = ended
        .status
        .ok_or_else(|| Words("git could not run: it gave no exit".to_string()))?;
    Ok(output_of(status, ended.stdout, ended.stderr))
}

/// What a call printed and how it exited, as std's `Output` holds it.
fn output_of(status: ExitStatus, stdout: Vec<u8>, stderr: Vec<u8>) -> Output {
    Output {
        status,
        stdout,
        stderr,
    }
}

/// The words of a call that failed: its last line on standard error.
fn failure(output: &Output) -> Words {
    let stderr = String::from_utf8_lossy(&output.stderr);
    Words(match last_line(&stderr) {
        Some(line) => line.to_string(),
        None => format!("git failed ({}) and said nothing", output.status),
    })
}

/// The last line `text` holds that is not blank, trimmed.
fn last_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).rfind(|line| !line.is_empty())
}

/// The version `git --version` says, as `(major, minor, patch)`. Anything
/// after the number is set aside, so Apple's `git version 2.50.1 (Apple
/// Git-155)` reads as 2.50.1.
pub fn version(said: &str) -> Option<(u32, u32, u32)> {
    let number = said
        .trim()
        .strip_prefix("git version ")?
        .split_whitespace()
        .next()?;
    let mut parts = number.split('.').map(|part| {
        let digits = part
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(part.len());
        part[..digits].parse::<u32>().ok()
    });
    let major = parts.next()??;
    let minor = parts.next()??;
    let patch = parts.next().unwrap_or(Some(0))?;
    Some((major, minor, patch))
}

/// Refused, naming what git said and the least the runner runs with,
/// where `said` is no version or one older than [`LEAST`].
pub fn starts_with(said: &str) -> Result<(), String> {
    let (major, minor, _) = LEAST;
    let least = format!(
        "boomdrive runs with git {major}.{minor} or later, whose fetch keeps origin's HEAD current"
    );
    match version(said) {
        None => Err(format!(
            "git says {:?}, which names no version: {least}",
            said.trim()
        )),
        Some(found) if found < LEAST => {
            let (major, minor, patch) = found;
            Err(format!("git is {major}.{minor}.{patch}: {least}"))
        }
        Some(_) => Ok(()),
    }
}

/// Whether git would reach `url` by ssh: `ssh://` and its `git+ssh://`
/// spellings, or the scp form `git@github.com:owner/name.git`, a colon
/// before any slash. Any other scheme is not, a test's `file://` forge
/// among them.
pub fn is_ssh(url: &str) -> bool {
    if let Some((scheme, _)) = url.split_once("://") {
        return ["ssh", "git+ssh", "ssh+git"]
            .iter()
            .any(|ssh| scheme.eq_ignore_ascii_case(ssh));
    }
    match url.find(':') {
        Some(colon) => !url[..colon].contains('/'),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::children::{self, Halting, CHILDREN};
    use std::sync::Mutex;
    use weir_bounded::Halt;
    use weir_resident::children::{Direct, Ended};
    use weir_resident::kit::{self, Answer, Called, Scripted, Setup};

    /// A child call that keeps each call's limit and grace, then answers
    /// it as `scripted` does, starting no process.
    #[derive(Default)]
    struct Limits {
        scripted: Scripted,
        kept: Mutex<Vec<(Option<Duration>, Duration)>>,
    }

    impl Run for Limits {
        fn output(&self, call: Call) -> std::io::Result<Ended> {
            self.kept.lock().unwrap().push((call.limit(), call.grace()));
            self.scripted.output(call)
        }
    }

    /// git that starts no process, each call answered by the kit's
    /// scripted child call.
    fn scripted() -> Git {
        Git::new(Arc::new(Scripted::default()), Vec::new())
    }

    /// The child call of a process with no runtime, on a scratch state
    /// folder, as a test with no runtime gives a tool's `Cli`.
    fn direct() -> (tempfile::TempDir, Direct) {
        let dir = tempfile::tempdir().expect("a scratch folder");
        let direct = Direct::new(dir.path()).expect("the child call");
        (dir, direct)
    }

    /// A built command's environment, by name: `None` where it is removed.
    fn environment(command: &Command) -> Vec<(String, Option<String>)> {
        command
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|value| value.to_string_lossy().into_owned()),
                )
            })
            .collect()
    }

    fn set(command: &Command, name: &str) -> Option<Option<String>> {
        environment(command)
            .into_iter()
            .find(|(set, _)| set == name)
            .map(|(_, value)| value)
    }

    #[test]
    fn git_asks_no_one() {
        let git = Git::new(
            Arc::new(Scripted::default()),
            vec![
                ("GIT_CONFIG_GLOBAL".into(), "/s/gitconfig".into()),
                ("GIT_ASKPASS".into(), "/bin/ask".into()),
                ("GIT_TERMINAL_PROMPT".into(), "1".into()),
            ],
        );
        let command = git.command(At::GitDir(Path::new("/d/r.git")), ["fetch", "--prune"]);
        assert_eq!(set(&command, "GIT_TERMINAL_PROMPT"), Some(Some("0".into())));
        assert_eq!(set(&command, "GIT_ASKPASS"), Some(None));
        assert_eq!(set(&command, "SSH_ASKPASS"), Some(None));
        assert_eq!(
            set(&command, "GIT_CONFIG_GLOBAL"),
            Some(Some("/s/gitconfig".into()))
        );
        let remote = git.remote_command(
            At::GitDir(Path::new("/d/r.git")),
            ["fetch", "--prune"],
            &Credential::Host,
        );
        assert_eq!(
            remote.get_args().collect::<Vec<_>>(),
            ["--git-dir", "/d/r.git", "fetch", "--prune"]
        );
        assert_eq!(set(&remote, "GIT_TERMINAL_PROMPT"), Some(Some("0".into())));
        assert_eq!(set(&remote, TOKEN_VAR), Some(None));
        for arg in command.get_args().chain(remote.get_args()) {
            assert!(
                !arg.to_string_lossy().contains("credential"),
                "an argument names a credential: {arg:?}"
            );
        }
    }

    /// A scratch folder and a global git configuration whose helpers, one
    /// for every URL and one for GitHub's, answer with the password
    /// `host`, and git under it, reading no system configuration.
    fn with_a_host_helper() -> (tempfile::TempDir, Git) {
        let dir = tempfile::tempdir().expect("a scratch folder");
        let gitconfig = dir.path().join("gitconfig");
        std::fs::write(
            &gitconfig,
            "[credential]\n\
             \thelper = \"!f() { cat >/dev/null; echo username=host; echo password=host; }; f\"\n\
             [credential \"https://github.com\"]\n\
             \thelper = \"!f() { cat >/dev/null; echo username=host; echo password=host; }; f\"\n",
        )
        .expect("the scratch git configuration");
        let git = Git::new(
            Arc::new(Scripted::default()),
            vec![
                ("GIT_CONFIG_GLOBAL".into(), gitconfig.into()),
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                ("HOME".into(), dir.path().into()),
            ],
        );
        (dir, git)
    }

    /// `git credential fill` for `https://github.com/agentplot/flume.git`,
    /// run through the call's own command given `credential`: its exit,
    /// its standard output and the command's arguments.
    fn fill(git: &Git, dir: &Path, credential: &Credential) -> (bool, String, Vec<String>) {
        let mut command = git.remote_command(At::Dir(dir), ["credential", "fill"], credential);
        let args = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("git run");
        std::io::Write::write_all(
            child.stdin.as_mut().expect("its standard input"),
            b"protocol=https\nhost=github.com\npath=agentplot/flume.git\n\n",
        )
        .expect("the request written");
        let output = child.wait_with_output().expect("git's answer");
        (
            output.status.success(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            args,
        )
    }

    /// Git is given the App's token alone: no helper of the host's
    /// answers, and no argument holds the token.
    #[test]
    fn a_call_given_a_token_gives_git_that_token_alone() {
        let (dir, git) = with_a_host_helper();
        let (_, by_host, _) = fill(&git, dir.path(), &Credential::Host);
        assert!(by_host.contains("password=host\n"), "{by_host}");

        let token = "ghs_n0t4r34lt0k3n";
        let (filled, given, args) = fill(&git, dir.path(), &Credential::Token(token.into()));
        assert!(filled, "{given}");
        assert!(given.contains("username=x-access-token\n"), "{given}");
        assert!(given.contains(&format!("password={token}\n")), "{given}");
        assert!(!given.contains("host\n"), "{given}");
        for arg in &args {
            assert!(!arg.contains(token), "an argument holds the token: {arg}");
        }
    }

    /// Git is given no credential: every helper of the host's is emptied.
    #[test]
    fn a_call_given_nothing_gives_git_no_credential() {
        let (dir, git) = with_a_host_helper();
        let (filled, given, args) = fill(&git, dir.path(), &Credential::Nothing);
        assert!(!filled, "{given}");
        assert!(!given.contains("password="), "{given}");
        assert_eq!(&args[..2], ["-c", "credential.helper="]);
    }

    #[test]
    fn a_credentials_debug_holds_no_token() {
        let shown = format!(
            "{:?} {:?} {:?}",
            Credential::Token("ghs_n0t4r34lt0k3n".into()),
            Credential::Host,
            Credential::Nothing
        );
        assert_eq!(shown, "Token(..) Host Nothing");
    }

    #[test]
    fn a_call_runs_where_it_names() {
        let git = scripted();
        let bare = git.command(At::GitDir(Path::new("/d/r.git")), ["fetch"]);
        assert_eq!(
            bare.get_args().collect::<Vec<_>>(),
            ["--git-dir", "/d/r.git", "fetch"]
        );
        let folder = git.command(At::Dir(Path::new("/v/o/r")), ["status"]);
        assert_eq!(
            folder.get_args().collect::<Vec<_>>(),
            ["-C", "/v/o/r", "status"]
        );
        for name in ELSEWHERE {
            assert_eq!(set(&folder, name), Some(None), "{name} is not removed");
        }
    }

    /// A command that writes `stderr` and exits with `status`, standing
    /// in for git.
    fn saying(stderr: &str, status: u8) -> Command {
        let mut command = Command::new("sh");
        command.args([
            "-c",
            &format!("printf '%b' '{stderr}' >&2; echo out; exit {status}"),
        ]);
        command
    }

    #[test]
    fn a_failure_is_named_by_gits_last_line() {
        let (_dir, direct) = direct();
        assert_eq!(
            output(&direct, saying("hint: one\\nfatal: the last\\n\\n", 128)),
            Err(Words("fatal: the last".into()))
        );
        assert_eq!(
            output(&direct, saying("warning: kept\\n", 0)),
            Ok("out\n".into())
        );
        let silent = output(&direct, saying("", 1)).unwrap_err();
        assert!(silent.0.ends_with("and said nothing"), "{silent}");
    }

    /// The limit is thirty seconds: a git tries a call to a remote for the
    /// family's limit, and a test's for its own.
    #[test]
    fn a_git_tries_for_the_familys_limit() {
        assert_eq!(scripted().try_for, TRY_FOR);
        let short = Duration::from_millis(300);
        assert_eq!(scripted().trying_for(short).try_for, short);
    }

    /// A local call goes through the child call: each of `run`,
    /// `run_given`, `bytes`, `ask` and `check_version` runs `git` as the
    /// child call's child `git`, with its arguments, its input where it is
    /// given one, and with no limit.
    #[test]
    fn a_local_call_goes_through_the_child_call() {
        let limits = Arc::new(Limits::default());
        let scripted = limits.scripted.clone();
        let dir = Path::new("/d/r.git");
        let at = |verb: &str| -> Vec<String> {
            vec!["--git-dir".into(), dir.display().to_string(), verb.into()]
        };
        scripted.script(
            "git",
            &["--git-dir", "/d/r.git", "status"],
            Answer::code(0).stdout("clean\n"),
        );
        scripted.script(
            "git",
            &["--git-dir", "/d/r.git", "rev-list"],
            Answer::code(0).stdout("c1\n"),
        );
        scripted.script(
            "git",
            &["--git-dir", "/d/r.git", "cat-file"],
            Answer::code(0).stdout("bytes"),
        );
        scripted.script("git", &["--git-dir", "/d/r.git", "config"], Answer::code(1));
        scripted.script(
            "git",
            &["--version"],
            Answer::code(0).stdout("git version 2.50.1\n"),
        );
        let git = Git::new(limits.clone(), Vec::new());
        assert_eq!(git.run(At::GitDir(dir), ["status"]), Ok("clean\n".into()));
        assert_eq!(
            git.run_given(At::GitDir(dir), ["rev-list"], "c1\n"),
            Ok("c1\n".into())
        );
        assert_eq!(
            git.bytes(At::GitDir(dir), ["cat-file"]),
            Ok(b"bytes".to_vec())
        );
        assert_eq!(git.ask(At::GitDir(dir), ["config"]), Ok(None));
        assert_eq!(git.check_version(), Ok(()));
        let called = |arguments: Vec<String>| Called {
            what: "git".to_string(),
            program: "git".to_string(),
            arguments,
            input: None,
        };
        assert_eq!(
            scripted.calls(),
            [
                called(at("status")),
                Called {
                    input: Some(b"c1\n".to_vec()),
                    ..called(at("rev-list"))
                },
                called(at("cat-file")),
                called(at("config")),
                called(vec!["--version".into()]),
            ]
        );
        let kept = limits.kept.lock().unwrap().clone();
        assert_eq!(kept.len(), 5);
        assert!(kept.iter().all(|(limit, _)| limit.is_none()), "{kept:?}");
    }

    /// The limit is thirty seconds: a call to a remote runs through the
    /// halting call that `halted_by` gives, its child call's limit thirty
    /// seconds and its grace two, or the limit `trying_for` gives; a call
    /// that reaches no remote runs through the plain call with no limit.
    #[test]
    fn a_call_to_a_remote_takes_the_familys_limit() {
        let (local, remote) = (Arc::new(Limits::default()), Arc::new(Limits::default()));
        for limits in [&local, &remote] {
            limits.scripted.script(
                "git",
                &["--git-dir", "/d/r.git", "fetch", "--prune"],
                Answer::code(0),
            );
        }
        let git = Git::new(local.clone(), Vec::new()).halted_by(remote.clone());
        let at = At::GitDir(Path::new("/d/r.git"));
        let fetch = ["fetch", "--prune"];
        assert_eq!(
            git.call_remote(at, "origin", fetch, &Credential::Host),
            Ok(String::new())
        );
        assert_eq!(git.run(at, fetch), Ok(String::new()));
        let short = Duration::from_millis(300);
        let trying = git.trying_for(short);
        assert_eq!(
            trying.call_remote(at, "origin", fetch, &Credential::Host),
            Ok(String::new())
        );
        assert_eq!(
            *remote.kept.lock().unwrap(),
            [
                (Some(Duration::from_secs(30)), Duration::from_secs(2)),
                (Some(short), Duration::from_secs(2)),
            ]
        );
        assert_eq!(
            *local.kept.lock().unwrap(),
            [(None, Duration::from_secs(2))]
        );
    }

    /// The call `git -C <dir> -c alias.hold=<script> hold`, through `git`,
    /// whose alias runs `script` in `sh`.
    fn alias(git: &Git, dir: &Path, script: &str) -> Result<String, Words> {
        git.run(
            At::Dir(dir),
            [
                "-c".to_string(),
                format!("alias.hold=!{script}"),
                "hold".to_string(),
            ],
        )
    }

    /// git under a scratch home, reading no configuration of the host's,
    /// each call through `run`.
    fn scratch_git(run: Arc<dyn Run>, home: &Path) -> Git {
        Git::new(
            run,
            vec![
                ("HOME".into(), home.into()),
                ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ],
        )
    }

    /// Pauses between two looks, on the blocking pool, so that the kit's
    /// runtime runs on.
    async fn pause() {
        tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(10)))
            .await
            .expect("the pause");
    }

    /// A git call runs in a group of its own with its record: a call
    /// through the runner's children, whose program holds until the test
    /// lets it go, is the leader of a process group of its own, its record
    /// `children/<pid>` names the runner's pid and the word `git`, and once
    /// the call has ended the record is gone.
    #[test]
    fn a_git_call_runs_in_a_group_of_its_own_with_its_record() {
        kit::run(Setup::default(), |kit| async move {
            let children = children::own(kit.state(), kit.tasks(), CHILDREN)
                .await
                .expect("the runner's children");
            let (held, go) = (kit.state().join("held"), kit.state().join("go"));
            let git = scratch_git(Arc::new(children.clone()), kit.state());
            let script = format!(
                "touch '{}'; while [ ! -e '{}' ]; do sleep 0.02; done",
                held.display(),
                go.display()
            );
            let (dir, tasks) = (kit.state().to_path_buf(), kit.tasks().clone());
            let calling =
                tokio::spawn(async move { tasks.core(move || alias(&git, &dir, &script)).await });
            while !held.exists() {
                pause().await;
            }
            let records: Vec<_> = std::fs::read_dir(children.folder())
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .collect();
            let [record] = &records[..] else {
                panic!("the records: {records:?}");
            };
            let pid: libc::pid_t = record
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.parse().ok())
                .expect("a record named by its pid");
            // SAFETY: getpgid(2) and getpgrp(2) take plain integers and read
            // nothing of ours.
            let (group, own) = unsafe { (libc::getpgid(pid), libc::getpgrp()) };
            assert_eq!(group, pid, "git leads no group of its own");
            assert_ne!(group, own, "git is in the runner's own group");
            let read = weir_resident::children::record::read(record).expect("the record reads");
            assert_eq!(read.what, "git");
            assert_eq!(read.owner.pid, std::process::id());
            std::fs::write(&go, "").unwrap();
            assert_eq!(calling.await.unwrap(), Ok(String::new()));
            assert!(!record.exists(), "the record is left");
        });
    }

    /// A child whose record cannot be written: with `children/` that cannot
    /// be written, a git call runs no git, and fails with words that name
    /// the folder.
    #[test]
    fn a_git_call_whose_record_cannot_be_written_runs_no_git() {
        use std::os::unix::fs::PermissionsExt;
        kit::run(Setup::default(), |kit| async move {
            let children = children::own(kit.state(), kit.tasks(), CHILDREN)
                .await
                .expect("the runner's children");
            let folder = children.folder().to_path_buf();
            let ran = kit.state().join("ran");
            let git = scratch_git(Arc::new(children), kit.state());
            let script = format!("touch '{}'", ran.display());
            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).unwrap();
            let (dir, tasks) = (kit.state().to_path_buf(), kit.tasks().clone());
            let called = tasks.core(move || alias(&git, &dir, &script)).await;
            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
            let Err(Words(words)) = called else {
                panic!("git ran with no record: {called:?}");
            };
            assert!(words.contains(&folder.display().to_string()), "{words}");
            assert!(!ran.exists(), "git ran");
        });
    }

    /// A command that writes `stderr` and then never ends, standing in
    /// for git whose remote never answers.
    fn hanging(stderr: &str) -> Command {
        let mut command = Command::new("sh");
        command
            .args(["-c", &format!("printf '%b' '{stderr}' >&2; sleep 60")])
            .stdin(Stdio::null());
        command
    }

    /// A call to a remote stopped at its limit fails naming its command,
    /// its remote and the limit, after git's last line where git wrote one;
    /// one that ends by itself is read as `run`'s is. Each runs in the
    /// kit, through the child call of a process with no runtime, whose
    /// limit is on the system's clock.
    #[test]
    fn a_call_to_a_remote_stopped_at_its_limit() {
        kit::run(Setup::default(), |kit| async move {
            let state = kit.state().to_path_buf();
            kit.tasks()
                .core(move || {
                    let direct = Direct::new(&state).expect("the child call");
                    let limit = Duration::from_millis(300);
                    let ample = Duration::from_secs(10);
                    let stopped = "git fetch with origin was still going after 300ms, the most \
                                   a try may take, and was stopped";
                    assert_eq!(
                        bounded(
                            &direct,
                            hanging("fatal: half\\n"),
                            "git fetch",
                            "origin",
                            limit
                        ),
                        Err(Words(format!("fatal: half; {stopped}")))
                    );
                    assert_eq!(
                        bounded(&direct, hanging(""), "git fetch", "origin", limit),
                        Err(Words(stopped.to_string()))
                    );
                    assert_eq!(
                        bounded(
                            &direct,
                            saying("warning: kept\\n", 0),
                            "git fetch",
                            "origin",
                            ample
                        ),
                        Ok("out\n".into())
                    );
                    assert_eq!(
                        bounded(
                            &direct,
                            saying("fatal: refused\\n", 128),
                            "git fetch",
                            "origin",
                            ample
                        ),
                        Err(Words("fatal: refused".into()))
                    );
                })
                .await;
        });
    }

    /// A fetch in flight at the stop, and a halted fetch's words: a call to
    /// a remote through the runner's halting call, whose halt is set while
    /// it runs, ends well before its limit, failing with the halted words
    /// after git's last line.
    #[test]
    fn a_call_to_a_remote_halted() {
        kit::run(Setup::default(), |kit| async move {
            let children = children::own(kit.state(), kit.tasks(), CHILDREN)
                .await
                .expect("the runner's children");
            let halt = Halt::default();
            let halting = Halting::new(
                children.clone(),
                kit.tasks().clone(),
                tokio::runtime::Handle::current(),
                halt.clone(),
            );
            let tasks = kit.tasks().clone();
            let calling = tokio::spawn(async move {
                tasks
                    .core(move || {
                        bounded(
                            &halting,
                            hanging("fatal: half\\n"),
                            "git fetch",
                            "origin",
                            Duration::from_secs(60),
                        )
                    })
                    .await
            });
            while std::fs::read_dir(children.folder())
                .unwrap()
                .next()
                .is_none()
            {
                pause().await;
            }
            tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(200)))
                .await
                .unwrap();
            halt.halt();
            assert_eq!(
                calling.await.unwrap(),
                Err(Words(
                    "fatal: half; git fetch with origin was stopped as its caller asked".into()
                ))
            );
        });
    }

    /// A fetch begun after the stop says so alone: a call begun with the
    /// runner's halt set runs no git and fails at once with the halted
    /// words alone.
    #[test]
    fn a_call_to_a_remote_begun_after_its_halt() {
        kit::run(Setup::default(), |kit| async move {
            let children = children::own(kit.state(), kit.tasks(), CHILDREN)
                .await
                .expect("the runner's children");
            let halt = Halt::default();
            halt.halt();
            let halting = Halting::new(
                children,
                kit.tasks().clone(),
                tokio::runtime::Handle::current(),
                halt,
            );
            let ended = kit
                .tasks()
                .core(move || {
                    bounded(
                        &halting,
                        hanging("fatal: half\\n"),
                        "git fetch",
                        "origin",
                        Duration::from_secs(60),
                    )
                })
                .await;
            assert_eq!(
                ended,
                Err(Words(
                    "git fetch with origin was stopped as its caller asked".into()
                ))
            );
        });
    }

    #[test]
    fn an_answer_is_yes_no_or_a_failure() {
        let (_dir, direct) = direct();
        assert_eq!(answer(&direct, saying("", 0)), Ok(Some("out\n".into())));
        assert_eq!(answer(&direct, saying("", 1)), Ok(None));
        assert_eq!(
            answer(&direct, saying("fatal: not a git repository\\n", 128)),
            Err(Words("fatal: not a git repository".into()))
        );
    }

    #[test]
    fn an_old_git() {
        assert_eq!(
            starts_with("git version 2.47.1\n"),
            Err("git is 2.47.1: boomdrive runs with git 2.48 or later, \
                 whose fetch keeps origin's HEAD current"
                .to_string())
        );
    }

    #[test]
    fn versions_taken() {
        assert_eq!(starts_with("git version 2.48.0\n"), Ok(()));
        assert_eq!(starts_with("git version 2.50.1 (Apple Git-155)\n"), Ok(()));
        assert_eq!(
            version("git version 2.50.1 (Apple Git-155)"),
            Some((2, 50, 1))
        );
        assert_eq!(starts_with("git version 3.0.0\n"), Ok(()));
    }

    #[test]
    fn junk_is_no_version() {
        for said in [
            "",
            "junk",
            "git version",
            "git version x.y.z",
            "git version 2",
        ] {
            assert_eq!(version(said), None, "{said:?} read as a version");
            assert!(starts_with(said).is_err(), "{said:?} taken");
        }
    }

    #[test]
    fn ssh_urls() {
        for url in [
            "git@github.com:a/b.git",
            "ssh://git@github.com/a/b.git",
            "git+ssh://git@github.com/a/b.git",
            "github.com:a/b.git",
        ] {
            assert!(is_ssh(url), "{url} is not ssh");
        }
        for url in [
            "https://github.com/a/b.git",
            "file:///tmp/forge/a/b.git",
            "/tmp/forge/a/b.git",
        ] {
            assert!(!is_ssh(url), "{url} is ssh");
        }
    }
}
