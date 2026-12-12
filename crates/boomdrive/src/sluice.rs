//! sluice's command line, the one way the runner reaches sluice. Each
//! call runs in a clone's container, where sluice finds the repository,
//! and its answer is read by sluice's exit and kept as sluice gave it. Of
//! a submission's entry the runner carries the fields the cloud's copy of
//! a sluice entry holds, each field's text as sluice printed it, and never
//! a log or where one is kept. The runner asks sluice for no branch: a
//! branch other places land on is a Flume place's, which sluice makes and
//! closes at Flume's asking
//! (the-cloud-moves-branches-only-through-flumes-acts-on-a-place). It asks
//! sluice for a preview its control plane asks for, its listing and its
//! release, each sluice's own command, awaiting the ask no longer than its
//! patience, and carries of a preview no output of its command
//! (sluice-starts-a-preview-only-at-the-clouds-asking).

use crate::children::OnEdge;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde::Deserialize;
use serde_json::value::RawValue;
use std::ffi::OsStr;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::time::Duration;
use weir_resident::children::{Call, Run};

/// How long the runner awaits sluice's ask of a preview before it
/// interrupts it, which ends sluice's wait at the host's bound and
/// nothing else, so no launch and no other drive's work waits on that
/// bound behind it (no-drive-delays-another-drives-work).
pub const PREVIEW_PATIENCE: Duration = Duration::from_secs(20);

/// The states after which a submission's entry no longer changes.
pub const FINAL: [&str; 4] = ["landed", "failed", "conflict", "withdrawn"];

/// The fields of sluice's submission the runner carries, in this order.
const FIELDS: [&str; 6] = ["id", "branch", "head", "state", "failed", "landed_as"];

/// The fields of a `failed` row the runner carries, in this order.
const ROW: [&str; 4] = ["task", "hash", "flaky", "system"];

/// The fields of a preview the runner carries, in this order: no
/// `output`, which is its command's log, no `release_failed`, a log too,
/// and no `checkout`, `names`, `ports` or `exit`.
const PREVIEW: [&str; 6] = ["name", "branch", "revision", "state", "made", "addresses"];

/// The fields of a release the runner carries, in this order.
const RELEASE: [&str; 2] = ["preview", "released"];

/// sluice's answer, read by its exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Exit 0 with JSON on standard output: that output as sluice printed
    /// it.
    Given(String),
    /// Any other exit: the `message` of sluice's `error` answer, as given,
    /// or, where it printed none, its standard error.
    Refused(String),
}

/// sluice's answer to the ask of a preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// sluice answered, as [`Reply`] reads it.
    Replied(Reply),
    /// sluice holds the preview waiting at the host's bound: interrupted
    /// at the runner's patience, it exited with no document.
    Waiting,
}

/// Why `sluice` gave no answer at all: it could not be run, or a signal
/// ended it. Nothing is kept of it, and the next pass asks again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unrun(pub String);

impl fmt::Display for Unrun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// sluice as the runner reaches it: `Cli` on a host, a stub in a test.
pub trait Sluice: Sync {
    /// `sluice status <id> --branch <branch> --json`, the submission `id`
    /// of `branch`'s queue in the repository whose clone is in
    /// `container_dir`. sluice numbers each branch's queue on its own, so
    /// the branch is always named and sluice never has to choose.
    fn entry(&self, container_dir: &Path, id: &str, branch: &str) -> Result<Reply, Unrun>;
    /// `sluice preview <branch> <revision> --json`, in the repository
    /// whose clone is in `container_dir`, awaited no longer than the
    /// patience, then interrupted and awaited.
    fn preview(&self, container_dir: &Path, branch: &str, revision: &str) -> Result<Asked, Unrun>;
    /// `sluice previews --json`, in the repository whose clone is in
    /// `container_dir`.
    fn previews(&self, container_dir: &Path) -> Result<Reply, Unrun>;
    /// `sluice release <name> --json`, in the repository whose clone is in
    /// `container_dir`.
    fn release(&self, container_dir: &Path, name: &str) -> Result<Reply, Unrun>;
}

