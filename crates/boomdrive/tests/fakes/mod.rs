//! What a control pass runs over, faked for its tests. Flume is held in
//! memory as the places it stands and its host part, each answer scripted
//! where a test says, and each call recorded.
//! The runner's clones and its tools' versions are what a test sets. A
//! stub `flume` program stands in where a test runs the pass over
//! Flume's own command line, a stub `flume` that relays where a terminal
//! is relayed, a stub `sluice` stands in for sluice's, and a stub
//! `systemd-creds` for the host's credential store. Every file lies in
//! the test's own temporary directory, and no test runs a real Flume,
//! sluice or `systemd-creds`.

#![allow(dead_code)]

pub mod owned;

use boomdrive::attached::{Attachments, Unattached};
use boomdrive::carry::{
    Carrier, Clones, ConfiguredDrive, Elsewhere, Keeping, Least, Passed, Reach,
};
use boomdrive::flume::{self, Act, Flume, HostVersion, LaunchArgs, Reply, Unrun};
use boomdrive::git::Git;
use boomdrive::hello::Tools;
use boomdrive::locks::Locks;
use boomdrive::registered::{self, Registered};
use boomdrive::report::{self, ReportFile};
use boomdrive::run::{Event, Notices};
use boomdrive::sluice::{self, Sluice};
use boomdrive::terminal::Relays;
use boomdrive::version::Build;
use boomdrive_control::fake::Fake;
use boomdrive_control::{
    ActSort, AgentSetting, ControlPlane, Hold, Id, KeptRepository, Launch, Lease, Offer, Preview,
    Report, ToolVersion, Want,
};
use serde_json::value::RawValue;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

/// The build of the runner under test, which its hellos and its lines
/// name.
pub const BUILD: Build = Build {
    tree: "0123456789abcdef0123456789abcdef01234567",
    built_by: "rustc 1.2.3 for a-test",
};

/// The repository every bench keeps with its clone made.
pub const KEPT: &str = "agentplot/flume";

/// A fixture of Flume 0.4.1's, as it printed it.
pub fn fixture(name: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/flume-0.4.1")
        .join(name);
    fs::read_to_string(file).expect("the fixture")
}

/// A fixture of sluice 0.61.1's, as it printed it.
pub fn sluice_fixture(name: &str) -> String {
    fs::read_to_string(sluice_fixtures().join(name)).expect("the fixture")
}

/// The directory of sluice 0.61.1's fixtures.
pub fn sluice_fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sluice-0.61.1")
}

/// A fixture of sluice 0.74.3's, a preview's, as it printed it.
pub fn preview_fixture(name: &str) -> String {
    fs::read_to_string(preview_fixtures().join(name)).expect("the fixture")
}

/// The directory of sluice 0.74.3's fixtures, a preview's.
pub fn preview_fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sluice-0.74.3")
}

/// The place's own status of Flume's answer `answer`, as the runner
/// carries it: `{"status":{"places":`, the answer's `status.places` as
/// Flume printed them, and `}}`, sliced here by the test itself.
pub fn own_status(answer: &str) -> String {
    let answer: BTreeMap<&str, BTreeMap<&str, &RawValue>> =
        serde_json::from_str(answer).expect("Flume's answer");
    format!(
        r#"{{"status":{{"places":{}}}}}"#,
        answer["status"]["places"]
    )
}

/// `value` as Flume prints JSON: on one line, ending in a newline.
pub fn printed(value: &Value) -> String {
    serde_json::to_string(value).expect("JSON") + "\n"
}

/// One call the runner made of Flume.
// A test records a handful of calls, so a launch's size costs nothing
// that boxing it would save.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    Launch(LaunchArgs),
    Act(String, Act),
    Status,
    /// `status <place>`, by the place's location alone.
    StatusOf(String),
    /// `confirm --recipient=<recipient> -- <key>…`: the recipient, then
    /// the keys in the order given.
    Confirm(String, Vec<String>),
}

/// Flume in memory.
#[derive(Default)]
pub struct FakeFlume {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// The entry of each place standing, in Flume's order.
    places: Vec<Value>,
    host: Value,
    /// The listing's whole answer, where a test scripts it.
    listing: Option<Result<Reply, Unrun>>,
    /// A launch's answer, by the launch's name.
    launches: BTreeMap<String, Result<Reply, Unrun>>,
    /// An act's answer, by its place.
    acts: BTreeMap<String, Result<Reply, Unrun>>,
    /// `status <place>`'s answer, by the place.
    statuses: BTreeMap<String, Result<Reply, Unrun>>,
    /// Flume's status of a repository, by its clone's folder, which the
    /// listing gives where its ask names that folder.
    repositories: BTreeMap<String, Value>,
    /// The folders each listing's ask named, in order.
    named: Vec<Vec<String>>,
    /// A confirmation's answer, by its first key.
    confirms: BTreeMap<String, Result<Reply, Unrun>>,
    /// The recipients each place it launched was launched with, by its
    /// place, the runner's own among them where the launch named any.
    recipients: BTreeMap<String, Vec<String>>,
    /// The time the next record of a drop or a done is tidied at.
    tidied_at: u64,
    /// The host's feed's last number, which the next end's delivery
    /// follows.
    fed: u64,
    /// Each recipient's position in the host's feed, by its name: each end
    /// whose number is at or before it is delivered to the recipient.
    positions: BTreeMap<String, u64>,
    /// Every call left unrun, with these words.
    unrun: Option<String>,
    /// The identity of each place's agent that is not quiet, by its place.
    not_quiet: BTreeMap<String, String>,
    calls: Vec<Call>,
    /// What Flume does on its own while the next launch or act runs.
    meanwhile: Option<Meanwhile>,
    /// What flume host names of its version in its answer to the runner's
    /// hello, at each status read: Flume 1.0.0, as the fake tools print,
    /// but where a test names another.
    host_version: Option<HostVersion>,
    /// A launch, by its name, or an act, by its place, held until its
    /// condition reads the calls made so far as met, or [`HELD`] has
    /// passed.
    holds: BTreeMap<String, Waits>,
    /// Whether each launch or act held was let go by its condition, by
    /// its name or place.
    let_go: BTreeMap<String, bool>,
}

/// What a launch or an act waits on: the calls made so far read as met.
type Waits = Box<dyn Fn(&[Call]) -> bool + Send>;

/// The longest a held launch or act waits for its condition.
pub const HELD: Duration = Duration::from_secs(10);

/// What Flume does on its own while a command of the runner's runs.
type Meanwhile = Box<dyn FnOnce(&FakeFlume) + Send>;

/// A host part with no bound, its one stream `default`, and a pool whose
/// account is named.
pub fn unbounded() -> Value {
    json!({
        "running": 0, "bound": null, "room": null, "queue": [],
        "streams": [
            { "name": "default", "priority": 0, "running": 0, "bound": null, "room": null, "queue": [] }
        ],
        "pools": [{ "name": "pool-a", "accounts": ["pool-a-1"] }],
        "addresses": [], "bases": [], "terminal_kept": false
    })
}

impl FakeFlume {
    /// A Flume standing no place, on a host with no bound.
    pub fn new() -> FakeFlume {
        let flume = FakeFlume::default();
        flume.state().host = unbounded();
        flume
    }

    /// flume host names `version` of its version in its answer to the
    /// runner's hello at each status read from now on, or none answers.
    pub fn host_names(&self, version: HostVersion) {
        self.state().host_version = Some(version);
    }

    /// Stands a place whose entry is `entry`.
    pub fn stand(&self, entry: Value) {
        self.state().places.push(entry);
    }

    /// The entry of the place at `place`, where one stands, else the
    /// record Flume keeps of it tidied, `<place>@<at>`.
    pub fn entry(&self, place: &str) -> Option<Value> {
        let state = self.state();
        let tidied = format!("{place}@");
        let standing = state.places.iter().find(|entry| entry["place"] == place);
        standing
            .or_else(|| {
                state.places.iter().find(|entry| {
                    entry["place"]
                        .as_str()
                        .is_some_and(|named| named.starts_with(&tidied))
                })
            })
            .cloned()
    }

    /// Sets the place at `place`'s field `field` to `value`.
    pub fn set(&self, place: &str, field: &str, value: Value) {
        let mut state = self.state();
        let entry = state
            .places
            .iter_mut()
            .find(|entry| entry["place"] == place)
            .expect("the place stands");
        entry[field] = value;
    }

    /// The place at `place` landed, at commit `c0ffee`, and over.
    pub fn land(&self, place: &str) {
        let landed =
            json!({ "over": { "over": { "landed": { "commit": "c0ffee" } }, "kept": null } });
        self.set(place, "phase", landed);
    }

    /// The place at `place`, landed at commit `c0ffee`, tidied at `at`
    /// while its landing is pending for `scratch/planner`: Flume keeps its
    /// record as `<place>@<at>`, and answers `status <place>` with it.
    pub fn tidy_pending(&self, place: &str, at: u64) {
        self.tidy_held(place, at, &["scratch/planner"]);
    }

    /// The place at `place`, landed at commit `c0ffee`, tidied at `at`
    /// while its landing, the end `submission/1/landed`, is pending for
    /// each of `pending_for`: Flume keeps its record as `<place>@<at>`, and
    /// answers `status <place>` with it.
    pub fn tidy_held(&self, place: &str, at: u64, pending_for: &[&str]) {
        self.tidy_over(
            place,
            json!({ "landed": { "commit": "c0ffee" } }),
            "submission/1/landed",
            at,
            pending_for,
        );
    }

    /// The place at `place`, its work over as `over`, tidied at `at` while
    /// its end `key` is pending for each of `pending_for`: the record's
    /// phase is pending for each recipient an end of it is pending for.
    fn tidy_over(&self, place: &str, over: Value, key: &str, at: u64, pending_for: &[&str]) {
        self.end(place, key, pending_for);
        let mut state = self.state();
        let entry = state
            .places
            .iter_mut()
            .find(|entry| entry["place"] == place)
            .expect("the place stands");
        entry["phase"] = json!({ "tidied": {
            "over": over,
            "at": at,
            "pending_for": pending_of(entry),
        } });
        entry["place"] = json!(format!("{place}@{at}"));
    }

    /// Adds to the place standing at `place` its end `key`, pending for
    /// each of `pending_for`, its delivery keyed `<name>/t/<key>`, `<name>`
    /// the place's last path segment, and numbered next in the host's feed,
    /// as Flume 0.46.0 numbers each delivery in the order it records them.
    pub fn end(&self, place: &str, key: &str, pending_for: &[&str]) {
        let mut state = self.state();
        state.fed += 1;
        let number = state.fed;
        let entry = state
            .places
            .iter_mut()
            .find(|entry| entry["place"] == place)
            .expect("the place stands");
        let name = place.rsplit('/').next().unwrap_or(place);
        let end = json!({
            "key": key,
            "delivery": format!("{name}/t/{key}"),
            "number": number,
            "pending_for": pending_for,
        });
        match entry["ends"].as_array_mut() {
            Some(ends) => ends.push(end),
            None => entry["ends"] = json!([end]),
        }
    }

