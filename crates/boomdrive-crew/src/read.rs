//! crew's records, read at one tip of a partition's drive branch, and each
//! runner's branch beside it: `requests.rec`, `roles.rec`, `asks.rec` and
//! `plan.rec` at `<label>/main`, through a bare cache by weir-branch's
//! fetch and read; every `<label>/runner/*` the state repository lists; and each
//! request for this host given as a want under the lease number 1.

use crate::ids;
use crate::records::{self, whole, Sets};
use boomdrive_control::{
    Act, ActSort, Answer, At, Carried, Hello, Id, Launch, Launched, Lease, Offer, Outcome, Preview,
    Previewed, Want,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;
use weir_bounded::{Halt, Stopped};
use weir_branch::{Branch, Remote, Tip};
use weir_capture::rec::Record;
use weir_resident::children::{Call, Run};

/// Every want crew's implementation gives is under this lease: crew never
/// moves work once a host's runner holds it.
pub const LEASE: Lease = Lease {
    number: 1,
    expires: None,
};

/// One state repository, reached at its address through its bare cache.
pub struct Store {
    pub cache: PathBuf,
    pub url: String,
    /// How long one try of its listing may take: thirty seconds, or a
    /// test's (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
    pub try_for: Duration,
    /// The halt every read and write of a branch it gives also ends at,
    /// by weir-branch's own calls: the runner's, which the runner's stop
    /// sets, or one never set
    /// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
    pub halt: Halt,
    /// The child call its listing runs through: the runner's halting
    /// call, which also ends it at the runner's halt
    /// (the-runners-processes-go-through-weir-residents-child-call).
    pub run: Arc<dyn Run>,
}

impl fmt::Debug for Store {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Store")
            .field("cache", &self.cache)
            .field("url", &self.url)
            .field("try_for", &self.try_for)
            .finish_non_exhaustive()
    }
}

/// A partition's drive branch at one tip.
#[derive(Clone, Debug)]
pub struct Main {
    pub tip: String,
    /// Each request with a whole `Request` number, in `Request` order.
    pub requests: Vec<Request>,
    /// How many records of `requests.rec` hold no whole `Request` number.
    pub unnumbered: usize,
    pub roles: Vec<Record>,
    pub asks: Vec<Record>,
    pub turns: Vec<Record>,
    /// The plan's `Unit` and `Bolt` records, by name.
    pub units: BTreeSet<String>,
    pub bolts: BTreeSet<String>,
    /// The launches a drop names: each request's whole `Of` whose `Act`
    /// is `drop`, whatever its `Host`, its `Work` or its place in the file,
    /// as crew's `standing` reads them.
    pub dropped: BTreeSet<u64>,
}

/// A request of `requests.rec`, with its number.
#[derive(Clone, Debug)]
pub struct Request {
    pub number: u64,
    pub record: Record,
}

impl Request {
    pub fn get(&self, field: &str) -> Option<&str> {
        self.record.get(field)
    }

    pub fn act(&self) -> Option<&str> {
        self.get("Act")
    }

    pub fn host(&self) -> Option<&str> {
        self.get("Host")
    }

    pub fn work(&self) -> Option<&str> {
        self.get("Work")
    }

    pub fn is_launch(&self) -> bool {
        self.act() == Some("launch")
    }

    /// The launch a retry, land, confirm, hold, drop or priority names,
    /// where `Of` is whole.
    pub fn of(&self) -> Option<u64> {
        self.get("Of").and_then(whole)
    }

    /// A preview request's key, as crew keys its asks: its `Host`, `Repo`
    /// and `Revision` as written, where it is a preview naming all three.
    pub fn preview_key(&self) -> Option<(&str, &str, &str)> {
        if self.act() != Some("preview") {
            return None;
        }
        Some((self.host()?, self.get("Repo")?, self.get("Revision")?))
    }

    /// Whether a preview request is marked done, where it reads as a
    /// preview by [`want`]'s rules: it has a key, names its `Branch`, and
    /// its `Done` is yes or no. None where it does not read.
    pub fn preview_done(&self) -> Option<bool> {
        self.preview_key()?;
        self.get("Branch")?;
        yes_or_no(self, "Done").ok()
    }