/// sluice's command line, by the program at `program`: `sluice` on the
/// host's `PATH` in the binary, a stub in a test. Each command runs
/// through the runner's child call, `run`, and the ask of a preview
/// through the runner's children on its edge, `edge`, which the runner
/// interrupts at its patience
/// (the-runners-processes-go-through-weir-residents-child-call).
#[derive(Clone)]
pub struct Cli {
    program: PathBuf,
    /// How long a preview's ask is awaited before it is interrupted.
    patience: Duration,
    run: Arc<dyn Run>,
    edge: OnEdge,
}

impl fmt::Debug for Cli {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cli")
            .field("program", &self.program)
            .field("patience", &self.patience)
            .finish_non_exhaustive()
    }
}

impl Cli {
    /// sluice by the program at `program`, each command run through `run`,
    /// a preview's ask started through the children on `edge` and awaited
    /// for [`PREVIEW_PATIENCE`].
    pub fn new(program: impl Into<PathBuf>, run: Arc<dyn Run>, edge: OnEdge) -> Cli {
        Cli {
            program: program.into(),
            patience: PREVIEW_PATIENCE,
            run,
            edge,
        }
    }

    /// This sluice, a preview's ask awaited for `patience` instead, as a
    /// test sets it.
    pub fn patient(self, patience: Duration) -> Cli {
        Cli { patience, ..self }
    }

    /// sluice's output from `args`, run in `dir` through the runner's
    /// children on its edge, awaited for the patience, then, where it has
    /// given no exit, sent SIGINT, its leader alone, and awaited whole,
    /// and whether it was. Its output and its errors are written to two
    /// unnamed temporary files, read once its group has ended, so a
    /// process that leaves the group and keeps a copy of either holds a
    /// file, never the ask.
    fn run_patiently(&self, dir: &Path, args: &[&str]) -> Result<(Output, bool), Unrun> {
        let unmade = |error: std::io::Error| Unrun(format!("sluice could not run: {error}"));
        let (mut out, mut err) = (
            tempfile::tempfile().map_err(unmade)?,
            tempfile::tempfile().map_err(unmade)?,
        );
        let mut command = Command::new(&self.program);
        command
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::from(out.try_clone().map_err(unmade)?))
            .stderr(Stdio::from(err.try_clone().map_err(unmade)?));
        let mut child = self
            .edge
            .start(Call::new("sluice", command))
            .map_err(unmade)?;
        let patience = self.patience;
        let unawaited =
            |error: std::io::Error| Unrun(format!("sluice could not be awaited: {error}"));
        let (exit, interrupted) = self
            .edge
            .block_on(async {
                match tokio::time::timeout(patience, child.wait()).await {
                    Ok(exit) => Ok((exit?, false)),
                    Err(_) => {
                        if let Ok(pid) = libc::pid_t::try_from(child.pid()) {
                            // SAFETY: `kill` reads only its two integer
                            // arguments, and `pid` is the leader of our own
                            // child, which has given no exit, so its owner
                            // has not reaped it and its pid is not reused.
                            unsafe { libc::kill(pid, libc::SIGINT) };
                        }
                        Ok((child.wait().await?, true))
                    }
                }
            })
            .map_err(unawaited)?;
        let (stdout, _) = weir_bounded::taken(&mut out, u64::MAX).map_err(unawaited)?;
        let (stderr, _) = weir_bounded::taken(&mut err, u64::MAX).map_err(unawaited)?;
        let output = Output {
            status: exit.status,
            stdout,
            stderr,
        };
        Ok((output, interrupted))
    }

    /// sluice's output from `args`, run in `dir` through the runner's
    /// child call, its standard input closed.
    fn run<I, S>(&self, dir: &Path, args: I) -> Result<Output, Unrun>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = Command::new(&self.program);
        command.args(args).current_dir(dir);
        let ended = self
            .run
            .output(Call::new("sluice", command))
            .map_err(|error| Unrun(format!("sluice could not run: {error}")))?;
        let status = ended
            .status
            .ok_or_else(|| Unrun("sluice could not run: it gave no exit".to_string()))?;
        Ok(Output {
            status,
            stdout: ended.stdout,
            stderr: ended.stderr,
        })
    }
}

impl Sluice for Cli {
    fn entry(&self, container_dir: &Path, id: &str, branch: &str) -> Result<Reply, Unrun> {
        let args = ["status", id, "--branch", branch, "--json"];
        read(&self.run(container_dir, args)?)
    }