    /// The place at `place` tidied, with nothing pending: no listing holds
    /// it, and `status <place>` is refused.
    pub fn tidy(&self, place: &str) {
        self.state().places.retain(|entry| entry["place"] != place);
    }

    /// The host part, `status.host`.
    pub fn host(&self, host: Value) {
        self.state().host = host;
    }

    /// The listing answered with `reply`, as a test scripts it whole.
    pub fn listing(&self, reply: Result<Reply, Unrun>) {
        self.state().listing = Some(reply);
    }

    /// The listing answered from the places again, as Flume gives it.
    pub fn listing_as_flume(&self) {
        self.state().listing = None;
    }

    /// The launch named `name` answered with `reply`.
    pub fn launch_answers(&self, name: &str, reply: Result<Reply, Unrun>) {
        self.state().launches.insert(name.to_string(), reply);
    }

    /// An act on the place at `place` answered with `reply`.
    pub fn act_answers(&self, place: &str, reply: Result<Reply, Unrun>) {
        self.state().acts.insert(place.to_string(), reply);
    }

    /// Flume's status of the repository whose clone is at `folder`, the
    /// item a listing that names it gives, its `repository` the folder.
    pub fn repository_answers(&self, folder: &str, mut item: Value) {
        item["repository"] = json!(folder);
        self.state().repositories.insert(folder.to_string(), item);
    }

    /// The folders each listing's ask named, in order.
    pub fn named(&self) -> Vec<Vec<String>> {
        self.state().named.clone()
    }

    /// `status <place>` answered with `reply`.
    pub fn status_answers(&self, place: &str, reply: Result<Reply, Unrun>) {
        self.state().statuses.insert(place.to_string(), reply);
    }

    /// A confirmation whose first key is `key` answered with `reply`,
    /// until the test says otherwise.
    pub fn confirm_answers(&self, key: &str, reply: Result<Reply, Unrun>) {
        self.state().confirms.insert(key.to_string(), reply);
    }

    /// A confirmation whose first key is `key` answered as Flume answers
    /// it again.
    pub fn confirm_as_flume(&self, key: &str) {
        self.state().confirms.remove(key);
    }

    /// `then` done to Flume while the next launch or act runs, as Flume's
    /// own settling moves a place on while the runner waits on a command.
    pub fn meanwhile(&self, then: impl FnOnce(&FakeFlume) + Send + 'static) {
        self.state().meanwhile = Some(Box::new(then));
    }

    /// The place at `place` standing with its agent `identity` not quiet:
    /// its unforced drop or done is refused in Flume's own words, and a
    /// forced drop acts on it
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub fn not_quiet(&self, place: &str, identity: &str) {
        self.state()
            .not_quiet
            .insert(place.to_string(), identity.to_string());
    }

    /// The launch named `name`, or the act on the place `name`, held while
    /// it runs until `until` reads the calls made so far as met, or
    /// [`HELD`] has passed, as a launch whose readying takes minutes.
    pub fn hold(&self, name: &str, until: impl Fn(&[Call]) -> bool + Send + 'static) {
        self.state().holds.insert(name.to_string(), Box::new(until));
    }

    /// Whether the launch or act `name` held was let go by its condition,
    /// where it was held at all.
    pub fn let_go_by(&self, name: &str) -> Option<bool> {
        self.state().let_go.get(name).copied()
    }