    /// The launch a priority request sets the priority of, where it reads
    /// as a priority by [`want`]'s rules: its `Of` and its `Priority` each
    /// a whole number. None where it does not read.
    pub fn priority_of(&self) -> Option<u64> {
        if self.act() != Some("priority") {
            return None;
        }
        number(self, "Priority").ok().flatten()?;
        self.of()
    }
}

impl Main {
    pub fn request(&self, number: u64) -> Option<&Request> {
        self.requests.iter().find(|r| r.number == number)
    }

    /// Whether a drop names launch `number`: such a launch no longer
    /// stands, as crew reads it.
    pub fn dropped(&self, number: u64) -> bool {
        self.dropped.contains(&number)
    }

    /// Whether `request`, a preview request with a key, is crew's newest of
    /// its `Host`, `Repo` and `Revision`: no request of a higher number
    /// that reads as a preview names the same three. crew's ask of those
    /// three is its newest preview request of them, so a done ends it.
    /// False where `request` has no key.
    pub fn newest_preview(&self, request: &Request) -> bool {
        let Some(key) = request.preview_key() else {
            return false;
        };
        !self.requests.iter().any(|later| {
            later.number > request.number
                && later.preview_key() == Some(key)
                && later.preview_done().is_some()
        })
    }

    /// Whether `request`, a priority request that reads, is crew's newest
    /// priority of its launch: no request of a higher number that reads as
    /// a priority names the same `Of`. Each priority sets the launch's
    /// priority whole, and crew appends one at every start or reorder that
    /// changes it, so a later one makes each earlier one moot. False where
    /// `request` does not read as a priority.
    pub fn newest_priority(&self, request: &Request) -> bool {
        let Some(of) = request.priority_of() else {
            return false;
        };
        !self
            .requests
            .iter()
            .any(|later| later.number > request.number && later.priority_of() == Some(of))
    }

    /// Whether the work a request serves is still in crew's plan:
    /// `unit/<u>` and `chore/<c>` while the plan holds `Unit: <u>`,
    /// `bolt/<bolt>` and `fix/<bolt>/<name>` while it holds `Bolt: <bolt>`.
    /// A fix of main, a role's work and any other the plan never holds
    /// always are.
    pub fn plans(&self, work: Option<&str>) -> bool {
        let parts: Vec<&str> = work.unwrap_or_default().split('/').collect();
        match parts.as_slice() {
            ["unit" | "chore", unit] => self.units.contains(*unit),
            ["bolt", bolt] => self.bolts.contains(*bolt),
            ["fix", bolt, _] if *bolt != "main" => self.bolts.contains(*bolt),
            _ => true,
        }
    }
}

/// A runner's branch as crew's `host_read` reads it: the host's one
/// `Runner`, each answer and place by its request's number, each role's
/// run by its address, and each preview by its request's number.
#[derive(Clone, Debug, Default)]
pub struct Runner {
    pub since: Option<String>,
    pub answers: BTreeMap<u64, Record>,
    pub places: BTreeMap<u64, Record>,
    pub runs: BTreeMap<String, Record>,
    pub previews: BTreeMap<u64, Record>,
}

/// A runner's files at a tip, by name: `runner.rec`, `answers.rec`,
/// `places.rec`, `repositories.rec`, `drive.rec`, `previews.rec` and
/// `unleased.rec`, each none where the tip lacks it.
pub type RunnerFiles = BTreeMap<&'static str, Option<String>>;

/// The runner's files a branch holds. Another runner's `repositories.rec`
/// and `drive.rec` are read with its tip but read for nothing, since crew's
/// implementation never needs where another runner keeps a kit or where
/// its launches go.
pub const FILES: [&str; 7] = [
    "runner.rec",
    "answers.rec",
    "places.rec",
    "repositories.rec",
    "drive.rec",
    "previews.rec",
    "unleased.rec",
];

