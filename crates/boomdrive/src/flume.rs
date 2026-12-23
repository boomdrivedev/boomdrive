//! Flume's command line, the one way the runner reaches Flume. Every call
//! puts `--json` first and runs with `FLUME_RECIPIENT` unset, so a place's
//! recipients are only those its launch names, and none passes `--force`
//! but a drop asked again after Flume refused it as its agent not quiet. A
//! launch that names recipients names the runner one more, [`RECIPIENT`],
//! and one that names none, of a control plane read through the runner,
//! names the runner alone, so Flume owes it each end of the place, holding
//! the place's record past its tidy, until the runner confirms each by
//! `flume confirm` once its control plane has taken it. A fix Flume makes
//! of such a place takes its recipients, the runner's among them, and the
//! runner, carrying no launch of the fix, may confirm its ends at once.
//! Flume keeps the runner's position in the host's feed, and a confirm of
//! a key delivers each earlier end owed to the runner, so the runner
//! confirms in the feed's order only
//! (the-runner-confirms-as-boomdrive-in-feed-order-only). A launch passes
//! its kind to `--kind` as the control plane gave it and never `--kinds`,
//! since where a host's kinds come from is its Flume configuration's, and
//! every other flag only where the launch gives it. Each answer is read by
//! Flume's exit and kept as Flume gave it: the runner rewrites and
//! summarises none, and reads of a refusal only whether it names the agent
//! not quiet, [`not_quiet`].

use crate::children::OnEdge;
use serde::de::IgnoredAny;
use serde::Deserialize;
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::Arc;
use weir_resident::children::{Call, Child, Run};

/// The least Flume the runner launches and confirms with: 0.46.0, the
/// first that keeps each recipient's position in the host's feed, so a
/// confirm of a key delivers each earlier end owed to the recipient, and
/// whose status gives each end's delivery its number in that feed, by
/// which the runner confirms in the feed's order
/// (each-release-names-each-tools-version-range). The runner reads Flume's
/// version as flume host names it in its answer to the runner's hello,
/// [`HostVersion`], since flume reads its own from the package that
/// installed it and `flume --version` names no version from Flume 0.56.0
/// (a-tool-reads-its-version-from-the-package-that-installed-it;
/// a-rule-two-tools-apply-has-one-owner). Its flume host takes the
/// drives' repositories, `{"ask":"repositories"}`, on its socket, which
/// speaks protocol [`crate::flume_host::PROTOCOL`], 4, as every Flume's
/// since 0.45.0; its launch takes a drive, `flume launch --drive <id>`, as
/// every Flume's since 0.41.0; and its ends a recipient confirms by key,
/// `flume confirm --recipient=<name> -- <key>…`, as every Flume's since
/// 0.21.0.
pub const LEAST: (u32, u32, u32) = (0, 46, 0);

/// The runner's own name as a recipient of the places it launches: fixed
/// and the same on every host, since one runner serves a host. No pane
/// holds it, so Flume sends it no notice and wakes nothing for it, and
/// owes it each end of the place until it confirms them.
pub const RECIPIENT: &str = "boomdrive";

/// The recipients a launch naming `given` is launched with: `given`, as
/// the launch gives them, then the runner's own, [`RECIPIENT`], where
/// `given` names any and not it already. A launch naming none is given
/// the runner alone where its control plane is `read_through_the_runner`,
/// since no session or answerer on the host stands for that control
/// plane; otherwise it is given none, so Flume's default is its
/// recipient, which naming any would drop.
pub fn recipients(given: &[String], read_through_the_runner: bool) -> Vec<String> {
    let mut named = given.to_vec();
    let alone = given.is_empty() && read_through_the_runner;
    let beside = !given.is_empty() && !given.iter().any(|recipient| recipient == RECIPIENT);
    if alone || beside {
        named.push(RECIPIENT.to_string());
    }
    named
}

/// What flume host named of its version in its answer to the runner's
/// hello at the pass's status read, which [`runs_with`] judges against
/// [`LEAST`] (design Decision 7 of the change
/// the-set-writes-flumes-inbox-and-sources-for-each-drive).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostVersion {
    /// flume host named this version.
    Named(String),
    /// flume host answered, naming no version, as one whose package wrote
    /// no `flume.version` does, and counts older than every version
    /// (a-tool-reads-its-version-from-the-package-that-installed-it).
    Unnamed,
    /// No flume host answered, so nothing is judged.
    Unanswered,
}