    /// Waits, where the launch or act `name` is held, for its condition.
    fn held(&self, name: &str) {
        let Some(until) = self.state().holds.remove(name) else {
            return;
        };
        let began = std::time::Instant::now();
        let met = loop {
            if until(&self.state().calls) {
                break true;
            }
            if began.elapsed() >= HELD {
                break false;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        self.state().let_go.insert(name.to_string(), met);
    }

    /// Every call left unrun with `words`, as when `flume` is not there.
    pub fn unrun(&self, words: &str) {
        self.state().unrun = Some(words.to_string());
    }

    /// Every call answered again.
    pub fn run(&self) {
        self.state().unrun = None;
    }

    /// Each call made, in order.
    pub fn calls(&self) -> Vec<Call> {
        self.state().calls.clone()
    }

    /// Each call made, in order, forgotten once given.
    pub fn take_calls(&self) -> Vec<Call> {
        std::mem::take(&mut self.state().calls)
    }

    /// Each call but the listing: what acts on, launches or reads a place.
    pub fn commands(&self) -> Vec<Call> {
        let calls = self.calls();
        calls
            .into_iter()
            .filter(|call| *call != Call::Status)
            .collect()
    }

    /// Each act asked, with its place, in order.
    pub fn acts(&self) -> Vec<(String, Act)> {
        self.calls()
            .into_iter()
            .filter_map(|call| match call {
                Call::Act(place, act) => Some((place, act)),
                _ => None,
            })
            .collect()
    }

    /// Each confirmation's keys, in order.
    pub fn confirms(&self) -> Vec<Vec<String>> {
        self.calls()
            .into_iter()
            .filter_map(|call| match call {
                Call::Confirm(_, keys) => Some(keys),
                _ => None,
            })
            .collect()
    }

    /// Each launch's arguments, in order.
    pub fn launches(&self) -> Vec<LaunchArgs> {
        self.calls()
            .into_iter()
            .filter_map(|call| match call {
                Call::Launch(args) => Some(args),
                _ => None,
            })
            .collect()
    }

    /// Flume's state, held while a call reads or changes it, so calls made
    /// side by side on the runner's threads each see it whole.
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn call(&self, call: Call) -> Option<Unrun> {
        let mut state = self.state();
        state.calls.push(call);
        state.unrun.clone().map(Unrun)
    }

    /// What Flume does on its own while a launch or an act runs.
    fn settle(&self) {
        let meanwhile = self.state().meanwhile.take();
        if let Some(then) = meanwhile {
            then(self);
        }
    }

    /// Whether the place at `place` was launched with the runner among
    /// its recipients.
    fn held_for_runner(&self, place: &str) -> bool {
        self.state()
            .recipients
            .get(place)
            .is_some_and(|named| named.iter().any(|name| name == flume::RECIPIENT))
    }

    fn listing_now(&self, named: &[String]) -> Value {
        let state = self.state();
        let repositories: Vec<&Value> = named
            .iter()
            .filter_map(|folder| state.repositories.get(folder))
            .collect();
        match repositories.as_slice() {
            [] => json!({ "status": { "places": state.places, "host": state.host } }),
            _ => json!({ "status": {
                "places": state.places, "host": state.host, "repositories": repositories,
            } }),
        }
    }
}

/// The place a launch named `name` stands at in a fake Flume.
pub fn place_of(name: &str) -> String {
    format!("/places/{name}")
}

/// Each recipient an end of the place whose entry is `entry` is pending
/// for, in the order of its ends.
fn pending_of(entry: &Value) -> Vec<String> {
    let mut pending: Vec<String> = Vec::new();
    for end in entry["ends"].as_array().into_iter().flatten() {
        for name in end["pending_for"].as_array().into_iter().flatten() {
            if let Some(name) = name
                .as_str()
                .filter(|name| !pending.iter().any(|n| n == name))
            {
                pending.push(name.to_string());
            }
        }
    }
    pending
}

/// A place's ends, one for each of `deliveries`, its delivery's key, each
/// a stage's end owed to `scratch/planner`, as Flume's status gives them
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
pub fn ends(deliveries: &[&str]) -> Value {
    let ends: Vec<Value> = deliveries
        .iter()
        .enumerate()
        .map(|(i, delivery)| {
            json!({
                "of": "stage",
                "key": format!("stage/code/{}/delivered", i + 1),
                "delivery": delivery,
                "owed": [{ "recipient": "scratch/planner", "expired": false, "known": true }],
                "confirmed": [],
                "pending_for": ["scratch/planner"],
            })
        })
        .collect();
    Value::Array(ends)
}

impl Flume for FakeFlume {
    fn launch(&self, args: &LaunchArgs, _brief_dir: &Path) -> Result<Reply, Unrun> {
        if let Some(unrun) = self.call(Call::Launch(args.clone())) {
            return Err(unrun);
        }
        self.held(&args.name);
        self.settle();
        if let Some(reply) = self.state().launches.get(&args.name) {
            return reply.clone();
        }
        let entry = json!({
            "place": place_of(&args.name),
            "repository": args.container_dir,
            "kind": args.kind,
            "name": args.name,
            "mark": args.mark,
            "phase": "live",
            "ends": [],
            "priority": args.priority.unwrap_or(0),
            "stream": { "name": args.stream.as_deref().unwrap_or("default"), "from": "launch" },
        });
        self.stand(entry.clone());
        self.state().recipients.insert(
            place_of(&args.name),
            flume::recipients(&args.recipients, args.read_through_the_runner),
        );
        Ok(Reply::Given(printed(
            &json!({ "launched": { "place": entry } }),
        )))
    }

    fn act(&self, place: &str, act: &Act) -> Result<Reply, Unrun> {
        if let Some(unrun) = self.call(Call::Act(place.to_string(), act.clone())) {
            return Err(unrun);
        }
        self.held(place);
        self.settle();
        if matches!(act, Act::Drop { force: false } | Act::Done) {
            if let Some(identity) = self.state().not_quiet.get(place) {
                return Ok(Reply::Refused(format!(
                    "the agent {identity} is not quiet; ask again forced to end it"
                )));
            }
        }
        if let Some(reply) = self.state().acts.get(place) {
            return reply.clone();
        }
        let word = match act {
            Act::Retry { .. } => "retry",
            // A confirm changes no place: Flume answers it with each key
            // confirmed as the recipient.
            Act::Confirm { recipient, keys } => {
                let confirmed: Vec<Value> = keys
                    .iter()
                    .map(|key| json!({ "key": key, "at": 1794150000, "before": false }))
                    .collect();
                return Ok(Reply::Given(printed(&json!({ "confirmed": {
                    "recipient": recipient,
                    "confirmed": confirmed,
                } }))));
            }
            // A hold changes no place the fake keeps: Flume answers it as
            // any act.
            Act::Hold { .. } => "hold",
            Act::Drop { .. } => "drop",
            Act::Priority(_) => "priority",
            Act::Done => "done",
        };
        match act {
            // A drop or a done is an end pending for the place's recipients
            // that are no role's address, the runner's among them, and Flume
            // keeps the place's record while it is
            // (flume-keeps-only-the-live-state-of-its-places).
            Act::Drop { .. } | Act::Done if self.held_for_runner(place) => {
                let over = if *act == Act::Done { "done" } else { "dropped" };
                let at = {
                    let mut state = self.state();
                    state.tidied_at += 1;
                    100 + state.tidied_at
                };
                let key = format!("over/{over}");
                self.tidy_over(place, json!(over), &key, at, &[flume::RECIPIENT]);
            }
            Act::Drop { .. } | Act::Done => self.tidy(place),
            Act::Priority(priority) => self.set(place, "priority", json!(priority)),
            Act::Retry { .. } | Act::Confirm { .. } | Act::Hold { .. } => {}
        }
        Ok(Reply::Given(printed(
            &json!({ "acted": { "act": word, "place": place } }),
        )))
    }

    fn status(&self, repositories: &[String]) -> Result<Reply, Unrun> {
        if let Some(unrun) = self.call(Call::Status) {
            return Err(unrun);
        }
        self.state().named.push(repositories.to_vec());
        if let Some(reply) = &self.state().listing {
            return reply.clone();
        }
        Ok(Reply::Given(printed(&self.listing_now(repositories))))
    }

    fn host_version(&self) -> HostVersion {
        self.state()
            .host_version
            .clone()
            .unwrap_or_else(|| HostVersion::Named("1.0.0".to_string()))
    }

    fn confirm(&self, recipient: &str, keys: &[String]) -> Result<Reply, Unrun> {
        let call = Call::Confirm(recipient.to_string(), keys.to_vec());
        if let Some(unrun) = self.call(call) {
            return Err(unrun);
        }
        let scripted = keys
            .first()
            .and_then(|first| self.state().confirms.get(first).cloned());
        if let Some(reply) = scripted {
            return reply;
        }
        let mut state = self.state();
        let mut confirmed = Vec::new();
        for key in keys {
            let end_of = |entry: &Value| {
                entry["ends"]
                    .as_array()
                    .and_then(|ends| ends.iter().find(|end| end["delivery"] == key.as_str()))
                    .cloned()
            };
            let Some(end) = state.places.iter().find_map(end_of) else {
                return Ok(Reply::Refused(format!(
                    "the delivery key {key} was not confirmed as {recipient}: \
                     no delivery is under it"
                )));
            };
            let pending = |end: &Value| {
                end["pending_for"]
                    .as_array()
                    .is_some_and(|pending| pending.iter().any(|name| name == recipient))
            };
            let before = !pending(&end);
            // A confirm of a numbered key moves the recipient's position to
            // its number, delivering each end at or before it; one of a key
            // with no number delivers that end alone.
            let delivered: Box<dyn Fn(&Value) -> bool> = match end["number"].as_u64() {
                Some(number) => {
                    let position = state.positions.entry(recipient.to_string()).or_default();
                    *position = (*position).max(number);
                    let position = *position;
                    Box::new(move |end: &Value| {
                        end["number"].as_u64().is_some_and(|n| n <= position)
                    })
                }
                None => Box::new(|end: &Value| end["delivery"] == key.as_str()),
            };
            for entry in &mut state.places {
                for end in entry["ends"].as_array_mut().into_iter().flatten() {
                    if !delivered(end) {
                        continue;
                    }
                    if let Some(pending) = end["pending_for"].as_array_mut() {
                        pending.retain(|name| name != recipient);
                    }
                }
            }
            // A record pending for nobody is removed, as the settle after
            // would remove it.
            state.places.retain_mut(|entry| {
                if entry["phase"].get("tidied").is_none() {
                    return true;
                }
                let pending = pending_of(entry);
                if pending.is_empty() {
                    return false;
                }
                entry["phase"]["tidied"]["pending_for"] = json!(pending);
                true
            });
            confirmed.push(json!({ "key": key, "at": "2026-11-09T12:00:00Z", "before": before }));
        }
        Ok(Reply::Given(printed(&json!({ "confirmed": confirmed }))))
    }

    fn status_of(&self, place: &str) -> Result<Reply, Unrun> {
        let call = Call::StatusOf(place.to_string());
        if let Some(unrun) = self.call(call) {
            return Err(unrun);
        }
        if let Some(reply) = self.state().statuses.get(place) {
            return reply.clone();
        }
        let host = self.state().host.clone();
        match self.entry(place) {
            Some(entry) => Ok(Reply::Given(printed(
                &json!({ "status": { "places": [entry], "host": host } }),
            ))),
            None => Ok(Reply::Refused(format!(
                "no place {place} stands on this host"
            ))),
        }
    }
}

/// The runner's clones, as a test sets them: each address with how it is
/// kept and the drive that names it, `home` but where a test names
/// another, and each drive's `cloud_id` where a test sets one.
#[derive(Default)]
pub struct FakeClones {
    kept: RefCell<Vec<(String, Keeping, String)>>,
    cloud_ids: RefCell<BTreeMap<String, String>>,
    /// Each drive, by its name, with the cloud drive it took at the last
    /// read of the registered layer over the fake's drives.
    taken: RefCell<BTreeMap<String, String>>,
}

impl FakeClones {
    /// The drive `drive` naming the drive in the cloud `id`, or none, as
    /// a configuration read at a later pass would.
    pub fn cloud_id(&self, drive: &str, id: Option<&str>) {
        let mut cloud_ids = self.cloud_ids.borrow_mut();
        match id {
            Some(id) => cloud_ids.insert(drive.to_string(), id.to_string()),
            None => cloud_ids.remove(drive),
        };
    }

    /// Reads the registered layer `registered` over the fake's drives, as
    /// a pass's configuration reads it, through the runner's own read:
    /// each drive that names no `cloud_id` takes the cloud drive the read
    /// gives it, kept until the next read.
    pub fn read_registered(&self, registered: &Registered) {
        let mut drives: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (address, keeping, drive) in self.kept.borrow().iter() {
            if matches!(keeping, Keeping::Ready(_) | Keeping::NotYet) {
                drives
                    .entry(drive.clone())
                    .or_default()
                    .push(format!("{address:?}"));
            }
        }
        let cloud_ids = self.cloud_ids.borrow();
        let mut text = String::from("accounts = {}\n");
        for (drive, addresses) in &drives {
            text += &format!(
                "[accounts.own.drives.{drive}]\nrepositories = [{}]\n",
                addresses.join(", ")
            );
            if let Some(id) = cloud_ids.get(drive) {
                text += &format!("cloud_id = {id:?}\n");
            }
        }
        if !drives.is_empty() {
            text = text.replacen("accounts = {}\n", "", 1);
        }
        let config =
            boomdrive::config::parse(&text, Path::new("/bench/config.toml"), Path::new("/bench"))
                .expect("the fake's drives read as a configuration");
        let config = registered::over(config, registered);
        *self.taken.borrow_mut() = config
            .configured_drives()
            .filter_map(|drive| {
                drive
                    .registered_cloud_id
                    .clone()
                    .map(|id| (drive.name.clone(), id))
            })
            .collect();
    }

    /// `address` named, its clone made in `container`, which is made
    /// where it is not there, so a launch finds the clone again.
    pub fn ready(&self, address: &str, container: &Path) {
        self.ready_in(address, container, "home");
    }

    /// `address` named by the drive `drive`, its clone made in
    /// `container`, as [`FakeClones::ready`] makes one.
    pub fn ready_in(&self, address: &str, container: &Path, drive: &str) {
        fs::create_dir_all(container).expect("the clone's container");
        self.keep(address, Keeping::Ready(container.to_path_buf()), drive);
    }

    /// `address` named, its clone not yet made.
    pub fn not_yet(&self, address: &str) {
        self.not_yet_in(address, "home");
    }

    /// `address` named by the drive `drive`, its clone not yet made, as
    /// [`FakeClones::not_yet`] names one.
    pub fn not_yet_in(&self, address: &str, drive: &str) {
        self.keep(address, Keeping::NotYet, drive);
    }

    /// `address` named no more, as a configuration that drops it: a clone
    /// made stands, dropped, in its container, and one not made is gone.
    pub fn drop_named(&self, address: &str) {
        match self.keeping(address) {
            Keeping::Ready(container) | Keeping::Dropped(container) => {
                self.keep(address, Keeping::Dropped(container), "home")
            }
            Keeping::NotYet | Keeping::NotNamed => self.gone(address),
        }
    }

    /// `address` neither named nor with a clone, as one dropped and then
    /// removed.
    pub fn gone(&self, address: &str) {
        let mut kept = self.kept.borrow_mut();
        kept.retain(|(named, _, _)| !named.eq_ignore_ascii_case(address));
    }

    fn keep(&self, address: &str, keeping: Keeping, drive: &str) {
        let mut kept = self.kept.borrow_mut();
        kept.retain(|(named, _, _)| !named.eq_ignore_ascii_case(address));
        kept.push((address.to_string(), keeping, drive.to_string()));
    }
}

impl Clones for FakeClones {
    fn keeping(&self, address: &str) -> Keeping {
        let kept = self.kept.borrow();
        kept.iter()
            .find(|(named, _, _)| named.eq_ignore_ascii_case(address))
            .map_or(Keeping::NotNamed, |(_, keeping, _)| keeping.clone())
    }

    fn made(&self) -> Vec<String> {
        let kept = self.kept.borrow();
        kept.iter()
            .filter(|(_, keeping, _)| matches!(keeping, Keeping::Ready(_)))
            .map(|(address, _, _)| address.clone())
            .collect()
    }

    fn dropped(&self) -> Vec<String> {
        let kept = self.kept.borrow();
        kept.iter()
            .filter(|(_, keeping, _)| matches!(keeping, Keeping::Dropped(_)))
            .map(|(address, _, _)| address.clone())
            .collect()
    }

    /// Each drive with its addresses made, in the order set: an address
    /// not yet made or dropped is in none, and no drive is given with
    /// none.
    fn drives(&self) -> BTreeMap<String, Vec<KeptRepository>> {
        let kept = self.kept.borrow();
        let mut drives: BTreeMap<String, Vec<KeptRepository>> = BTreeMap::new();
        for (address, keeping, drive) in kept.iter() {
            if let Keeping::Ready(container) = keeping {
                drives
                    .entry(drive.clone())
                    .or_default()
                    .push(KeptRepository {
                        address: address.clone(),
                        container_dir: container.to_string_lossy().into_owned(),
                    });
            }
        }
        drives
    }

    /// Each address whose clone stands, ready or dropped, with its
    /// container, in the order set.
    fn containers(&self) -> Vec<(String, PathBuf)> {
        let kept = self.kept.borrow();
        kept.iter()
            .filter_map(|(address, keeping, _)| match keeping {
                Keeping::Ready(container) | Keeping::Dropped(container) => {
                    Some((address.clone(), container.clone()))
                }
                _ => None,
            })
            .collect()
    }

    /// The drive that names `address`, where it is named, with the
    /// `cloud_id` set for it, else the cloud drive it took at the last read
    /// of the registered layer: a dropped address is in no drive.
    fn drive_of(&self, address: &str) -> Option<ConfiguredDrive> {
        let kept = self.kept.borrow();
        let (_, _, drive) = kept.iter().find(|(named, keeping, _)| {
            named.eq_ignore_ascii_case(address)
                && matches!(keeping, Keeping::Ready(_) | Keeping::NotYet)
        })?;
        let cloud_id = match self.cloud_ids.borrow().get(drive) {
            Some(id) => Some(id.clone()),
            None => self.taken.borrow().get(drive).cloned(),
        };
        Some(ConfiguredDrive {
            name: drive.clone(),
            cloud_id,
        })
    }

    /// Each drive that an address set names, whatever its keeping, in the
    /// order set, then each other drive a test set a `cloud_id` for, each
    /// with the `cloud_id` set for it, else the cloud drive it took at the
    /// last read of the registered layer.
    fn configured(&self) -> Vec<ConfiguredDrive> {
        let kept = self.kept.borrow();
        let cloud_ids = self.cloud_ids.borrow();
        let taken = self.taken.borrow();
        let mut names: Vec<String> = Vec::new();
        for drive in kept
            .iter()
            .map(|(_, _, drive)| drive)
            .chain(cloud_ids.keys())
        {
            if !names.contains(drive) {
                names.push(drive.clone());
            }
        }
        names
            .into_iter()
            .map(|name| ConfiguredDrive {
                cloud_id: cloud_ids.get(&name).or_else(|| taken.get(&name)).cloned(),
                name,
            })
            .collect()
    }
}

/// The tools' versions: each `<tool> 1.0.0`, but as a test names one.
#[derive(Default)]
pub struct FakeTools {
    read: RefCell<BTreeMap<String, ToolVersion>>,
}

impl FakeTools {
    /// `tool` read as missing, as when it could not run.
    pub fn missing(&self, tool: &str) {
        self.reads(
            tool,
            ToolVersion::Missing(format!("{tool} could not run: not found")),
        );
    }

    /// `tool`'s `--version` read as printing `line` first.
    pub fn prints(&self, tool: &str, line: &str) {
        self.reads(tool, ToolVersion::Printed(line.to_string()));
    }

    /// `tool`'s version read as `version`.
    pub fn reads(&self, tool: &str, version: ToolVersion) {
        self.read.borrow_mut().insert(tool.to_string(), version);
    }
}

impl Tools for FakeTools {
    fn version(&self, tool: &str) -> ToolVersion {
        match self.read.borrow().get(tool) {
            Some(version) => version.clone(),
            None => ToolVersion::Printed(format!("{tool} 1.0.0")),
        }
    }
}

/// The label of the part a bench's passes are of, but where a test names
/// another.
pub const PART: &str = "home";

/// A host for control passes: a fake Flume, a stub `sluice`, a stub
/// `flume` that relays and the terminals relayed through it, clones and tools, each
/// clone's lock, the one report file, and a data directory of its own,
/// which keeps [`KEPT`] with its clone's container made.
pub struct Bench {
    /// Dropped first, so every terminal's thread ends before the stubs
    /// and the data directory go.
    pub relays: Relays,
    relay_lines: Arc<Mutex<Vec<String>>>,
    /// The stub `flume` the terminals relay through.
    pub flume_relay: RelayStub,
    pub dir: TempDir,
    pub flume: FakeFlume,
    pub sluice: FakeSluice,
    /// git, for an inbox read from a clone: a test that names an inbox
    /// sets the scratch host's.
    pub git: Git,
    pub clones: FakeClones,
    pub tools: FakeTools,
    /// Each clone's lock, as the keeper and the launches take it.
    pub locks: Arc<Locks>,
    /// The one report file every part's pass keeps its share of.
    pub report_file: ReportFile,
    /// Whether the last pull was read, kept across the bench's passes as
    /// a part's thread keeps it.
    reach: Reach,
    /// What was last said of Flume's version, kept across the bench's
    /// passes as the loop keeps it.
    least: Least,
    /// The host's attachments, in a scratch accounts folder of the
    /// bench's own, missing until a test attaches the host
    /// ([`Bench::attach`]).
    pub attachments: Attachments,
    /// What was last said of each drive whose `cloud_id` no attachment
    /// names, kept across the bench's passes as a part's thread keeps it.
    unattached: Unattached,
    elsewhere: Elsewhere,
    notices: Notices,
    events: Receiver<Event>,
    /// Each wait the runner's pause was asked for, and whether the runner
    /// reads as stopped.
    pub pauses: Arc<Pauses>,
    /// The runner's pause the bench's carriers take, over `pauses`.
    pause: Box<dyn Fn(Duration) -> bool + Send + Sync>,
    /// The runner's children, which the terminals' relays and the stub
    /// programs run through, dropped last.
    pub children: owned::Owned,
}

/// The runner's pause as a bench gives it: each wait recorded and none
/// waited, so no test waits in real time
/// (a-gate-test-asserts-no-real-time-bound), and the runner read as
/// running until a test stops it.
#[derive(Debug, Default)]
pub struct Pauses {
    waits: Mutex<Vec<Duration>>,
    stopped: AtomicBool,
}

impl Pauses {
    /// Records `wait`, waits none of it, and says whether the runner is
    /// still running.
    fn pause(&self, wait: Duration) -> bool {
        self.waits.lock().expect("the waits").push(wait);
        !self.stopped.load(Ordering::SeqCst)
    }

    /// Each wait asked, in order.
    pub fn waits(&self) -> Vec<Duration> {
        self.waits.lock().expect("the waits").clone()
    }

    /// The runner read as stopped during each wait from now, or running
    /// again.
    pub fn stopped(&self, stopped: bool) {
        self.stopped.store(stopped, Ordering::SeqCst);
    }
}

impl Bench {
    pub fn new() -> Bench {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let children = owned::Owned::new(&dir.path().join("runner"));
        let (events, received) = mpsc::channel();
        let flume_relay = RelayStub::new();
        let relay_lines = Arc::new(Mutex::new(Vec::new()));
        let said = Arc::clone(&relay_lines);
        let relays = Relays::new(
            flume::Cli::new(flume_relay.program(), children.run()),
            children.on_edge(),
            move |line| {
                said.lock().expect("the relay's lines").push(line);
            },
        );
        let report_file = ReportFile::new(&report::control_dir(&dir.path().join("data")));
        let pauses = Arc::new(Pauses::default());
        let paused = Arc::clone(&pauses);
        let attachments = Attachments::At(dir.path().join("accounts"));
        let bench = Bench {
            relays,
            relay_lines,
            flume_relay,
            dir,
            flume: FakeFlume::new(),
            sluice: FakeSluice::new(),
            git: Git::new(children.run(), Vec::new()),
            clones: FakeClones::default(),
            tools: FakeTools::default(),
            locks: Arc::new(Locks::new()),
            report_file,
            reach: Reach::default(),
            least: Least::default(),
            attachments,
            unattached: Unattached::default(),
            elsewhere: Elsewhere::default(),
            notices: Notices::new(events),
            events: received,
            pauses,
            pause: Box::new(move |wait| paused.pause(wait)),
            children,
        };
        let container = bench.container(KEPT);
        fs::create_dir_all(&container).expect("the clone's container");
        bench.clones.ready(KEPT, &container);
        bench
    }

    /// The data directory.
    pub fn data(&self) -> PathBuf {
        self.dir.path().join("data")
    }

    /// The runner's child call, which a tool's command line the bench
    /// runs is given.
    pub fn run(&self) -> Arc<dyn weir_resident::children::Run> {
        self.children.run()
    }

    /// The control directory, `<data>/control`.
    pub fn control_dir(&self) -> PathBuf {
        report::control_dir(&self.data())
    }

    /// The report file.
    pub fn report_file(&self) -> PathBuf {
        self.report_file.path().to_path_buf()
    }

    /// The container `address`'s clone is made in.
    pub fn container(&self, address: &str) -> PathBuf {
        self.data().join("repositories").join(address)
    }

    /// Attaches the host to `drives` for `account`: its `host.toml` in the
    /// bench's accounts folder, written by weir's own write.
    pub fn attach(&self, account: &str, drives: &[&str]) {
        let folder = self
            .attachments
            .folder()
            .expect("the bench's accounts folder");
        attach(&folder, account, drives);
    }

    /// Attaches the host to `drives` for `account`, each an id with its
    /// name, where it has one, its `host.toml` registering to each drive
    /// id of `registered` its addresses, as flume host writes the table.
    pub fn attach_registered(
        &self,
        account: &str,
        drives: &[(&str, Option<&str>)],
        registered: &[(&str, &[&str])],
    ) {
        let folder = self
            .attachments
            .folder()
            .expect("the bench's accounts folder");
        attach_registered(&folder, account, drives, registered);
    }

    /// A keeping pass's read of the registered layer over the bench's
    /// drives, as the host's attachments stand now: each drive that names
    /// no `cloud_id` takes the cloud drive it gives, until the next read.
    pub fn read_registered(&self) {
        self.clones.read_registered(&self.attachments.registered());
    }

    /// Attaches the host to `drives` for `account`, each an id with its
    /// name in the cloud, as [`Bench::attach`] does.
    pub fn attach_named(&self, account: &str, drives: &[(&str, &str)]) {
        let folder = self
            .attachments
            .folder()
            .expect("the bench's accounts folder");
        let drives: Vec<(&str, Option<&str>)> =
            drives.iter().map(|(id, name)| (*id, Some(*name))).collect();
        attach_named(&folder, account, &drives);
    }

    /// One control pass against `plane` over the fake Flume, and the lines
    /// it said.
    pub fn pass(&self, plane: &mut Fake) -> (Passed, Vec<String>) {
        self.pass_over(&self.flume, plane)
    }

    /// One control pass against `plane` over `flume`, and the lines it
    /// said.
    pub fn pass_over(&self, flume: &dyn Flume, plane: &mut Fake) -> (Passed, Vec<String>) {
        self.pass_of(PART, flume, plane)
    }

    /// One control pass of the part `label`, whose control plane is
    /// `plane`, over `flume`, waiting for every command it starts, as `run
    /// --once`'s does, and the lines it said.
    pub fn pass_of(
        &self,
        label: &str,
        flume: &dyn Flume,
        plane: &mut dyn ControlPlane,
    ) -> (Passed, Vec<String>) {
        let control_dir = self.control_dir();
        let carrier = self.carrier(label, flume, &self.sluice, &control_dir);
        let mut lines = Vec::new();
        let passed = carrier.pass(plane, &mut |line| lines.push(line));
        (passed, lines)
    }

    /// The carrier of the part `label` over `flume` and `sluice`, its
    /// briefs under `control_dir`.
    pub fn carrier<'a>(
        &'a self,
        label: &'a str,
        flume: &'a dyn Flume,
        sluice: &'a dyn Sluice,
        control_dir: &'a Path,
    ) -> Carrier<'a> {
        Carrier {
            build: BUILD,
            label,
            flume,
            sluice,
            git: &self.git,
            clones: &self.clones,
            tools: &self.tools,
            notices: &self.notices,
            control_dir,
            report: &self.report_file,
            locks: &self.locks,
            relays: &self.relays,
            reach: &self.reach,
            least: &self.least,
            attachments: &self.attachments,
            unattached: &self.unattached,
            elsewhere: &self.elsewhere,
            pause: self.pause(),
        }
    }