impl Store {
    /// The state repository at `url` through the bare cache `cache`, its
    /// listing run through `run` and stopped at
    /// [`weir_bounded::TRY_FOR`], the limit weir-branch stops each try of
    /// its fetch and push at too, its halt never set: the runner's is
    /// given by the part's crew
    /// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
    pub fn new(cache: PathBuf, url: String, run: Arc<dyn Run>) -> Store {
        Store {
            cache,
            url,
            try_for: weir_bounded::TRY_FOR,
            halt: Halt::default(),
            run,
        }
    }

    /// The branch `name` of the state repository, carrying the store's
    /// halt, so each try of weir-branch's fetch and push of it,
    /// for a read or a write, ends at the first of its limit and the halt,
    /// and none begins once the halt is set
    /// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
    pub fn branch(&self, name: &str) -> Branch {
        self.remote().branch(name)
    }

    /// The state repository and its bare cache as weir-branch takes them,
    /// carrying the store's halt.
    fn remote(&self) -> Remote {
        Remote::new(&self.cache, &self.url).with_halt(self.halt.clone())
    }

    /// The branch `name` at the tip the state repository holds now, none
    /// where it holds no such branch, or why it could not be read: the
    /// branch is fetched into the cache, then read there, since
    /// weir-branch's read makes no call to the remote
    /// (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
    pub fn tip(&self, name: &str) -> Result<Option<Tip>, String> {
        self.remote()
            .fetch(&[name], &[])
            .and_then(|()| weir_branch::read(&self.branch(name)))
            .map_err(|failure| one_line(&failure.to_string()))
    }

    /// `<label>/main` at its tip, or why it could not be read.
    pub fn main(&self, label: &str) -> Result<Main, String> {
        let name = format!("{label}/main");
        let tip = self
            .tip(&name)?
            .ok_or_else(|| format!("the state repository holds no {name}"))?;
        let file = |path: &str| -> Result<Sets, String> {
            let text = tip
                .file(path)
                .map_err(|error| format!("{name} at {}: {error}", short(tip.commit())))?;
            records::read(text.as_deref().unwrap_or_default()).map_err(|error| {
                format!(
                    "{name} at {}: {path} can't be read: {error}",
                    short(tip.commit())
                )
            })
        };
        let requests = file("requests.rec")?;
        let mut numbered = Vec::new();
        let mut unnumbered = 0;
        for record in records::of(&requests, "Request") {
            match record.get("Request").and_then(whole) {
                Some(number) => numbered.push(Request {
                    number,
                    record: record.clone(),
                }),
                None => unnumbered += 1,
            }
        }
        numbered.sort_by_key(|r| r.number);
        let dropped = records::of(&requests, "Request")
            .filter(|record| record.get("Act") == Some("drop"))
            .filter_map(|record| record.get("Of").and_then(whole))
            .collect();
        let roles = file("roles.rec")?;
        let asks = file("asks.rec")?;
        let plan = file("plan.rec")?;
        let names = |set: &str| -> BTreeSet<String> {
            records::of(&plan, set)
                .filter_map(|record| record.get(set).map(str::to_string))
                .collect()
        };
        Ok(Main {
            tip: tip.commit().to_string(),
            requests: numbered,
            unnumbered,
            roles: records::of(&roles, "Role").cloned().collect(),
            asks: records::of(&asks, "Ask").cloned().collect(),
            turns: records::of(&asks, "Turn").cloned().collect(),
            units: names("Unit"),
            bolts: names("Bolt"),
            dropped,
        })
    }

