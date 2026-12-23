//! crew's records, read at one tip of a partition's drive branch, and each
//! runner's branch beside it: `requests.rec`, `roles.rec`, `asks.rec` and
//! `plan.rec` at `<label>/main`, and every `<label>/runner/*`. One fetch of
//! weir-branch's brings them all into the partition's copy, a bare cache,
//! at each pass the part's timer makes, and every read is of that copy.
//! Each request for this host is given as a want under the lease number 1.

use crate::ids;
use crate::records::{self, whole, Sets};
use boomdrive_control::{
    Act, ActSort, Answer, At, Carried, Hello, Id, Launch, Launched, Lease, Offer, Outcome, Preview,
    Previewed, Want,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use weir_bounded::Halt;
use weir_branch::{Branch, Remote, Tip};
use weir_capture::rec::Record;

/// Every want crew's implementation gives is under this lease: crew never
/// moves work once a host's runner holds it.
pub const LEASE: Lease = Lease {
    number: 1,
    expires: None,
};

/// One state repository, reached at its address through its bare cache,
/// the copy that every read is of.
#[derive(Debug)]
pub struct Store {
    pub cache: PathBuf,
    pub url: String,
    /// The halt its fetch and every write of a branch it gives also end
    /// at, by weir-branch's own calls: the runner's, which the runner's
    /// stop sets, or one never set
    /// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
    pub halt: Halt,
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

/// A runner's branch as the copy holds it: the commit it stands at, none
/// where it does not exist, and its files there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub commit: Option<String>,
    pub files: RunnerFiles,
}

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
    /// halt never set: the runner's is given by the part's crew
    /// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
    pub fn new(cache: PathBuf, url: String) -> Store {
        Store {
            cache,
            url,
            halt: Halt::default(),
        }
    }

    /// The branch `name` of the state repository, carrying the store's
    /// halt, so each try of weir-branch's push of it, and of its fetch
    /// after a refused push, ends at the first of its limit and the halt,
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

    /// Brings `<label>/main` and every `<label>/runner/*` into the copy, in
    /// one `git fetch` ended at weir-bounded's limit or the store's halt,
    /// or gives why not: the one call that reads the state repository
    /// (sluice-host-alone-fetches-and-only-when-an-act-asks;
    /// no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
    pub fn fetch(&self, label: &str) -> Result<(), String> {
        self.remote()
            .fetch(&[&main_branch(label)], &[&runner_branch(label, "")])
            .map_err(|failure| one_line(&failure.to_string()))
    }

    /// The branch `name` at the tip the copy holds, none where it holds no
    /// such branch, or why it could not be read, with no call to the state
    /// repository
    /// (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
    pub fn tip(&self, name: &str) -> Result<Option<Tip>, String> {
        weir_branch::read(&self.branch(name)).map_err(|failure| one_line(&failure.to_string()))
    }

    /// `<label>/main` as the copy holds it, or why it could not be read:
    /// `held`, the reading before, where the branch still stands at its
    /// tip, so only a moved branch's files are read.
    pub fn main(&self, label: &str, held: Option<Main>) -> Result<Main, String> {
        let name = main_branch(label);
        let tip = self
            .tip(&name)?
            .ok_or_else(|| format!("the state repository holds no {name}"))?;
        if let Some(held) = held.filter(|held| held.tip == tip.commit()) {
            return Ok(held);
        }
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

    /// The hosts whose runner's branch, `<label>/runner/<host>`, the copy
    /// holds, in name order.
    pub fn hosts(&self, label: &str) -> Result<Vec<String>, String> {
        let prefix = runner_branch(label, "");
        let branches = self
            .remote()
            .branches(&prefix)
            .map_err(|failure| one_line(&failure.to_string()))?;
        Ok(branches
            .iter()
            .filter_map(|name| name.strip_prefix(&prefix))
            .filter(|host| crate::config::is_name(host))
            .map(str::to_string)
            .collect())
    }

    /// `<label>/runner/<host>` as the copy holds it, or why it could not
    /// be read: `held`, the reading before, where the branch still stands
    /// at its commit, so only a moved branch's files are read.
    pub fn standing(
        &self,
        label: &str,
        host: &str,
        held: Option<Standing>,
    ) -> Result<Standing, String> {
        let name = runner_branch(label, host);
        let tip = self.tip(&name)?;
        let commit = tip.as_ref().map(Tip::commit);
        if let Some(held) = held.filter(|held| held.commit.as_deref() == commit) {
            return Ok(held);
        }
        let files = files_at(tip.as_ref()).map_err(|error| match commit {
            Some(commit) => format!("{name} at {}: {error}", short(commit)),
            None => format!("{name}: {error}"),
        })?;
        Ok(Standing {
            commit: commit.map(str::to_string),
            files,
        })
    }
}

impl Standing {
    /// The branch, `<label>/runner/<host>`, as crew reads it: none where it
    /// does not exist, else its reading or why it can't be read.
    pub fn runner(&self, label: &str, host: &str) -> Result<Option<Runner>, String> {
        let Some(commit) = &self.commit else {
            return Ok(None);
        };
        let at = format!("{} at {}", runner_branch(label, host), short(commit));
        host_read(host, &self.files)
            .map(Some)
            .map_err(|why| format!("{host}'s runner can't be read: {at}: {why}"))
    }
}

/// The runner's files at `tip`, none for a file it lacks and for each
/// where there is no tip. A runner's branch holds the runner's files alone,
/// so they are read whole, in one listing and one read.
pub fn files_at(tip: Option<&Tip>) -> Result<RunnerFiles, String> {
    let mut held = match tip {
        Some(tip) => tip.files("").map_err(|error| error.to_string())?,
        None => weir_branch::Files::new(),
    };
    Ok(FILES
        .into_iter()
        .map(|path| (path, held.remove(path)))
        .collect())
}

/// The branch crew writes a partition's records on.
fn main_branch(label: &str) -> String {
    format!("{label}/main")
}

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