    /// The runner's pause, over [`Bench::pauses`].
    pub fn pause(&self) -> boomdrive::hands::Pause<'_> {
        &*self.pause
    }

    /// The report the file holds.
    pub fn report(&self) -> Report {
        report::read(&self.report_file())
            .expect("the report file reads")
            .expect("the report file is there")
    }

    /// Each line the terminals said, in order.
    pub fn relay_lines(&self) -> Vec<String> {
        self.relay_lines.lock().expect("the relay's lines").clone()
    }

    /// Each repository the keeper was told of a landing on since last
    /// asked.
    pub fn landings(&self) -> Vec<String> {
        self.events
            .try_iter()
            .filter_map(|event| match event {
                Event::Landed(address) => Some(address.to_string()),
                Event::Stop => None,
            })
            .collect()
    }
}

/// An offer `id` of a `change` named `name` in [`KEPT`] under lease 1 with
/// no expiry, giving nothing more.
pub fn offer(id: &str, name: &str) -> Offer {
    Offer {
        id: Id::new(id),
        lease: Lease {
            number: 1,
            expires: None,
        },
        launch: Launch {
            repository: KEPT.to_string(),
            kind: "change".to_string(),
            name: name.to_string(),
            base: None,
            brief: None,
            stream: None,
            priority: None,
            intent: None,
            recipients: Vec::new(),
            holds: Vec::new(),
            hold_submission: false,
            after: Vec::new(),
            agent_settings: Vec::new(),
        },
    }
}