    /// The hosts whose runner's branch, `<label>/runner/<host>`, the state
    /// repository lists, in name order, by `git ls-remote` through the
    /// cache. The listing is a call to a remote: it runs through the
    /// store's child call, in a process group of its own, `try_for` its
    /// call's limit, and is stopped at its limit or the runner's halt,
    /// whichever comes first, with everything it started, failing at its
    /// limit with words that name `git ls-remote`, the state repository's
    /// URL and the limit, and at the halt with words that name the two as
    /// stopped as its caller asked, each after git's last line where git
    /// wrote one; one begun with the halt set runs no git
    /// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds;
    /// the-runners-processes-go-through-weir-residents-child-call).
    pub fn hosts(&self, label: &str) -> Result<Vec<String>, String> {
        let prefix = format!("refs/heads/{label}/runner/");
        let mut command = Command::new("git");
        command.arg("--git-dir").arg(&self.cache);
        for name in REDIRECTS {
            command.env_remove(name);
        }
        command
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
            .args(["ls-remote", "--", &self.url, &format!("{prefix}*")]);
        let output = self
            .run
            .output(Call::new("git", command).with_limit(self.try_for))
            .map_err(|error| format!("git could not be run: {error}"))?;
        let said = String::from_utf8_lossy(&output.stderr);
        let last = said.lines().rfind(|line| !line.trim().is_empty());
        let stopped = match output.stopped {
            Some(Stopped::AtLimit) => Some(weir_bounded::stopped(
                "git ls-remote",
                &self.url,
                self.try_for,
            )),
            Some(Stopped::Halted) => Some(weir_bounded::halted("git ls-remote", &self.url)),
            None => None,
        };
        if let Some(stopped) = stopped {
            return Err(match last {
                Some(line) => format!("{}; {stopped}", line.trim()),
                None => stopped,
            });
        }
        if !output.status.is_some_and(|status| status.success()) {
            return Err(format!(
                "git ls-remote failed: {}",
                last.unwrap_or("it said nothing")
            ));
        }
        let mut hosts: Vec<String> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| line.split('\t').nth(1)?.strip_prefix(&prefix))
            .filter(|host| crate::config::is_name(host))
            .map(str::to_string)
            .collect();
        hosts.sort();
        hosts.dedup();
        Ok(hosts)
    }

    /// `<label>/runner/<host>` at its tip and its files, none where it
    /// does not exist.
    pub fn runner_files(
        &self,
        label: &str,
        host: &str,
    ) -> Result<Option<(Tip, RunnerFiles)>, String> {
        let name = runner_branch(label, host);
        let Some(tip) = self.tip(&name)? else {
            return Ok(None);
        };
        let mut files = RunnerFiles::new();
        for path in FILES {
            let text = tip
                .file(path)
                .map_err(|error| format!("{name} at {}: {error}", short(tip.commit())))?;
            files.insert(path, text);
        }
        Ok(Some((tip, files)))
    }

    /// `<label>/runner/<host>` as crew reads it: none where it does not
    /// exist, else its reading or why it can't be read.
    pub fn runner(&self, label: &str, host: &str) -> Result<Option<Runner>, String> {
        let Some((tip, files)) = self.runner_files(label, host)? else {
            return Ok(None);
        };
        let at = format!("{} at {}", runner_branch(label, host), short(tip.commit()));
        host_read(host, &files)
            .map(Some)
            .map_err(|why| format!("{host}'s runner can't be read: {at}: {why}"))
    }
}

/// The variables that would send git to another repository than the one
/// named, removed as weir-branch removes them.
const REDIRECTS: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_QUARANTINE_PATH",
];

/// The branch a host's runner answers a partition's requests on.
pub fn runner_branch(label: &str, host: &str) -> String {
    format!("{label}/runner/{host}")
}

/// A commit's first seven characters, as crew names a tip.
pub fn short(commit: &str) -> &str {
    &commit[..commit.len().min(7)]
}

/// What weir said of a read or a write, git's words among it, on one
/// line: each of its lines that holds anything, trimmed, joined by `; `.
/// So every line crew's implementation says, and every refusal it gives
/// the runner to say, is one line.
pub fn one_line(said: &str) -> String {
    said.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("; ")
}