    fn preview(&self, container_dir: &Path, branch: &str, revision: &str) -> Result<Asked, Unrun> {
        let args = ["preview", branch, revision, "--json"];
        let (output, interrupted) = self.run_patiently(container_dir, &args)?;
        if interrupted && output.status.code().is_some() && !printed_json(&output) {
            return Ok(Asked::Waiting);
        }
        read(&output).map(Asked::Replied)
    }

    fn previews(&self, container_dir: &Path) -> Result<Reply, Unrun> {
        read(&self.run(container_dir, ["previews", "--json"])?)
    }

    fn release(&self, container_dir: &Path, name: &str) -> Result<Reply, Unrun> {
        read(&self.run(container_dir, ["release", name, "--json"])?)
    }
}

/// Whether sluice printed a JSON document on standard output.
fn printed_json(output: &Output) -> bool {
    std::str::from_utf8(&output.stdout)
        .is_ok_and(|text| serde_json::from_str::<&RawValue>(text).is_ok())
}

/// sluice's `error` answer, as it prints one on a refusal.
#[derive(Deserialize)]
struct Refused {
    error: Error,
}

#[derive(Deserialize)]
struct Error {
    message: String,
}

/// sluice's answer, read by its exit, or none where a signal ended it:
/// how [`Cli`] reads each command's output, and how a test's sluice in
/// memory reads the answers it is given.
pub fn read(output: &Output) -> Result<Reply, Unrun> {
    let code = exit(output)?;
    let printed = std::str::from_utf8(&output.stdout).ok();
    Ok(match (code, printed) {
        (0, Some(text)) if serde_json::from_str::<&RawValue>(text).is_ok() => {
            Reply::Given(text.to_string())
        }
        (0, _) => Reply::Refused(stderr(output)),
        _ => Reply::Refused(refusal(output)),
    })
}

/// sluice's exit status, or none where a signal ended it.
fn exit(output: &Output) -> Result<i32, Unrun> {
    output
        .status
        .code()
        .ok_or_else(|| Unrun(format!("sluice was ended: {}", output.status)))
}

/// The words of sluice's refusal: the `message` of the `error` answer it
/// printed, as given, or, where it printed none, its standard error.
fn refusal(output: &Output) -> String {
    let printed = std::str::from_utf8(&output.stdout).ok();
    match printed.and_then(|text| serde_json::from_str::<Refused>(text).ok()) {
        Some(refused) => refused.error.message,
        None => stderr(output),
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// What the runner carries of `answer`, sluice's `status <id> --branch
/// <branch> --json`: a JSON object of its `id`, `branch`, `head`, `state`,
/// `failed` and `landed_as`, each where sluice printed it, each `failed`
/// row with only its `task`, `hash`, `flaky` and `system`. A value is its
/// text as sluice printed it; an object within a row is formed of its
/// members as sluice printed each, and holds no `log`, since a `flaky`
/// reading names where the run it contradicts kept its output, which the
/// runner never carries. None where `answer` is no JSON object.
pub fn carried(answer: &str) -> Option<String> {
    let members = serde_json::from_str::<Members>(answer).ok()?.0;
    let mut fields = Vec::new();
    for name in FIELDS {
        let Some(value) = member(&members, name) else {
            continue;
        };
        let text = match name {
            "failed" => match rows(value) {
                Some(text) => text,
                None => continue,
            },
            _ => value.get().to_string(),
        };
        fields.push((name, text));
    }
    Some(object(fields))
}

/// `value`, a `failed` array, as its rows the runner carries, or none
/// where it is no array of objects.
fn rows(value: &RawValue) -> Option<String> {
    let rows = serde_json::from_str::<Vec<&RawValue>>(value.get()).ok()?;
    let mut carried = Vec::new();
    for row in rows {
        let members = serde_json::from_str::<Members>(row.get()).ok()?.0;
        let fields = ROW
            .into_iter()
            .filter_map(|name| Some((name, without_logs(member(&members, name)?))))
            .collect();
        carried.push(object(fields));
    }
    Some(format!("[{}]", carried.join(",")))
}

/// `value`'s text as sluice printed it, but that an object is formed of
/// its members, each so, with no member named `log`, and an array of its
/// elements, each so.
fn without_logs(value: &RawValue) -> String {
    if let Ok(Members(members)) = serde_json::from_str::<Members>(value.get()) {
        let fields = members
            .iter()
            .filter(|(name, _)| name != "log")
            .map(|(name, value)| (name.as_str(), without_logs(value)))
            .collect();
        return object(fields);
    }
    if let Ok(elements) = serde_json::from_str::<Vec<&RawValue>>(value.get()) {
        let elements: Vec<String> = elements.into_iter().map(without_logs).collect();
        return format!("[{}]", elements.join(","));
    }
    value.get().to_string()
}

/// The JSON object of `fields`, each a name and its value's text, in
/// order.
fn object(fields: Vec<(&str, String)>) -> String {
    let members: Vec<String> = fields
        .into_iter()
        .map(|(name, text)| format!("{}:{text}", serde_json::Value::from(name)))
        .collect();
    format!("{{{}}}", members.join(","))
}

/// The value of the first member of `members` named `name`.
fn member<'a>(members: &[(String, &'a RawValue)], name: &str) -> Option<&'a RawValue> {
    members
        .iter()
        .find(|(named, _)| named == name)
        .map(|(_, value)| *value)
}