impl HostVersion {
    /// What flume host's answer to a hello gave: the version it named, or
    /// none where it named an empty one.
    pub fn named(version: Option<String>) -> HostVersion {
        match version {
            Some(version) => HostVersion::Named(version),
            None => HostVersion::Unnamed,
        }
    }
}

/// The version `named` names, as flume host names one in its answer to the
/// hello: `<major>.<minor>.<patch>`, a suffix after the patch ignored, as
/// [`crate::git::version`] reads git's.
pub fn version(named: &str) -> Option<(u32, u32, u32)> {
    let number = named.trim();
    if number.is_empty() || number.contains(char::is_whitespace) {
        return None;
    }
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

/// Refused, naming what flume host named and the least the runner
/// launches with, where `named`, the version flume host named in its
/// answer to the runner's hello, is empty, no version, or one older than
/// [`LEAST`].
pub fn runs_with(named: &str) -> Result<(), String> {
    let (major, minor, patch) = LEAST;
    let least = format!(
        "boomdrive launches with Flume {major}.{minor}.{patch} or later, \
         the first that numbers each end in the host's feed"
    );
    let named = named.trim();
    if named.is_empty() {
        return Err(format!("flume host names no version: {least}"));
    }
    match version(named) {
        None => Err(format!(
            "flume host names the version {named:?}, which is no version: {least}"
        )),
        Some(found) if found < LEAST => {
            Err(format!("flume host names the version {named:?}: {least}"))
        }
        Some(_) => Ok(()),
    }
}

/// What one `flume launch` is given, each field the flag of its name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaunchArgs {
    /// The clone's container, `--repository`.
    pub container_dir: PathBuf,
    /// Flume's kind, a name or an identity `<source>/<name>@<version>`, as
    /// the control plane gave it.
    pub kind: String,
    pub name: String,
    /// The drive the place goes to, `--drive`: the one drive the host's
    /// attachments name, else `local`.
    pub drive: String,
    pub base: Option<String>,
    /// Flume's stream, where the launch names one.
    pub stream: Option<String>,
    pub priority: Option<i64>,
    pub intent: Option<String>,
    pub recipients: Vec<String>,
    /// Whether the launch's control plane is read through the runner
    /// alone, so a launch naming no recipient names the runner
    /// ([`recipients`]).
    pub read_through_the_runner: bool,
    /// Each stage on hold with its words, `--hold <stage>=<words>`.
    pub holds: Vec<(String, String)>,
    pub hold_submission: bool,
    /// The brief's whole text, written to a file for `--brief-file`.
    pub brief: Option<String>,
    /// Each agent setting, a field and its value, `--agent <field>=<value>`.
    pub agent_settings: Vec<(String, String)>,
    /// The runner's own mark, `boomdrive:<id>`.
    pub mark: String,
}

/// An act on a place: Flume's own command of the same name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Retry {
        stage: Option<String>,
        words: Option<String>,
        submission: bool,
    },
    /// Flume's confirm of each of `keys` as `recipient`, exactly those
    /// keys in their order. It names no place, since Flume's key names its
    /// own: the runner holds each key to its launch's place before it
    /// asks.
    Confirm {
        recipient: String,
        keys: Vec<String>,
    },
    /// Flume's hold of the move the place waits on its caller for, under
    /// `words`, for `bound_interval` whole seconds, after which Flume lets
    /// the hold lapse
    /// (a-hold-is-flumes-hold-of-the-places-waiting-move-with-the-words-and-bound-given).
    Hold {
        words: String,
        bound_interval: u64,
    },
    /// Flume's drop, `--force` where `force`: the drop asked again once
    /// Flume refused it as its agent not quiet, which Flume's force ends
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    Drop {
        force: bool,
    },
    Priority(i64),
    Done,
}

/// Whether `reason`, Flume's refusal of an act on a place, refuses it as
/// the place's agent not quiet, which Flume ends only when its caller
/// forces the act. Flume words it `the agent <identity> is not quiet; ask
/// again forced to end it`, and its conformance suite holds every such
/// refusal to the words read here
/// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
pub fn not_quiet(reason: &str) -> bool {
    reason.contains("not quiet")
}