/// An offer of a launch with every field: `change` named `a` in
/// `example/crew` on `bolt/x`.
pub fn every_field(id: &str) -> Offer {
    let mut offer = offer(id, "a");
    offer.launch = Launch {
        repository: "example/crew".to_string(),
        kind: "change".to_string(),
        name: "a".to_string(),
        base: Some("bolt/x".to_string()),
        brief: Some("Parse the input.\n\nAs words.".to_string()),
        stream: Some("home".to_string()),
        priority: Some(4),
        intent: Some("home/x".to_string()),
        recipients: vec!["home/planner".to_string()],
        holds: vec![Hold {
            stage: "code".to_string(),
            words: "the user reads the design".to_string(),
        }],
        hold_submission: true,
        after: Vec::new(),
        agent_settings: vec![AgentSetting {
            field: "model".to_string(),
            value: "opus".to_string(),
        }],
    };
    offer
}

/// An act `id` on launch `launch`, under lease 1.
pub fn act(id: &str, launch: &str, what: ActSort) -> Want {
    Want::Act(boomdrive_control::Act {
        id: Id::new(id),
        launch: Id::new(launch),
        lease: 1,
        what,
    })
}

/// A preview `id` of `branch` at `revision` in [`KEPT`], marked `done`
/// or not, under lease 1 with no expiry.
pub fn preview(id: &str, branch: &str, revision: &str, done: bool) -> Want {
    Want::Preview(Preview {
        id: Id::new(id),
        lease: Lease {
            number: 1,
            expires: None,
        },
        repository: KEPT.to_string(),
        branch: branch.to_string(),
        revision: revision.to_string(),
        done,
    })
}

/// The stub's program. Each call claims its number `<n>` by making the
/// folder `claim-<n>`, so calls made side by side never share one, and
/// writes its arguments, NUL-terminated, to `call-<n>`, whole once there, so a test that reads the calls while the
/// runner runs never reads one half written. It writes whether
/// `FLUME_RECIPIENT` was set to `recipient-<n>`, and the brief its
/// `--brief-file` names to `brief-<n>`. It then prints the
/// fixture `<what>.stdout` names, or, once it has run a `launch`, the
/// one `<what>.launched` names where the test wrote one, and exits with
/// `<what>.exit`'s status, each where the test wrote one, `<what>` being
/// its command, or `status-of` for `status` with a place. A `launch` it
/// runs leaves the file `launched`.
const STUB: &str = r#"#!/bin/sh
dir=$(dirname "$0")
n=1
while ! mkdir "$dir/claim-$n" 2>/dev/null; do n=$((n + 1)); done
for arg in "$@"; do printf '%s\0' "$arg"; done > "$dir/call-$n.part"
mv "$dir/call-$n.part" "$dir/call-$n"
if [ "${FLUME_RECIPIENT+set}" = set ]; then echo set; else echo unset; fi > "$dir/recipient-$n"
previous=
for arg in "$@"; do
  if [ "$previous" = --brief-file ]; then cp "$arg" "$dir/brief-$n"; fi
  previous=$arg
done
what=$2
if [ "$what" = status ] && [ $# -gt 2 ]; then what=status-of; fi
answer="$dir/$what.stdout"
if [ -e "$dir/launched" ] && [ -e "$dir/$what.launched" ]; then answer="$dir/$what.launched"; fi
if [ -e "$answer" ]; then cat "$(cat "$answer")"; fi
if [ "$what" = launch ]; then : > "$dir/launched"; fi
if [ -e "$dir/$what.exit" ]; then exit "$(cat "$dir/$what.exit")"; fi
exit 0
"#;

/// A stub `flume` in a temporary directory of its own, answering each
/// command as the test wrote it, or, once it has run a `launch`, as the
/// test wrote it for then.
pub struct Stub {
    pub dir: TempDir,
}

impl Stub {
    /// A stub not yet written: its program is not there.
    pub fn absent() -> Stub {
        Stub {
            dir: tempfile::tempdir().expect("a temporary directory"),
        }
    }

    /// A stub answering `status` with `status.json`.
    pub fn new() -> Stub {
        let stub = Stub::absent();
        stub.write();
        stub.answers("status", "status.json", 0);
        stub
    }

    /// Writes the stub's program.
    pub fn write(&self) {
        let program = self.program();
        fs::write(&program, STUB).expect("the stub");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("its mode");
    }

    pub fn program(&self) -> PathBuf {
        self.dir.path().join("flume")
    }

    /// `what`, a command or `status-of`, answered with the fixture `name`
    /// and the exit `exit`.
    pub fn answers(&self, what: &str, name: &str, exit: i32) {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/flume-0.4.1")
            .join(name);
        self.answers_from(what, &fixture, exit);
    }

    /// `what`, a command or `status-of`, answered with the file `answer`
    /// and the exit `exit`, from now on, whether a `launch` has run or not.
    fn answers_from(&self, what: &str, answer: &Path, exit: i32) {
        let dir = self.dir.path();
        self.answers_as_before_a_launch(what);
        fs::write(
            dir.join(format!("{what}.stdout")),
            answer.to_string_lossy().as_bytes(),
        )
        .expect("the stub's answer");
        fs::write(dir.join(format!("{what}.exit")), exit.to_string()).expect("the stub's exit");
    }

    /// A file of the stub's, as it wrote it.
    pub fn read(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.dir.path().join(name)).ok()
    }

    /// The arguments of every call, in order.
    pub fn calls(&self) -> Vec<Vec<String>> {
        (1..)
            .map_while(|n| self.read(&format!("call-{n}")))
            .map(|call| call.split_terminator('\0').map(str::to_string).collect())
            .collect()
    }

    /// `what`, a command or `status-of`, answered with `text` and the exit
    /// `exit`, from now on, whether a `launch` has run or not.
    pub fn answers_text(&self, what: &str, text: &str, exit: i32) {
        let dir = self.dir.path();
        self.answers_as_before_a_launch(what);
        let file = dir.join(format!("{what}.answer"));
        fs::write(&file, text).expect("the stub's answer");
        fs::write(
            dir.join(format!("{what}.stdout")),
            file.to_string_lossy().as_bytes(),
        )
        .expect("the stub's answer");
        fs::write(dir.join(format!("{what}.exit")), exit.to_string()).expect("the stub's exit");
    }

    /// `what`, a command or `status-of`, answered with `text` once the stub
    /// has run a `launch`, and as before until then; a later `answers` or
    /// `answers_text` of `what` replaces it.
    pub fn answers_once_launched(&self, what: &str, text: &str) {
        let dir = self.dir.path();
        let file = dir.join(format!("{what}.launched-answer"));
        fs::write(&file, text).expect("the stub's answer");
        fs::write(
            dir.join(format!("{what}.launched")),
            file.to_string_lossy().as_bytes(),
        )
        .expect("the stub's answer");
    }

    /// `what` answered alike before and after a `launch`: no answer for
    /// once launched stands.
    fn answers_as_before_a_launch(&self, what: &str) {
        let _ = fs::remove_file(self.dir.path().join(format!("{what}.launched")));
    }

    /// The number of the first call whose command, after `--json`, is
    /// `what`, counting from 1.
    pub fn call_of(&self, what: &str) -> Option<usize> {
        self.calls()
            .iter()
            .position(|call| call.get(1).map(String::as_str) == Some(what))
            .map(|n| n + 1)
    }
}

/// The stub `sluice`'s program. Each call claims its number as the stub
/// `flume`'s does, and writes its arguments, NUL-terminated, to
/// `call-<n>`, whole once there, and the directory it ran in to `dir-<n>`.
/// Where the test wrote `<what>.wait`, it waits, as sluice's ask of a
/// preview waits at the host's bound, until it is sent SIGINT, then says
/// it stopped on standard error and exits 130 with no document, as sluice
/// does; its wait is a `sleep` it awaits, so its trap runs at once, and
/// which it ends. Otherwise it prints the file `<what>.stdout` names,
/// writes `<what>.stderr` on standard error, and exits with
/// `<what>.exit`'s status, each where the test wrote one, `<what>` being
/// its command, or `<command>@<branch>`, each `/` of the branch written
/// `%`, where the call names `--branch <branch>` and the test wrote
/// `<command>@<branch>.stdout`.
/// sluice held in memory, scripted as the stub `sluice` is and answering
/// as it would, each answer read by `sluice::read`, as `sluice::Cli` reads
/// sluice's output, with no process: what a bench's passes ask of sluice.
/// A preview it is told waits is answered as the Cli answers sluice held
/// at the host's bound once its patience ends it. The Cli's own running
/// of sluice, its patience and its interrupt among it, is tests/sluice.rs's,
/// over the stub.
#[derive(Default)]
pub struct FakeSluice {
    state: Mutex<SluiceState>,
    called: Arc<AtomicUsize>,
}

#[derive(Default)]
struct SluiceState {
    stdout: BTreeMap<String, String>,
    stderr: BTreeMap<String, String>,
    exits: BTreeMap<String, i32>,
    waits: BTreeSet<String>,
    calls: Vec<(Vec<String>, PathBuf)>,
    unrun: Option<String>,
}

impl FakeSluice {
    pub fn new() -> FakeSluice {
        FakeSluice::default()
    }