/// A runner's files read as crew's `runner.host_read` reads them: one
/// `Runner` naming `host`, no record before its `%rec`, no request
/// answered, placed or previewed twice and no run twice; or why not.
pub fn host_read(host: &str, files: &RunnerFiles) -> Result<Runner, String> {
    let mut sets = BTreeMap::new();
    for (path, set) in [
        ("runner.rec", "Runner"),
        ("answers.rec", "Answer"),
        ("places.rec", "Place"),
        ("previews.rec", "Preview"),
    ] {
        let text = files.get(path).cloned().flatten();
        let read = match &text {
            Some(text) => Some(records::read(text).map_err(|error| format!("{path}: {error}"))?),
            None => None,
        };
        if read
            .as_ref()
            .is_some_and(|read| read.iter().any(|(s, _)| s.is_none()))
        {
            return Err(format!("{path} holds a record before its %rec: {set}"));
        }
        sets.insert(path, read);
    }
    let runners: Vec<&Record> = match &sets["runner.rec"] {
        Some(read) => records::of(read, "Runner").collect(),
        None => return Err("it holds no runner.rec".to_string()),
    };
    let runner = match runners.as_slice() {
        [one] if one.get("Host") == Some(host) => *one,
        [one] => {
            return Err(format!(
                "runner.rec names host {}",
                one.get("Host").unwrap_or("none")
            ))
        }
        many => {
            return Err(format!(
                "runner.rec holds {} Runner records, and names one",
                many.len()
            ))
        }
    };
    let mut out = Runner {
        since: runner.get("Since").map(str::to_string),
        ..Runner::default()
    };
    for (path, set) in [
        ("answers.rec", "Answer"),
        ("places.rec", "Place"),
        ("previews.rec", "Preview"),
    ] {
        let Some(read) = &sets[path] else { continue };
        for record in records::of(read, set) {
            let number = record
                .get("Request")
                .and_then(whole)
                .ok_or_else(|| format!("{path} holds a record with no request's number"))?;
            let into = match set {
                "Answer" => &mut out.answers,
                "Preview" => &mut out.previews,
                _ => &mut out.places,
            };
            if into.insert(number, record.clone()).is_some() {
                return Err(format!("{path} holds request {number} twice"));
            }
        }
    }
    if let Some(read) = &sets["places.rec"] {
        for record in records::of(read, "Run") {
            let address = record
                .get("Address")
                .filter(|address| !address.is_empty())
                .ok_or_else(|| "places.rec holds a run with no role's address".to_string())?;
            if out
                .runs
                .insert(address.to_string(), record.clone())
                .is_some()
            {
                return Err(format!("places.rec holds the run of {address} twice"));
            }
        }
    }
    Ok(out)
}

/// What of a request crew's implementation cannot read.
pub type Unreadable = String;

/// Request `request` of partition `label` as a want; or what of it can't be
/// read. A launch's or a preview's repository is `repository` where one is
/// given, the address its `Repo` names among those the runner keeps, else
/// its `Repo` as written. A `preview` is a preview of its `Branch` at its
/// `Revision`, done where its `Done` says so. A `confirm` confirms each
/// `Delivery`, in the order written, as its one `Recipient`. A `hold` holds
/// the move its launch's place waits on under its `Words` for its `Bound`,
/// in whole seconds
/// (a-hold-is-flumes-hold-of-the-places-waiting-move-with-the-words-and-bound-given).
pub fn want(label: &str, request: &Request, repository: Option<&str>) -> Result<Want, Unreadable> {
    let id = ids::request(label, request.number);
    let of = || -> Result<Id, Unreadable> {
        let text = request.get("Of").ok_or("it names no Of")?;
        whole(text)
            .map(|n| ids::request(label, n))
            .ok_or_else(|| format!("its Of {text}, which is no whole number"))
    };
    let act = |what: ActSort| -> Result<Want, Unreadable> {
        Ok(Want::Act(Act {
            id: id.clone(),
            launch: of()?,
            lease: LEASE.number,
            what,
        }))
    };
    match request.act() {
        Some("launch") => Ok(Want::Offer(Offer {
            id: id.clone(),
            lease: LEASE,
            launch: launch(label, request, repository)?,
        })),
        Some("retry") => act(ActSort::Retry {
            stage: request.get("Stage").map(str::to_string),
            words: request.get("Words").map(str::to_string),
            submission: yes_or_no(request, "Submission")?,
        }),
        Some("preview") => {
            let named = |field: &str| -> Result<String, Unreadable> {
                request
                    .get(field)
                    .map(str::to_string)
                    .ok_or_else(|| format!("it names no {field}"))
            };
            let repository = match repository {
                Some(repository) => repository.to_string(),
                None => named("Repo")?,
            };
            Ok(Want::Preview(Preview {
                id: id.clone(),
                lease: LEASE,
                repository,
                branch: named("Branch")?,
                revision: named("Revision")?,
                done: yes_or_no(request, "Done")?,
            }))
        }
        // A land reads its Of alone, and no other field of it
        // (a-land-is-flumes-retry-of-the-places-submission).
        Some("land") => act(ActSort::Land),
        // A confirm reads its Of, its one Recipient and each Delivery, in
        // the order written, each as crew wrote it, and no other field of
        // it.
        Some("confirm") => {
            let recipient = match request.record.get_all("Recipient").as_slice() {
                [] => return Err("it names no Recipient".to_string()),
                [recipient] => recipient.to_string(),
                _ => return Err("it names Recipient twice".to_string()),
            };
            let deliveries: Vec<String> = request
                .record
                .get_all("Delivery")
                .into_iter()
                .map(str::to_string)
                .collect();
            if deliveries.is_empty() {
                return Err("it names no Delivery".to_string());
            }
            act(ActSort::Confirm {
                recipient,
                deliveries,
            })
        }
        // A hold reads its Of, its Words as a retry's are read, and its
        // Bound in whole seconds, and no other field of it.
        Some("hold") => {
            let words = request.get("Words").ok_or("it names no Words")?;
            let bound = request.get("Bound").ok_or("it names no Bound")?;
            let bound_interval = whole(bound)
                .ok_or_else(|| format!("its Bound {bound}, which is no whole number of seconds"))?;
            act(ActSort::Hold {
                words: words.to_string(),
                bound_interval,
            })
        }
        Some("drop") => act(ActSort::Drop),
        Some("priority") => act(ActSort::Priority(
            number(request, "Priority")?.ok_or("it names no Priority".to_string())?,
        )),
        Some(other) => Err(format!(
            "its Act {other}, which crew's implementation does not read"
        )),
        None => Err("it names no Act".to_string()),
    }
}