/// Flume's answer, read by its exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Exit 0 with JSON on standard output: that output as Flume printed
    /// it.
    Given(String),
    /// Exit 1: the `reason` of Flume's `refused` answer, as given. Any
    /// other exit, or an answer that is not JSON or names no reason:
    /// Flume's standard error, as given.
    Refused(String),
}

/// Why `flume` gave no answer at all: it could not be run, or a signal
/// ended it. Nothing is kept of it, and the next pass asks again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unrun(pub String);

impl fmt::Display for Unrun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Flume as the runner reaches it: `Cli` on a host, a fake in a test of
/// the pass.
pub trait Flume: Sync {
    /// One `flume launch`, its brief written to a file under `brief_dir`
    /// and removed once Flume answers.
    fn launch(&self, args: &LaunchArgs, brief_dir: &Path) -> Result<Reply, Unrun>;
    /// `act` on the place at `place`.
    fn act(&self, place: &str, act: &Act) -> Result<Reply, Unrun>;
    /// Every place and the host's part, `flume --json status`, with
    /// Flume's status of each of `repositories`, by its clone's folder,
    /// where Flume's resident answers the ask: whether the merge queue its
    /// binding names lands its default branch, and each kind Flume would
    /// run there with whether it lands. The command line names none.
    fn status(&self, repositories: &[String]) -> Result<Reply, Unrun>;
    /// What flume host named of its version in its answer to the runner's
    /// hello at the last [`Flume::status`], or that none answered it, which
    /// the pass reads at its status read for the least Flume
    /// ([`HostVersion`]).
    fn host_version(&self) -> HostVersion;
    /// The place at `place`, by its location alone:
    /// `flume --json status <place>`, naming no repository.
    fn status_of(&self, place: &str) -> Result<Reply, Unrun>;
    /// Each end under `keys`, its delivery keys in the order given,
    /// confirmed as `recipient`: `flume confirm --recipient=<recipient> --
    /// <key>…`, by the arguments a confirm act runs, naming no repository.
    /// The runner confirms as [`RECIPIENT`], in the order of the host's
    /// feed, since Flume moves the recipient's position to the number of
    /// each key it confirms: the ends of a place a launch it carries holds
    /// only once its control plane has taken the status that gave them
    /// (each-recipient-confirms-its-own-ends), and those of any other place
    /// at once, since no control plane takes them.
    fn confirm(&self, recipient: &str, keys: &[String]) -> Result<Reply, Unrun>;
}

/// Flume's command line, by the program at `program`: `flume` on the
/// host's `PATH` in the binary, a stub in a test. Each command runs
/// through the runner's child call, `run`
/// (the-runners-processes-go-through-weir-residents-child-call).
#[derive(Clone)]
pub struct Cli {
    program: PathBuf,
    run: Arc<dyn Run>,
}

impl fmt::Debug for Cli {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cli")
            .field("program", &self.program)
            .finish_non_exhaustive()
    }
}

impl Cli {
    /// Flume by the program at `program`, each command run through `run`.
    pub fn new(program: impl Into<PathBuf>, run: Arc<dyn Run>) -> Cli {
        Cli {
            program: program.into(),
            run,
        }
    }

    /// The command of `args`, after `--json`, with `FLUME_RECIPIENT` taken
    /// from its environment.
    fn command(&self, args: Vec<OsString>) -> Command {
        let mut command = Command::new(&self.program);
        command
            .arg("--json")
            .args(args)
            .env_remove("FLUME_RECIPIENT");
        command
    }

    /// Flume's answer to `args`, after `--json`, its standard input
    /// closed.
    fn run(&self, args: Vec<OsString>) -> Result<Reply, Unrun> {
        let ended = self
            .run
            .output(Call::new("flume", self.command(args)))
            .map_err(|error| Unrun(format!("flume could not run: {error}")))?;
        let Some(status) = ended.status else {
            return Err(Unrun("flume could not run: it gave no exit".to_string()));
        };
        read(status, &ended.stdout, &ended.stderr)
    }