    fn state(&self) -> std::sync::MutexGuard<'_, SluiceState> {
        self.state.lock().expect("the fake sluice")
    }

    /// `what` answered with sluice 0.61.1's fixture `name` and `exit`.
    pub fn answers(&self, what: &str, name: &str, exit: i32) {
        self.answers_text(what, &sluice_fixture(name), exit);
    }

    /// `what` answered with sluice 0.74.3's preview fixture `name` and
    /// `exit`.
    pub fn answers_preview(&self, what: &str, name: &str, exit: i32) {
        self.answers_text(what, &preview_fixture(name), exit);
    }

    /// `what` answered with `text` on standard output and `exit`.
    pub fn answers_text(&self, what: &str, text: &str, exit: i32) {
        let mut state = self.state();
        state.stdout.insert(what.to_string(), text.to_string());
        state.exits.insert(what.to_string(), exit);
    }

    /// `what` on `branch` answered with `text` and `exit`.
    pub fn answers_on(&self, what: &str, branch: &str, text: &str, exit: i32) {
        self.answers_text(&format!("{what}@{}", branch.replace('/', "%")), text, exit);
    }

    /// `what` held, as sluice holds a preview at the host's bound.
    pub fn waits(&self, what: &str) {
        self.state().waits.insert(what.to_string());
    }

    /// `what` held no more.
    pub fn waits_no_more(&self, what: &str) {
        self.state().waits.remove(what);
    }

    /// `what` saying `words` on standard error.
    pub fn says(&self, what: &str, words: &str) {
        self.state()
            .stderr
            .insert(what.to_string(), words.to_string());
    }

    /// Each call's arguments, in order.
    pub fn calls(&self) -> Vec<Vec<String>> {
        self.state()
            .calls
            .iter()
            .map(|(args, _)| args.clone())
            .collect()
    }

    /// The folder the `n`th call ran in, from 1, as `pwd -P` gives it.
    pub fn dir_of(&self, n: usize) -> Option<PathBuf> {
        let state = self.state();
        state
            .calls
            .get(n.checked_sub(1)?)
            .map(|(_, dir)| dir.clone())
    }

    /// How many calls were made, read where a test waits on them.
    pub fn called(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.called)
    }

    /// Every call answered as a sluice that cannot be run is, with
    /// `words`.
    pub fn unrun(&self, words: &str) {
        self.state().unrun = Some(words.to_string());
    }

    /// Every call answered again.
    pub fn run(&self) {
        self.state().unrun = None;
    }

    /// The output the stub would give `args` run in `dir`, and whether it
    /// is held.
    fn answer(&self, dir: &Path, args: &[&str]) -> Result<(Output, bool), sluice::Unrun> {
        let mut state = self.state();
        let ran = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
        state
            .calls
            .push((args.iter().map(|arg| arg.to_string()).collect(), ran));
        self.called.fetch_add(1, Ordering::SeqCst);
        if let Some(words) = &state.unrun {
            return Err(sluice::Unrun(words.clone()));
        }
        let mut what = args[0].to_string();
        if args.get(2) == Some(&"--branch") {
            let on = format!("{what}@{}", args[3].replace('/', "%"));
            if state.stdout.contains_key(&on) {
                what = on;
            }
        }
        let held = state.waits.contains(&what);
        let output = Output {
            status: std::process::ExitStatus::from_raw(
                state.exits.get(&what).copied().unwrap_or(0) << 8,
            ),
            stdout: state
                .stdout
                .get(&what)
                .cloned()
                .unwrap_or_default()
                .into_bytes(),
            stderr: state
                .stderr
                .get(&what)
                .cloned()
                .unwrap_or_default()
                .into_bytes(),
        };
        Ok((output, held))
    }
}

impl Sluice for FakeSluice {
    fn entry(
        &self,
        container_dir: &Path,
        id: &str,
        branch: &str,
    ) -> Result<sluice::Reply, sluice::Unrun> {
        let (output, _) =
            self.answer(container_dir, &["status", id, "--branch", branch, "--json"])?;
        sluice::read(&output)
    }

    fn preview(
        &self,
        container_dir: &Path,
        branch: &str,
        revision: &str,
    ) -> Result<sluice::Asked, sluice::Unrun> {
        let (output, held) =
            self.answer(container_dir, &["preview", branch, revision, "--json"])?;
        if held {
            return Ok(sluice::Asked::Waiting);
        }
        sluice::read(&output).map(sluice::Asked::Replied)
    }

    fn previews(&self, container_dir: &Path) -> Result<sluice::Reply, sluice::Unrun> {
        let (output, _) = self.answer(container_dir, &["previews", "--json"])?;
        sluice::read(&output)
    }

    fn release(&self, container_dir: &Path, name: &str) -> Result<sluice::Reply, sluice::Unrun> {
        let (output, _) = self.answer(container_dir, &["release", name, "--json"])?;
        sluice::read(&output)
    }
}

const SLUICE: &str = r#"#!/bin/sh
dir=$(dirname "$0")
n=1
while ! mkdir "$dir/claim-$n" 2>/dev/null; do n=$((n + 1)); done
for arg in "$@"; do printf '%s\0' "$arg"; done > "$dir/call-$n.part"
mv "$dir/call-$n.part" "$dir/call-$n"
pwd -P > "$dir/dir-$n"
what=$1
if [ "$3" = "--branch" ]; then
  on="$1@$(printf '%s' "$4" | tr / %)"
  if [ -e "$dir/$on.stdout" ]; then what=$on; fi
fi
if [ -e "$dir/$what.wait" ]; then
  sleep 60 </dev/null >/dev/null 2>&1 &
  sleeper=$!
  trap 'kill "$sleeper" 2>/dev/null; echo "stopped: preview/$3 waits; ask for it again to start it" >&2; exit 130' INT
  echo "waiting: the host is at its bound" >&2
  wait "$sleeper"
fi
if [ -e "$dir/$what.stdout" ]; then cat "$(cat "$dir/$what.stdout")"; fi
if [ -e "$dir/$what.stderr" ]; then cat "$dir/$what.stderr" >&2; fi
if [ -e "$dir/$what.exit" ]; then exit "$(cat "$dir/$what.exit")"; fi
exit 0
"#;

/// A stub `sluice` in a temporary directory of its own. Unscripted, it
/// prints nothing. A call that names `--branch <branch>` as its second
/// and third arguments is answered as its command on that branch where
/// the test scripted one, else as its command.
pub struct SluiceStub {
    /// The runner's children, which the stub runs through, dropped first.
    children: owned::Owned,
    pub dir: TempDir,
}

impl SluiceStub {
    pub fn new() -> SluiceStub {
        let stub = SluiceStub::absent();
        let program = stub.program();
        fs::write(&program, SLUICE).expect("the stub");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("its mode");
        stub
    }

    /// A stub not written: its program is not there.
    pub fn absent() -> SluiceStub {
        let dir = tempfile::tempdir().expect("a temporary directory");
        SluiceStub {
            children: owned::Owned::new(&dir.path().join("runner")),
            dir,
        }
    }

    pub fn program(&self) -> PathBuf {
        self.dir.path().join("sluice")
    }

    /// sluice's command line by the stub, run through the runner's
    /// children.
    pub fn cli(&self) -> sluice::Cli {
        sluice::Cli::new(self.program(), self.children.run(), self.children.on_edge())
    }

    /// `what`, a command, answered with sluice's fixture `name` and the
    /// exit `exit`.
    pub fn answers(&self, what: &str, name: &str, exit: i32) {
        self.answers_text(what, &sluice_fixture(name), exit);
    }

    /// `what`, a command, answered with sluice 0.74.3's fixture `name`,
    /// a preview's, and the exit `exit`.
    pub fn answers_preview(&self, what: &str, name: &str, exit: i32) {
        self.answers_text(what, &preview_fixture(name), exit);
    }

    /// `what`, a command, answered with `text` and the exit `exit`.
    pub fn answers_text(&self, what: &str, text: &str, exit: i32) {
        let dir = self.dir.path();
        let file = dir.join(format!("{what}.answer"));
        fs::write(&file, text).expect("the stub's answer");
        fs::write(
            dir.join(format!("{what}.stdout")),
            file.to_string_lossy().as_bytes(),
        )
        .expect("the stub's answer");
        fs::write(dir.join(format!("{what}.exit")), exit.to_string()).expect("the stub's exit");
    }

    /// `what`, a command, answered with `text` and the exit `exit` where
    /// it names `--branch <branch>`.
    pub fn answers_on(&self, what: &str, branch: &str, text: &str, exit: i32) {
        self.answers_text(&format!("{what}@{}", branch.replace('/', "%")), text, exit);
    }

    /// `what`, a command, waiting until it is interrupted, as sluice's ask
    /// of a preview waits at the host's bound.
    pub fn waits(&self, what: &str) {
        fs::write(self.dir.path().join(format!("{what}.wait")), "").expect("its wait");
    }

    /// `what`, a command, answering at once again.
    pub fn waits_no_more(&self, what: &str) {
        let _ = fs::remove_file(self.dir.path().join(format!("{what}.wait")));
    }

    /// `what`, a command, saying `words` on standard error.
    pub fn says(&self, what: &str, words: &str) {
        fs::write(self.dir.path().join(format!("{what}.stderr")), words).expect("its words");
    }

    /// The arguments of every call, in order.
    pub fn calls(&self) -> Vec<Vec<String>> {
        (1..)
            .map_while(|n| fs::read_to_string(self.dir.path().join(format!("call-{n}"))).ok())
            .map(|call| call.split_terminator('\0').map(str::to_string).collect())
            .collect()
    }

    /// The directory the `n`th call ran in, counting from 1.
    pub fn dir_of(&self, n: usize) -> Option<PathBuf> {
        let said = fs::read_to_string(self.dir.path().join(format!("dir-{n}"))).ok()?;
        Some(PathBuf::from(said.trim_end_matches('\n')))
    }
}

/// The stub `flume` that relays. Each run writes its arguments,
/// NUL-terminated, to `call-<n>`, whole once there, and whether
/// `FLUME_RECIPIENT` was set to `recipient-<n>`. Where the test wrote
/// `refuse`, it prints Flume's refusal with that file's text, a JSON
/// string, as its reason, and exits 1; where it wrote `usage`, it prints
/// that file's text on standard error and exits 2. Otherwise it
/// copies each line of its standard input to `input-<n>` as it comes, on
/// a background reader that holds none of its output, and marks
/// `closed-<n>` once its input has closed. It prints each file `out-<k>`
/// the test writes, in order of `k`, once. Once `closed-<n>` is there it
/// answers that its relay ended by its caller, and once the test writes
/// `gone` that it ended gone, and exits 0. Its place is its last
/// argument.
const RELAY: &str = r#"#!/bin/sh
dir=$(dirname "$0")
n=1
while ! mkdir "$dir/claim-$n" 2>/dev/null; do n=$((n + 1)); done
for arg in "$@"; do printf '%s\0' "$arg"; done > "$dir/call-$n.part"
mv "$dir/call-$n.part" "$dir/call-$n"
if [ "${FLUME_RECIPIENT+set}" = set ]; then echo set; else echo unset; fi > "$dir/recipient-$n"
if [ -e "$dir/refuse" ]; then
  printf '{"refused":{"refusal":{"reason":%s}}}\n' "$(cat "$dir/refuse")"
  exit 1