/// What the runner carries of `document`, a preview as sluice's ask
/// answers it or its listing holds it: a JSON object of its `name`,
/// `branch`, `revision`, `state`, `made` and `addresses`, each where
/// sluice printed it, a value's text as sluice printed it, an object or an
/// array formed of its members or elements, each so, on one line. None
/// where `document` is no JSON object, or names no `name`, so is no
/// preview.
pub fn preview_carried(document: &str) -> Option<String> {
    let members = serde_json::from_str::<Members>(document).ok()?.0;
    member(&members, "name")?;
    Some(fields_of(&members, &PREVIEW))
}

/// What the runner carries of `answer`, sluice's `release <name> --json`:
/// a JSON object of its `preview` and `released`, each where sluice
/// printed it, as sluice printed it. None where `answer` is no JSON
/// object, or names no `preview`.
pub fn release_carried(answer: &str) -> Option<String> {
    let members = serde_json::from_str::<Members>(answer).ok()?.0;
    member(&members, "preview")?;
    Some(fields_of(&members, &RELEASE))
}

/// A preview sluice's listing holds: its `name` and `revision`, where it
/// printed them as strings, and what the runner carries of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub name: Option<String>,
    pub revision: Option<String>,
    pub carried: String,
}

/// Each preview `answer`, sluice's `previews --json`, lists, or none
/// where it is no JSON array. A row that is no preview is passed over.
pub fn listed(answer: &str) -> Option<Vec<Listed>> {
    let rows = serde_json::from_str::<Vec<&RawValue>>(answer).ok()?;
    let listed = rows
        .into_iter()
        .filter_map(|row| {
            let carried = preview_carried(row.get())?;
            Some(Listed {
                name: text_of(&carried, "name"),
                revision: text_of(&carried, "revision"),
                carried,
            })
        })
        .collect();
    Some(listed)
}

/// The string `carried`, a JSON object, holds at `field`, or none where
/// it holds no string there.
pub fn text_of(carried: &str, field: &str) -> Option<String> {
    let value = serde_json::from_str::<serde_json::Value>(carried).ok()?;
    Some(value.get(field)?.as_str()?.to_string())
}

/// The JSON object of `fields` of `members`, in that order, each where
/// it is a member, its value as [`compact`] gives it.
fn fields_of(members: &[(String, &RawValue)], fields: &[&str]) -> String {
    let fields = fields
        .iter()
        .filter_map(|name| Some((*name, compact(member(members, name)?))))
        .collect();
    object(fields)
}

/// `value`'s text as sluice printed it, but that an object is formed of
/// its members, each so, and an array of its elements, each so, so the
/// whole is on one line.
fn compact(value: &RawValue) -> String {
    if let Ok(Members(members)) = serde_json::from_str::<Members>(value.get()) {
        let fields = members
            .iter()
            .map(|(name, value)| (name.as_str(), compact(value)))
            .collect();
        return object(fields);
    }
    if let Ok(elements) = serde_json::from_str::<Vec<&RawValue>>(value.get()) {
        let elements: Vec<String> = elements.into_iter().map(compact).collect();
        return format!("[{}]", elements.join(","));
    }
    value.get().to_string()
}