    /// Flume's relay of the place at `place`, `flume --json relay
    /// <place>`, started through the runner's children on its edge, `edge`,
    /// and given back running, its standard input, output and error piped
    /// to the runner. It is held while its terminal is open, ended by
    /// closing its input, Flume's caller's word to end, and awaited once.
    /// It is `Cli`'s own and on no trait: only the terminals run it.
    pub fn relay(&self, place: &str, edge: &OnEdge) -> std::io::Result<Child> {
        let mut command = self.command(relay_args(place));
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        edge.start(Call::new("flume", command))
    }
}

impl Flume for Cli {
    fn launch(&self, args: &LaunchArgs, brief_dir: &Path) -> Result<Reply, Unrun> {
        let Some(brief) = &args.brief else {
            return self.run(launch_args(args, None));
        };
        let file = brief_dir.join(format!("{}.md", escaped(&args.mark)));
        fs::create_dir_all(brief_dir)
            .and_then(|()| fs::write(&file, brief))
            .map_err(|error| {
                Unrun(format!(
                    "the brief could not be written to {}: {error}",
                    file.display()
                ))
            })?;
        let reply = self.run(launch_args(args, Some(&file)));
        // The brief is the control plane's, and no copy of it stays on the
        // host once Flume has read it.
        let _ = fs::remove_file(&file);
        reply
    }

    fn act(&self, place: &str, act: &Act) -> Result<Reply, Unrun> {
        self.run(act_args(place, act))
    }

    fn status(&self, _repositories: &[String]) -> Result<Reply, Unrun> {
        self.run(vec!["status".into()])
    }

    /// The command line's status is no answer of flume host's, so no
    /// flume host answered it.
    fn host_version(&self) -> HostVersion {
        HostVersion::Unanswered
    }

    fn status_of(&self, place: &str) -> Result<Reply, Unrun> {
        self.run(vec!["status".into(), place.into()])
    }

    fn confirm(&self, recipient: &str, keys: &[String]) -> Result<Reply, Unrun> {
        self.run(confirm_args(recipient, keys))
    }
}

/// `flume launch`'s arguments, in one fixed order, the drive after the
/// name, the runner's own name after the launch's recipients, and the
/// brief named by `brief_file`.
fn launch_args(args: &LaunchArgs, brief_file: Option<&Path>) -> Vec<OsString> {
    let mut words: Vec<OsString> = vec![
        "launch".into(),
        "--repository".into(),
        args.container_dir.clone().into(),
        "--kind".into(),
        args.kind.clone().into(),
        "--name".into(),
        args.name.clone().into(),
        "--drive".into(),
        args.drive.clone().into(),
    ];
    let mut flag = |name: &str, value: String| {
        words.push(name.into());
        words.push(value.into());
    };
    if let Some(base) = &args.base {
        flag("--base", base.clone());
    }
    if let Some(stream) = &args.stream {
        flag("--stream", stream.clone());
    }
    if let Some(priority) = args.priority {
        flag("--priority", priority.to_string());
    }
    if let Some(intent) = &args.intent {
        flag("--intent", intent.clone());
    }
    for recipient in recipients(&args.recipients, args.read_through_the_runner) {
        flag("--recipient", recipient);
    }
    for (stage, hold) in &args.holds {
        flag("--hold", format!("{stage}={hold}"));
    }
    if args.hold_submission {
        words.push("--hold-submission".into());
    }
    if let Some(file) = brief_file {
        words.push("--brief-file".into());
        words.push(file.into());
    }
    for (field, value) in &args.agent_settings {
        words.push("--agent".into());
        words.push(format!("{field}={value}").into());
    }
    words.push("--mark".into());
    words.push(args.mark.clone().into());
    words
}

/// The arguments of Flume's relay of the place at `place`, `relay
/// <place>`, the place named by its location as every act names it.
pub fn relay_args(place: &str) -> Vec<OsString> {
    vec!["relay".into(), place.into()]
}