fi
if [ -e "$dir/usage" ]; then cat "$dir/usage" >&2; exit 2; fi
place=
for arg in "$@"; do place=$arg; done
if [ -e "$dir/linger" ]; then
  sleep 600 </dev/null >/dev/null 2>&1 &
  echo $! > "$dir/lingering-$n"
fi
exec 3<&0
{
  while IFS= read -r line; do printf '%s\n' "$line" >> "$dir/input-$n"; done
  : > "$dir/closed-$n"
} <&3 >/dev/null 2>&1 &
exec 3<&-
k=1
while :; do
  while [ -e "$dir/out-$k" ]; do cat "$dir/out-$k"; k=$((k + 1)); done
  if [ -e "$dir/closed-$n" ]; then ended=caller; break; fi
  if [ -e "$dir/gone" ]; then ended=gone; break; fi
  sleep 0.02
done
printf '{"relayed":{"place":"%s","agent":"code-1","ended":"%s"}}\n' "$place" "$ended"
exit 0
"#;

/// A stub `flume` that relays, in a temporary directory of its own.
/// Unscripted, it gives no screen, and ends at its input's close.
pub struct RelayStub {
    pub dir: TempDir,
}

impl RelayStub {
    pub fn new() -> RelayStub {
        let stub = RelayStub {
            dir: tempfile::tempdir().expect("a temporary directory"),
        };
        let program = stub.program();
        fs::write(&program, RELAY).expect("the stub");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("its mode");
        stub
    }

    pub fn program(&self) -> PathBuf {
        self.dir.path().join("flume")
    }

    /// The arguments of every run, in order.
    pub fn calls(&self) -> Vec<Vec<String>> {
        (1..)
            .map_while(|n| fs::read_to_string(self.dir.path().join(format!("call-{n}"))).ok())
            .map(|call| call.split_terminator('\0').map(str::to_string).collect())
            .collect()
    }

    /// Whether the `n`th run, counting from 1, had `FLUME_RECIPIENT` set:
    /// `set` or `unset`, or none where it never ran.
    pub fn recipient(&self, n: usize) -> Option<String> {
        let said = fs::read_to_string(self.dir.path().join(format!("recipient-{n}"))).ok()?;
        Some(said.trim_end().to_string())
    }

    /// Each line the `n`th run read on its standard input, as JSON.
    pub fn inputs(&self, n: usize) -> Vec<Value> {
        let read =
            fs::read_to_string(self.dir.path().join(format!("input-{n}"))).unwrap_or_default();
        read.lines()
            .map(|line| serde_json::from_str(line).expect("a line of JSON"))
            .collect()
    }

    /// Each run from now starts a process of its own that never ends, its
    /// pid in `lingering-<n>`.
    pub fn linger(&self) {
        fs::write(self.dir.path().join("linger"), "").expect("the stub's linger");
    }

    /// The pid of the process the `n`th run started, where it started one.
    pub fn lingering(&self, n: usize) -> Option<u32> {
        fs::read_to_string(self.dir.path().join(format!("lingering-{n}")))
            .ok()?
            .trim()
            .parse()
            .ok()
    }

    /// Whether the `n`th run's standard input has closed.
    pub fn closed(&self, n: usize) -> bool {
        self.dir.path().join(format!("closed-{n}")).exists()
    }

    /// `line` printed by the relay, after every line given before it.
    pub fn out(&self, line: &Value) {
        let k = (1..)
            .find(|k| !self.dir.path().join(format!("out-{k}")).exists())
            .expect("a free number");
        let part = self.dir.path().join(format!("out-{k}.part"));
        fs::write(&part, printed(line)).expect("the line");
        fs::rename(&part, self.dir.path().join(format!("out-{k}"))).expect("the line given");
    }

    /// Every relay refused from now on, with `words` as Flume's reason.
    pub fn refuse(&self, words: &str) {
        let reason = serde_json::to_string(words).expect("JSON");
        fs::write(self.dir.path().join("refuse"), reason).expect("the refusal");
    }

    /// Every relay answered with `words` on standard error and exit 2 from
    /// now on, as a Flume with no `relay` answers its usage error.
    pub fn usage(&self, words: &str) {
        fs::write(self.dir.path().join("usage"), words).expect("the usage error");
    }

    /// The agent's terminal gone: each relay running ends, gone.
    pub fn gone(&self) {
        fs::write(self.dir.path().join("gone"), "").expect("gone");
    }
}

/// The stub `systemd-creds`'s program, which says it is systemd 256's and
/// keeps nothing: each call writes its arguments, NUL-terminated, to
/// `call-<n>`, and every call but `--version` is refused. It stands
/// first on a binary's `PATH` wherever the hosted implementation may look
/// for the host's credential store, so that on Linux no real
/// `systemd-creds` runs, and a test sees that no key was kept. On macOS
/// the store is the keychain, which the scratch host's own `HOME` holds
/// none of.
const SYSTEMD_CREDS: &str = r#"#!/bin/sh
dir=$(dirname "$0")
n=1
while ! mkdir "$dir/claim-$n" 2>/dev/null; do n=$((n + 1)); done
for arg in "$@"; do printf '%s\0' "$arg"; done > "$dir/call-$n.part"
mv "$dir/call-$n.part" "$dir/call-$n"
if [ "$1" = "--version" ]; then
  printf 'systemd 256 (256-stub)\n'
  exit 0
fi
echo "the stub keeps no credential" >&2
exit 1
"#;

/// A stub `systemd-creds` in a temporary directory of its own.
pub struct CredsStub {
    pub dir: TempDir,
}

impl CredsStub {
    pub fn new() -> CredsStub {
        let stub = CredsStub {
            dir: tempfile::tempdir().expect("a temporary directory"),
        };
        let program = stub.dir.path().join("systemd-creds");
        fs::write(&program, SYSTEMD_CREDS).expect("the stub");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("its mode");
        stub
    }

    /// The arguments of every call, in order.
    pub fn calls(&self) -> Vec<Vec<String>> {
        (1..)
            .map_while(|n| fs::read_to_string(self.dir.path().join(format!("call-{n}"))).ok())
            .map(|call| call.split_terminator('\0').map(str::to_string).collect())
            .collect()
    }

    /// Whether any call but `--version` was made: a key kept or read.
    pub fn kept_or_read(&self) -> bool {
        self.calls()
            .iter()
            .any(|call| call.first().map(String::as_str) != Some("--version"))
    }
}

/// The stub `crew`: each call's arguments in `call-<n>`, exiting 0. It is
/// first on a binary's `PATH` wherever the runner carries crew's
/// implementation, which runs `crew _reported <label>` after a report, so
/// no test runs the host's own `crew`.
const CREW: &str = r#"#!/bin/sh
dir=$(dirname "$0")
n=1
while ! mkdir "$dir/claim-$n" 2>/dev/null; do n=$((n + 1)); done
for arg in "$@"; do printf '%s\0' "$arg"; done > "$dir/call-$n.part"
mv "$dir/call-$n.part" "$dir/call-$n"
exit 0
"#;

/// A stub `crew` in a temporary directory of its own.
pub struct CrewStub {
    pub dir: TempDir,
}

impl CrewStub {
    pub fn new() -> CrewStub {
        let stub = CrewStub {
            dir: tempfile::tempdir().expect("a temporary directory"),
        };
        let program = stub.dir.path().join("crew");
        fs::write(&program, CREW).expect("the stub");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("its mode");
        stub
    }

    /// The arguments of every call, in order.
    pub fn calls(&self) -> Vec<Vec<String>> {
        (1..)
            .map_while(|n| fs::read_to_string(self.dir.path().join(format!("call-{n}"))).ok())
            .map(|call| call.split_terminator('\0').map(str::to_string).collect())
            .collect()
    }
}

/// A fetch of one repository held until the test lets it go: an
/// upload-pack of the test's own, set as the scratch git configuration's
/// `remote.origin.uploadpack`, which, for that repository alone, waits
/// while a file the test makes is there, and runs git's own upload-pack
/// for every repository once it is gone.
pub struct HeldFetch {
    dir: TempDir,
}