/// The id a carried entry names, as sluice printed it, a number or a
/// string read as its text.
pub fn id_of(carried: &str) -> Option<String> {
    let value = serde_json::from_str::<serde_json::Value>(carried).ok()?;
    match value.get("id")? {
        serde_json::Value::String(id) => Some(id.clone()),
        serde_json::Value::Number(id) => Some(id.to_string()),
        _ => None,
    }
}

/// The branch a carried entry names, the branch whose queue holds it,
/// as sluice printed it.
pub fn branch_of(carried: &str) -> Option<String> {
    let value = serde_json::from_str::<serde_json::Value>(carried).ok()?;
    Some(value.get("branch")?.as_str()?.to_string())
}

/// Whether a carried entry's `state` is one after which it no longer
/// changes.
pub fn is_final(carried: &str) -> bool {
    let value = serde_json::from_str::<serde_json::Value>(carried).ok();
    let state = value
        .as_ref()
        .and_then(|value| value.get("state")?.as_str());
    state.is_some_and(|state| FINAL.contains(&state))
}

/// A JSON object's members in the order printed, each value as printed.
struct Members<'a>(Vec<(String, &'a RawValue)>);

impl<'de> Deserialize<'de> for Members<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Ordered;

        impl<'de> Visitor<'de> for Ordered {
            type Value = Members<'de>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Members<'de>, A::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry::<String, &'de RawValue>()? {
                    members.push(member);
                }
                Ok(Members(members))
            }
        }

        deserializer.deserialize_map(Ordered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fields_carried_and_no_others() {
        let answer = r#"{
  "schema": "sluice/submission@1",
  "id": 7,
  "branch": "main",
  "head": "abc",
  "from": {"agent": "a"},
  "state": "testing",
  "result": null
}
"#;
        assert_eq!(
            carried(answer).unwrap(),
            r#"{"id":7,"branch":"main","head":"abc","state":"testing"}"#
        );
    }

    #[test]
    fn a_rows_log_is_left_out_wherever_it_is() {
        let answer = r#"{"id": 3, "state": "failed", "failed": [
  {"task": "t", "hash": "h", "log": "/l/t.log", "not_run": "why",
   "flaky": {"here": "pass", "other": {"outcome": "fail", "log": "/l/o.log", "at": "x"}},
   "system": "linux"}
]}"#;
        assert_eq!(
            carried(answer).unwrap(),
            r#"{"id":3,"state":"failed","failed":[{"task":"t","hash":"h","flaky":{"here":"pass","other":{"outcome":"fail","at":"x"}},"system":"linux"}]}"#
        );
    }

    #[test]
    fn a_value_is_its_text_as_printed() {
        let answer = r#"{"id": 1.50, "branch": "bé", "failed": []}"#;
        assert_eq!(
            carried(answer).unwrap(),
            r#"{"id":1.50,"branch":"bé","failed":[]}"#
        );
    }

    #[test]
    fn a_failed_that_is_no_list_of_rows_is_left_out() {
        assert_eq!(
            carried(r#"{"id": 1, "failed": "/l/t.log"}"#).unwrap(),
            r#"{"id":1}"#
        );
        assert_eq!(
            carried(r#"{"id": 1, "failed": ["/l/t.log"]}"#).unwrap(),
            r#"{"id":1}"#
        );
    }

    #[test]
    fn an_answer_that_is_no_object_carries_nothing() {
        assert_eq!(carried("[1]"), None);
        assert_eq!(carried("not JSON"), None);
    }

    #[test]
    fn an_id_and_a_final_state() {
        assert_eq!(id_of(r#"{"id":412}"#).as_deref(), Some("412"));
        assert_eq!(id_of(r#"{"id":"3"}"#).as_deref(), Some("3"));
        assert_eq!(id_of(r#"{"branch":"main"}"#), None);
        assert_eq!(
            branch_of(r#"{"id":4,"branch":"bolt/b"}"#).as_deref(),
            Some("bolt/b")
        );
        assert_eq!(branch_of(r#"{"id":4}"#), None);
        for state in FINAL {
            assert!(is_final(&format!(r#"{{"state":"{state}"}}"#)), "{state}");
        }
        for state in ["queued", "waiting", "testing", "passed", "landing"] {
            assert!(!is_final(&format!(r#"{{"state":"{state}"}}"#)), "{state}");
        }
        assert!(!is_final("{}"));
    }
}