/// The arguments of `act` on the place at `place`. A confirm is not
/// passed the place, since `flume confirm` takes none and its keys name
/// their own. A hold's words follow `--`, so that they are never read as
/// a flag, and its bound is joined to `--for` in whole seconds.
fn act_args(place: &str, act: &Act) -> Vec<OsString> {
    match act {
        Act::Retry {
            stage,
            words,
            submission,
        } => {
            let mut args: Vec<OsString> = vec!["retry".into(), place.into()];
            if let Some(stage) = stage {
                args.extend(["--stage".into(), stage.into()]);
            }
            if let Some(words) = words {
                args.extend(["--words".into(), words.into()]);
            }
            if *submission {
                args.push("--submission".into());
            }
            args
        }
        Act::Confirm { recipient, keys } => confirm_args(recipient, keys),
        Act::Hold {
            words,
            bound_interval,
        } => vec![
            "hold".into(),
            place.into(),
            "--waiting".into(),
            format!("--for={bound_interval}s").into(),
            "--".into(),
            words.into(),
        ],
        Act::Drop { force } => {
            let mut args: Vec<OsString> = vec!["drop".into(), place.into()];
            if *force {
                args.push("--force".into());
            }
            args
        }
        Act::Priority(priority) => {
            vec!["priority".into(), place.into(), priority.to_string().into()]
        }
        Act::Done => vec!["done".into(), place.into()],
    }
}

/// The arguments of Flume's confirm of `keys` as `recipient`, `confirm
/// --recipient=<recipient> -- <key>…`: the recipient joined to its flag
/// and the keys after `--`, so that neither is read as a flag, and no
/// place named.
fn confirm_args(recipient: &str, keys: &[String]) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        "confirm".into(),
        format!("--recipient={recipient}").into(),
        "--".into(),
    ];
    args.extend(keys.iter().map(OsString::from));
    args
}

/// Flume's `refused` answer, as it prints one on exit 1.
#[derive(Deserialize)]
struct Refused {
    refused: Refusal,
}

#[derive(Deserialize)]
struct Refusal {
    refusal: Reason,
}

#[derive(Deserialize)]
struct Reason {
    reason: String,
}

/// Flume's answer, read by its exit, or none where a signal ended it.
fn read(status: ExitStatus, stdout: &[u8], stderr: &[u8]) -> Result<Reply, Unrun> {
    let Some(code) = status.code() else {
        return Err(Unrun(format!("flume was ended: {status}")));
    };
    let printed = std::str::from_utf8(stdout).ok();
    let stderr = || String::from_utf8_lossy(stderr).into_owned();
    Ok(match (code, printed) {
        (0, Some(text)) if serde_json::from_str::<IgnoredAny>(text).is_ok() => {
            Reply::Given(text.to_string())
        }
        (1, Some(text)) => match serde_json::from_str::<Refused>(text) {
            Ok(refused) => Reply::Refused(refused.refused.refusal.reason),
            Err(_) => Reply::Refused(stderr()),
        },
        _ => Reply::Refused(stderr()),
    })
}