impl HeldFetch {
    /// Sets the scratch git configuration `gitconfig` to hold the fetches
    /// of the repository `address`, `<owner>/<name>`, while
    /// [`HeldFetch::hold`] holds them.
    pub fn new(gitconfig: &Path, address: &str) -> HeldFetch {
        let held = HeldFetch {
            dir: tempfile::tempdir().expect("the upload-pack's directory"),
        };
        let script = held.dir.path().join("upload-pack");
        fs::write(
            &script,
            format!(
                "#!/bin/sh\n\
                 case \"$*\" in\n\
                 *'/{address}.git'*)\n\
                 \tif [ -e '{hold}' ]; then\n\
                 \t\ttouch '{waiting}'\n\
                 \t\twhile [ -e '{hold}' ]; do sleep 0.05; done\n\
                 \tfi ;;\n\
                 esac\n\
                 exec git upload-pack \"$@\"\n",
                hold = held.hold_file().display(),
                waiting = held.waiting_file().display(),
            ),
        )
        .expect("the upload-pack written");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755))
            .expect("the upload-pack made runnable");
        let mut config = fs::read_to_string(gitconfig).expect("the git configuration");
        config.push_str(&format!(
            "[remote \"origin\"]\n\tuploadpack = {}\n",
            script.display()
        ));
        fs::write(gitconfig, config).expect("the git configuration written");
        held
    }

    fn hold_file(&self) -> PathBuf {
        self.dir.path().join("hold")
    }

    fn waiting_file(&self) -> PathBuf {
        self.dir.path().join("waiting")
    }

    /// Holds every fetch of the repository from now on.
    pub fn hold(&self) {
        fs::write(self.hold_file(), "").expect("the hold made");
    }

    /// Waits until a fetch of the repository is held; panics where none
    /// is within `patience`.
    pub fn wait_held(&self, patience: std::time::Duration) {
        let deadline = std::time::Instant::now() + patience;
        while !self.waiting_file().exists() {
            assert!(
                std::time::Instant::now() < deadline,
                "no fetch held in time"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Lets every fetch held go on.
    pub fn let_go(&self) {
        let _ = fs::remove_file(self.hold_file());
    }
}

impl Drop for HeldFetch {
    fn drop(&mut self) {
        self.let_go();
    }
}

/// A stub flume host on a scratch socket: it answers each hello with the
/// runner's protocol, `flume_host::PROTOCOL`, and each `{"ask":"status"}`
/// and `{"ask":"subscribe"}` from the status answer of the stub `flume` in
/// `answers`, as the stub's `status` would print it, each document on one
/// line; a subscription is sent a new document each time that answer
/// changes. Each `{"ask":"repositories",…}` it answers `{"taken":true}`,
/// as flume host at Flume 0.45.0 does, or, told to refuse it, with an
/// `error` line of the test's words. It records each ask, and stops
/// serving when dropped.
pub struct StubHost {
    pub dir: TempDir,
    pub socket: PathBuf,
    asks: Arc<Mutex<Vec<String>>>,
    /// The words each repositories ask is refused with, where any.
    refusing: Arc<Mutex<Option<String>>>,
    answers: PathBuf,
    stop: Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl StubHost {
    /// A stub flume host on a socket in a scratch folder of its own,
    /// answering from the stub `flume` whose folder is `answers`.
    pub fn new(answers: &Path) -> StubHost {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let socket = dir.path().join("host.sock");
        StubHost::at(dir, socket, answers)
    }

    /// A stub flume host on the socket the runner finds under the scratch
    /// home `home`, flume's state folder made there, in a scratch folder
    /// named by `FLUME_USER_SCRATCH`, which the runner's environment must
    /// hold.
    pub fn under(home: &Path, answers: &Path) -> StubHost {
        let dir = tempfile::tempdir().expect("a temporary directory");
        fs::create_dir_all(home.join(".local/state/flume")).expect("flume's state folder");
        let socket = boomdrive::flume_host::socket_from(|name| match name {
            "HOME" => Some(home.as_os_str().to_os_string()),
            boomdrive::flume_host::USER_SCRATCH => Some(dir.path().as_os_str().to_os_string()),
            _ => None,
        })
        .expect("the socket");
        StubHost::at(dir, socket, answers)
    }

    fn at(dir: TempDir, socket: PathBuf, answers: &Path) -> StubHost {
        let mut host = StubHost {
            dir,
            socket,
            asks: Arc::new(Mutex::new(Vec::new())),
            refusing: Arc::new(Mutex::new(None)),
            answers: answers.to_path_buf(),
            stop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            thread: None,
        };
        host.start();
        host
    }

    /// Serves on the socket, as a flume host that starts again does.
    pub fn start(&mut self) {
        let listener =
            std::os::unix::net::UnixListener::bind(&self.socket).expect("the stub's socket");
        listener
            .set_nonblocking(true)
            .expect("a listener that does not block");
        self.stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (asks, refusing, stop, answers) = (
            Arc::clone(&self.asks),
            Arc::clone(&self.refusing),
            Arc::clone(&self.stop),
            self.answers.clone(),
        );
        self.thread = Some(std::thread::spawn(move || {
            std::thread::scope(|scope| {
                while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let (asks, refusing, stop, answers) =
                                (&asks, &refusing, &stop, &answers);
                            scope.spawn(move || serve(stream, answers, asks, refusing, stop));
                        }
                        Err(_) => std::thread::sleep(Duration::from_millis(25)),
                    }
                }
            })
        }));
    }

    /// Each ask, as its line read, in order.
    pub fn asks(&self) -> Vec<String> {
        self.asks.lock().unwrap().clone()
    }

    /// The drives of each repositories ask, in order, as the ask gave
    /// them.
    pub fn given(&self) -> Vec<Value> {
        self.asks()
            .iter()
            .filter_map(|ask| serde_json::from_str::<Value>(ask).ok())
            .filter(|ask| ask["ask"] == "repositories")
            .map(|ask| ask["drives"].clone())
            .collect()
    }

    /// Refuses each repositories ask from now with `words`, or, given
    /// none, takes each.
    pub fn refuse_repositories(&self, words: Option<&str>) {
        *self.refusing.lock().unwrap() = words.map(str::to_string);
    }

    /// Stops serving: every connection is closed.
    pub fn stop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            thread.join().expect("the stub host ends");
        }
        let _ = fs::remove_file(&self.socket);
    }
}

impl Drop for StubHost {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Whether the process `pid` runs: it is there, and no zombie. It asks the
/// system itself and runs no `ps`, which is setuid root on macOS and which
/// a sandbox does not let a check run. A process the system will not tell
/// of is there, as weir counts a group that may not be signalled.
#[cfg(target_os = "macos")]
pub fn runs(pid: u32) -> bool {
    // SAFETY: proc_bsdinfo is plain integers and bytes, all zero valid.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
    // SAFETY: proc_pidinfo writes at most `size` bytes into `info`; its
    // argument of 1 finds a zombie too, whose status says so.
    let read = unsafe {
        libc::proc_pidinfo(
            pid as libc::c_int,
            libc::PROC_PIDTBSDINFO,
            1,
            (&mut info as *mut libc::proc_bsdinfo).cast(),
            size,
        )
    };
    if read == size {
        return info.pbi_status != libc::SZOMB;
    }
    std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

/// Whether the process `pid` runs: it is there, and no zombie, as its
/// state in `/proc` says.
#[cfg(not(target_os = "macos"))]
pub fn runs(pid: u32) -> bool {
    fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|stat| {
            let (_, after) = stat.rsplit_once(')')?;
            after.split_whitespace().next().map(str::to_string)
        })
        .is_some_and(|state| state != "Z" && state != "X")
}

/// The stub `flume`'s status answer in `answers`, as a document on one
/// line: its answer where it exits 0, else Flume's refusal.
fn document(answers: &Path) -> String {
    let read = |name: &str| fs::read_to_string(answers.join(name)).ok();
    let printed = read("status.stdout")
        .and_then(|file| fs::read_to_string(file.trim()).ok())
        .unwrap_or_default();
    let exit = read("status.exit")
        .and_then(|exit| exit.trim().parse::<i32>().ok())
        .unwrap_or(0);
    match (exit, serde_json::from_str::<Value>(&printed)) {
        (0, Ok(value)) => value.to_string(),
        (1, Ok(value)) if value.get("refused").is_some() => value.to_string(),
        _ => json!({"refused": {"refusal": {"reason": printed.trim()}}}).to_string(),
    }
}

/// What the stub `flume`'s status answer in `answers` stands at: the file
/// it names, that file's time and length, and its exit.
fn answered(
    answers: &Path,
) -> (
    Option<String>,
    Option<(std::time::SystemTime, u64)>,
    Option<String>,
) {
    let read = |name: &str| fs::read_to_string(answers.join(name)).ok();
    let named = read("status.stdout");
    let stood = named
        .as_ref()
        .and_then(|file| fs::metadata(file.trim()).ok())
        .and_then(|meta| Some((meta.modified().ok()?, meta.len())));
    (named, stood, read("status.exit"))
}

/// One connection of the stub flume host's.
fn serve(
    stream: std::os::unix::net::UnixStream,
    answers: &Path,
    asks: &Mutex<Vec<String>>,
    refusing: &Mutex<Option<String>>,
    stop: &std::sync::atomic::AtomicBool,
) {
    use std::io::{BufRead, BufReader, Write};
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut reader = BufReader::new(stream.try_clone().expect("the stream"));
    let mut writer = stream;
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() || line.is_empty() {
        return;
    }
    // Flume 1.0.0, as the fake tools print, at or above the least Flume
    // the runner launches with, which it reads from this answer.
    let hello = format!(
        r#"{{"version":"1.0.0","protocol":{},"pid":1,"since":"2026-11-24T00:00:00Z"}}"#,
        boomdrive::flume_host::PROTOCOL
    );
    if writeln!(writer, "{hello}").is_err() {
        return;
    }
    line.clear();
    if reader.read_line(&mut line).is_err() || line.is_empty() {
        return;
    }
    let ask = line.trim_end().to_string();
    asks.lock().unwrap().push(ask.clone());
    let asked: Value = serde_json::from_str(&ask).unwrap_or(Value::Null);
    match asked["ask"].as_str() {
        Some("status") => {
            let _ = writeln!(writer, "{{\"document\":{}}}", document(answers));
        }
        Some("subscribe") => {
            let mut sent = String::new();
            let mut read = None;
            while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                // The document is read again only when the stub's answer
                // changed, so many stub hosts at once cost little.
                let now_read = answered(answers);
                if read.as_ref() != Some(&now_read) {
                    read = Some(now_read);
                    let now = document(answers);
                    if now != sent {
                        if writeln!(writer, "{{\"document\":{now}}}").is_err() {
                            return;
                        }
                        sent = now;
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        Some("repositories") => {
            let answer = match refusing.lock().unwrap().clone() {
                Some(words) => json!({ "error": words }),
                None => json!({ "taken": true }),
            };
            let _ = writeln!(writer, "{answer}");
        }
        _ => {
            let _ = writeln!(writer, "{{\"error\":\"the stub cannot answer {ask}\"}}");
        }
    }
}

/// `account`'s `host.toml` under the accounts folder `accounts`, written
/// by weir's own write, naming `drives` at a cloud origin where nothing
/// answers (a-hosts-attachment-lies-in-flumes-configuration-folder).
pub fn attach(accounts: &Path, account: &str, drives: &[&str]) {
    let drives: Vec<(&str, Option<&str>)> = drives.iter().map(|id| (*id, None)).collect();
    attach_named(accounts, account, &drives);
}

/// `account`'s `host.toml` under `accounts`, as [`attach`] writes it,
/// naming each drive of `drives` by its id with its name, where it has
/// one.
pub fn attach_named(accounts: &Path, account: &str, drives: &[(&str, Option<&str>)]) {
    attach_with(accounts, account, drives, toml::Table::new());
}

/// `account`'s `host.toml` under `accounts`, as [`attach_named`] writes
/// it, whose `registered_repositories` gives each drive id of
/// `registered` its array of addresses, as flume host writes the table
/// (a-connected-host-clones-each-repository-registered-to-its-drives).
pub fn attach_registered(
    accounts: &Path,
    account: &str,
    drives: &[(&str, Option<&str>)],
    registered: &[(&str, &[&str])],
) {
    let table: toml::Table = registered
        .iter()
        .map(|(id, addresses)| {
            let addresses = addresses
                .iter()
                .map(|address| toml::Value::from(*address))
                .collect();
            ((*id).to_string(), toml::Value::Array(addresses))
        })
        .collect();
    let mut tools = toml::Table::new();
    tools.insert(
        "registered_repositories".to_string(),
        toml::Value::Table(table),
    );
    attach_with(accounts, account, drives, tools);
}

/// `account`'s `host.toml` under `accounts`, as [`attach_named`] writes
/// it, holding `tools` beside weir's keys.
pub fn attach_with(
    accounts: &Path,
    account: &str,
    drives: &[(&str, Option<&str>)],
    tools: toml::Table,
) {
    let folder = accounts.join(account);
    fs::create_dir_all(&folder).expect("the account's folder");
    let attachment = weir_attach::Attachment {
        host_id: format!("hst-{}", "0".repeat(32)),
        account_id: account.to_string(),
        cloud_origin: weir_attach::Origin::read("http://127.0.0.1:9").expect("the origin"),
        drives: drives
            .iter()
            .map(|(id, name)| weir_attach::Drive {
                id: (*id).to_string(),
                name: name.map(str::to_string),
                stores: Vec::new(),
            })
            .collect(),
        tools,
    };
    weir_attach::write_attachment(&folder.join("host.toml"), &attachment)
        .expect("host.toml written");
}