/// A request's want the runner refuses, its words naming what of it can't
/// be read: an act on a launch that is no launch of the runner's, whose id
/// says why.
pub fn refused(label: &str, request: &Request, why: &str) -> Want {
    Want::Act(Act {
        id: ids::request(label, request.number),
        launch: Id::new(format!("request {} ({why})", request.number)),
        lease: LEASE.number,
        what: ActSort::Drop,
    })
}

/// A request's field read as crew writes a bool: `yes`, `true` or `1`, or
/// `no`, `false` or `0`, and no where it is not there.
fn yes_or_no(request: &Request, field: &str) -> Result<bool, Unreadable> {
    match request.get(field) {
        None => Ok(false),
        Some("yes" | "true" | "1") => Ok(true),
        Some("no" | "false" | "0") => Ok(false),
        Some(other) => Err(format!("its {field} {other}, which is no yes or no")),
    }
}

/// A request's field as a number, none where it is not there.
fn number(request: &Request, field: &str) -> Result<Option<i64>, Unreadable> {
    match request.get(field) {
        None => Ok(None),
        Some(text) => text
            .parse::<i64>()
            .map(Some)
            .map_err(|_| format!("its {field} {text}, which is no whole number")),
    }
}

/// A launch request's launch: its repository, `Kind`, `Name`, `Base`,
/// `Stream` where named, `Priority`, `Intent`, each `Recipient`, `Brief`,
/// each `After` as `<label>/<n>`, and `Hold: submission`.
fn launch(label: &str, request: &Request, repository: Option<&str>) -> Result<Launch, Unreadable> {
    let named = |field: &str| -> Result<String, Unreadable> {
        request
            .get(field)
            .map(str::to_string)
            .ok_or_else(|| format!("it names no {field}"))
    };
    let mut after = Vec::new();
    for text in request.record.get_all("After") {
        let n = whole(text).ok_or_else(|| format!("its After {text}, which is no whole number"))?;
        after.push(ids::request(label, n));
    }
    let mut hold_submission = false;
    for hold in request.record.get_all("Hold") {
        match hold {
            "submission" => hold_submission = true,
            other => {
                return Err(format!(
                    "its Hold {other}, which crew's implementation does not read"
                ))
            }
        }
    }
    let repository = match repository {
        Some(repository) => repository.to_string(),
        None => named("Repo")?,
    };
    Ok(Launch {
        repository,
        kind: named("Kind")?,
        name: named("Name")?,
        base: request.get("Base").map(str::to_string),
        brief: request.get("Brief").map(str::to_string),
        stream: request.get("Stream").map(str::to_string),
        priority: number(request, "Priority")?,
        intent: request.get("Intent").map(str::to_string),
        recipients: request
            .record
            .get_all("Recipient")
            .into_iter()
            .map(str::to_string)
            .collect(),
        holds: Vec::new(),
        hold_submission,
        after,
        agent_settings: Vec::new(),
    })
}