/// `mark` as one file name: every byte but a letter, a digit, `.`, `_`
/// and `-` written `%XX`, so two marks never name one file.
fn escaped(mark: &str) -> String {
    mark.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | b'-' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use weir_resident::kit::{Answer, Scripted};

    /// Flume's commands go through the child call: each runs as the child
    /// `flume`, `--json` first, with `FLUME_RECIPIENT` taken from its
    /// environment and no input, and its answer is read from what the
    /// child call gives.
    #[test]
    fn flumes_commands_go_through_the_child_call() {
        let scripted = Scripted::default();
        let given = Answer::code(0).stdout("{}");
        scripted.script("/bin/flume", &["--json", "status"], given.clone());
        scripted.script(
            "/bin/flume",
            &["--json", "confirm", "--recipient=boomdrive", "--", "k1"],
            given,
        );
        scripted.script(
            "/bin/flume",
            &["--json", "done", "/places/P"],
            Answer::code(1).stdout(r#"{"refused":{"refusal":{"reason":"not done"}}}"#),
        );
        let cli = Cli::new("/bin/flume", Arc::new(scripted.clone()));
        assert_eq!(cli.status(&[]), Ok(Reply::Given("{}".into())));
        assert_eq!(
            cli.confirm(RECIPIENT, &["k1".to_string()]),
            Ok(Reply::Given("{}".into()))
        );
        assert_eq!(
            cli.act("/places/P", &Act::Done),
            Ok(Reply::Refused("not done".into()))
        );
        let calls = scripted.calls();
        assert_eq!(calls.len(), 3);
        for call in &calls {
            assert_eq!(call.what, "flume");
            assert_eq!(call.program, "/bin/flume");
            assert_eq!(call.arguments[0], "--json");
            assert_eq!(call.input, None);
        }
        let command = cli.command(vec!["status".into()]);
        assert!(
            command
                .get_envs()
                .any(|(name, value)| name == "FLUME_RECIPIENT" && value.is_none()),
            "FLUME_RECIPIENT is not removed"
        );
    }

    fn named(recipients: &[&str]) -> Vec<String> {
        recipients.iter().map(|named| named.to_string()).collect()
    }

    #[test]
    fn the_runner_is_named_after_a_launchs_recipients() {
        for through in [false, true] {
            assert_eq!(
                recipients(&named(&["home/planner"]), through),
                named(&["home/planner", "boomdrive"])
            );
            assert_eq!(
                recipients(&named(&["home/planner", "home/reviewer"]), through),
                named(&["home/planner", "home/reviewer", "boomdrive"])
            );
            assert_eq!(
                recipients(&named(&["boomdrive", "home/planner"]), through),
                named(&["boomdrive", "home/planner"]),
                "the runner named once"
            );
        }
        assert_eq!(recipients(&[], false), named(&[]), "none named, none added");
    }

    #[test]
    fn the_runner_alone_where_its_control_plane_is_read_through_it() {
        assert_eq!(
            recipients(&[], true),
            named(&["boomdrive"]),
            "none named: the runner alone"
        );
    }

    /// Versions as flume host names them in its answer to the hello.
    #[test]
    fn versions_taken() {
        for named in ["0.46.0", "0.46.1", "0.47.0-dev", "0.46", "0.57.1", "1.0.0"] {
            assert_eq!(runs_with(named), Ok(()), "{named:?}");
        }
        assert_eq!(version("0.57.1"), Some((0, 57, 1)));
        assert_eq!(version("0.47.0-dev"), Some((0, 47, 0)));
    }

    #[test]
    fn a_flume_older_than_the_least_is_refused() {
        let least = "boomdrive launches with Flume 0.46.0 or later, \
                     the first that numbers each end in the host's feed";
        assert_eq!(
            runs_with("0.38.3"),
            Err(format!("flume host names the version \"0.38.3\": {least}"))
        );
        assert_eq!(
            runs_with("0.45.2"),
            Err(format!("flume host names the version \"0.45.2\": {least}"))
        );
        assert_eq!(
            runs_with(""),
            Err(format!("flume host names no version: {least}")),
            "an empty version names none"
        );
        for named in ["x.y.z", "0", "flume 0.57.1", "flume revision 1a2b3c4"] {
            assert_eq!(
                runs_with(named),
                Err(format!(
                    "flume host names the version {named:?}, which is no version: {least}"
                )),
                "{named:?}"
            );
        }
    }

    /// What a hello's version gives: the version it named, or none where
    /// it named an empty one.
    #[test]
    fn a_hellos_version() {
        assert_eq!(
            HostVersion::named(Some("0.57.1".to_string())),
            HostVersion::Named("0.57.1".to_string())
        );
        assert_eq!(HostVersion::named(None), HostVersion::Unnamed);
    }

    #[test]
    fn a_refusal_as_not_quiet() {
        for reason in [
            "the agent flume:2867c6a5947d:fix--lexer:code:1 is not quiet; ask again forced to end it",
            "the agent a is not quiet",
        ] {
            assert!(not_quiet(reason), "{reason:?}");
        }
        for reason in [
            "the place fix--a-notes on its branch bolt/a is live",
            "the agent flume:1:a:code:1 did not end: the terminal is gone",
            "",
        ] {
            assert!(!not_quiet(reason), "{reason:?}");
        }
    }

    #[test]
    fn a_mark_names_one_file() {
        assert_eq!(escaped("boomdrive:home/12"), "boomdrive%3Ahome%2F12");
        assert_eq!(escaped("a%2F"), "a%252F");
        assert_ne!(escaped("a/b"), escaped("a%2Fb"));
    }
}