/// A repository a launch's `Repo` names, against the addresses the runner
/// keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The address it is, as the runner names it.
    Address(String),
    /// A name alone that two or more kept addresses have.
    Shared(Vec<String>),
    /// A repository the runner does not keep.
    No,
}

/// What `repo` names among `kept`: an address, compared without case as
/// GitHub compares it; or a name alone that exactly one kept address has.
pub fn kept(repo: &str, kept: &[String]) -> Kept {
    if repo.contains('/') {
        return kept
            .iter()
            .find(|address| address.eq_ignore_ascii_case(repo))
            .map_or(Kept::No, |address| Kept::Address(address.clone()));
    }
    let named: Vec<String> = kept
        .iter()
        .filter(|address| {
            address
                .rsplit_once('/')
                .is_some_and(|(_, name)| name.eq_ignore_ascii_case(repo))
        })
        .cloned()
        .collect();
    match named.as_slice() {
        [] => Kept::No,
        [one] => Kept::Address(one.clone()),
        _ => Kept::Shared(named),
    }
}

/// The address a request naming this host's `Repo` names among the
/// repositories `hello` keeps, else among those it drains, else none, as a
/// pull resolves it.
pub fn resolved(request: &Request, hello: &Hello) -> Option<String> {
    let repo = request.get("Repo")?;
    match kept(repo, &hello.repositories) {
        Kept::Address(address) => Some(address),
        Kept::No => match kept(repo, &hello.draining) {
            Kept::Address(address) => Some(address),
            _ => None,
        },
        Kept::Shared(_) => None,
    }
}

/// A `Preview` record of a runner's branch as the runner's answer to
/// `preview`, the preview its request names, under the lease number 1: its
/// outcome, text and words as written, and its status the `Status`, at its
/// `At`, listed as `Listed` says; none where its outcome or time can't be
/// read.
pub fn previewed(preview: Preview, record: &Record) -> Option<Previewed> {
    let outcome = match record.get("Outcome")? {
        "held" => Outcome::Held,
        "done" => Outcome::Done,
        "refused" => Outcome::Refused,
        _ => return None,
    };
    let at = At::parse(record.get("At")?).ok()?;
    let status = record.get("Status").map(|text| Carried {
        text: text.to_string(),
        at,
        listed: record.get("Listed") != Some("no"),
    });
    Some(Previewed {
        lease: LEASE,
        repository: preview.repository,
        revision: preview.revision,
        done: preview.done,
        outcome,
        text: record.get("Text").map(str::to_string),
        words: record.get("Words").map(str::to_string),
        status,
        at,
    })
}

/// An answer record of a runner's branch as the runner's answer, none
/// where its outcome or time can't be read.
pub fn answer(record: &Record) -> Option<Answer> {
    let outcome = match record.get("Outcome")? {
        "held" => Outcome::Held,
        "launched" => Outcome::Launched,
        "done" => Outcome::Done,
        "refused" => Outcome::Refused,
        _ => return None,
    };
    Some(Answer {
        outcome,
        place_dir: record.get("Place").map(str::to_string),
        words: record.get("Words").map(str::to_string),
        at: At::parse(record.get("At")?).ok()?,
    })
}

/// A launch's report as the runner's branch holds it: its answer, and its
/// place's status where it has one.
pub fn launched(answer: Answer, place: Option<&Record>) -> Launched {
    let status = place.and_then(|place| {
        Some(Carried {
            text: place.get("Status")?.to_string(),
            at: At::parse(place.get("At")?).ok()?,
            listed: true,
        })
    });
    Launched {
        lease: LEASE,
        repository: None,
        answer,
        status,
        entry: None,
        entry_refused: None,
    }
}
