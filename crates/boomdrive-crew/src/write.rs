//! The runner's branch, `<label>/runner/<host>`, written in crew's formats
//! by weir-branch's write: `runner.rec`, `answers.rec` and `places.rec`,
//! each opening with crew's own descriptor as `runner.py` holds it at
//! `9913f249`, byte for byte; `repositories.rec`, under crew's descriptor
//! as `runner.py` holds it at `323c77fb`, byte for byte, naming each
//! repository the partition's drive keeps with its clone's folder, at every
//! write of the branch; `drive.rec`, under the descriptor this repository
//! proposes for crew to hold, naming the partition's drive with the drive
//! its launches go to, at every write of the branch; and, where a preview
//! is or was answered,
//! `previews.rec`, under the descriptor this repository proposes for crew
//! to hold; and, where a place the partition did not lease is or was given
//! in its drive's repositories, `unleased.rec`, under the descriptor this
//! repository proposes for crew to hold; each formed from the runner's
//! report, the claims standing and the drives and targets of the latest
//! hello alone.
//! Nothing is written when the files' text equals the tip's, and no ref but
//! the runner's branch is ever pushed, never with force.

use crate::ids::{self, Named};
use crate::read::{self, runner_branch, Main, Standing, Store};
use crate::records::{self, under, whole};
use crate::roles;
use boomdrive_control::{Answer, Id, KeptRepository, Outcome, Previewed, Report};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;
use time::OffsetDateTime;
use weir_branch::{Ask, Files, Tip, Written};
use weir_capture::rec::Record;

/// crew's descriptor of `runner.rec`.
pub const RUNNER: &str = "\
%rec: Runner
%key: Host
%type: Since date
%mandatory: Host Version Since
%allowed: Host Version Since
";

/// crew's descriptor of `answers.rec`.
pub const ANSWERS: &str = "\
%rec: Answer
%key: Request
%type: Request int
%type: Outcome enum held launched done refused
%type: At date
%mandatory: Request Outcome At
%allowed: Request Outcome Place Words At
";

/// crew's descriptor of the places of `places.rec`.
pub const PLACES: &str = "\
%rec: Place
%key: Request
%type: Request int
%type: At date
%mandatory: Request Place At Status
%allowed: Request Place At Status
";

/// crew's descriptor of the role runs of `places.rec`.
pub const RUNS: &str = "\
%rec: Run
%key: Address
%type: At date
%mandatory: Address At
%allowed: Address Place At Status Words
";

/// crew's descriptor of `repositories.rec`, as crew's
/// `plugin/lib/runner.py` holds it at crew's `323c77fb`, byte for byte:
/// crew's own, which this repository copies and changes nothing of.
pub const REPOSITORIES: &str = "\
%rec: Repository
%doc: A repository the runner keeps on its host: its forge address as its configuration names it, and the folder of its clone, where Flume cuts its places.
%key: Repository
%mandatory: Repository Folder
%allowed: Repository Folder
";

/// crew's descriptor of `previews.rec`, as this repository proposes it for
/// crew's unit that moves its previews onto the runner to hold in
/// `runner.py` byte for byte.
pub const PREVIEWS: &str = "\
%rec: Preview
%key: Request
%type: Request int
%type: Outcome enum held done refused
%type: Listed enum yes no
%type: At date
%mandatory: Request Outcome At
%allowed: Request Outcome Text Status Listed Words At
";

/// The descriptor of `unleased.rec`, as this repository proposes it for
/// crew to hold: each place in the partition's drive's repositories that
/// the partition did not lease, by its place, which crew acts on none of.
pub const UNLEASED: &str = "\
%rec: Unleased
%key: Place
%type: At date
%mandatory: Place Repository At Status
%allowed: Place Repository At Status
";

/// The descriptor of `drive.rec`, as this repository proposes it for crew
/// to hold: the drive of the runner's configuration that the branch's label
/// names, with the drive its launches go to, as the runner's launches name
/// it (a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names).
pub const DRIVE: &str = "\
%rec: Drive
%doc: The drive of the runner's configuration that the branch's label names, and the drive its launches go to: a cloud drive's id where an attachment of the host names it, else local.
%key: Drive
%mandatory: Drive Target
%allowed: Drive Target
";

/// The age past which another writer's lock on the cache is stale.
const STALE_AFTER: Duration = Duration::from_secs(5 * 60);

/// The runner's files' text: its four, every write holding
/// `repositories.rec` and `drive.rec`, and `previews.rec` and
/// `unleased.rec` where the branch is to hold each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Texts {
    pub runner: String,
    pub answers: String,
    pub places: String,
    pub repositories: String,
    pub drive: String,
    pub previews: Option<String>,
    pub unleased: Option<String>,
}

impl Texts {
    fn by_path(&self) -> Vec<(&'static str, &String)> {
        let mut paths = vec![
            ("runner.rec", &self.runner),
            ("answers.rec", &self.answers),
            ("places.rec", &self.places),
            ("repositories.rec", &self.repositories),
            ("drive.rec", &self.drive),
        ];
        if let Some(previews) = &self.previews {
            paths.push(("previews.rec", previews));
        }
        if let Some(unleased) = &self.unleased {
            paths.push(("unleased.rec", unleased));
        }
        paths
    }
}

/// The words a claim's answer holds.
pub fn claim_words(host: &str) -> String {
    format!("claimed by {host}'s runner; launching once no other runner has claimed it")
}

/// Whether `answer` is a claim of `host`'s runner.
pub fn is_claim(answer: &Record, host: &str) -> bool {
    answer.get("Outcome") == Some("held") && answer.get("Words") == Some(claim_words(host).as_str())
}

/// A claim of request `number`, made at `at`.
pub fn claim(number: u64, host: &str, at: &str) -> Record {
    let mut record = Record::new();
    record.push("Request", number.to_string());
    record.push("Outcome", "held");
    record.push("Words", claim_words(host));
    record.push("At", at);
    record
}

fn outcome(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Held => "held",
        Outcome::Launched => "launched",
        Outcome::Done => "done",
        Outcome::Refused => "refused",
    }
}

fn answer_record(number: u64, answer: &Answer) -> Record {
    let mut record = Record::new();
    record.push("Request", number.to_string());
    record.push("Outcome", outcome(answer.outcome));
    record.push_optional("Place", answer.place_dir.as_deref());
    record.push_optional("Words", answer.words.as_deref());
    record.push("At", answer.at.to_string());
    record
}

/// `runner.rec`: one `Runner` naming the host, the runner's version and
/// when it first wrote.
pub fn runner_text(host: &str, version: &str, since: &str) -> String {
    let mut record = Record::new();
    record.push("Host", host);
    record.push("Version", version);
    record.push("Since", since);
    under(RUNNER, &[record])
}

/// `answers.rec` of `answers`, by request.
pub fn answers_text(answers: &BTreeMap<u64, Record>) -> String {
    under(ANSWERS, &answers.values().cloned().collect::<Vec<_>>())
}

/// `places.rec`: each place by request, then each run by address.
pub fn places_text(places: &BTreeMap<u64, Record>, runs: &BTreeMap<String, Record>) -> String {
    let places = under(PLACES, &places.values().cloned().collect::<Vec<_>>());
    let runs = under(RUNS, &runs.values().cloned().collect::<Vec<_>>());
    format!("{places}\n{runs}")
}

/// `repositories.rec` of `kept`, the repositories of the partition's drive
/// the runner keeps: one `Repository` each, in the order given, its address
/// as `Repository` and its clone's container as `Folder`; the descriptor
/// alone where it keeps none.
pub fn repositories_text(kept: &[KeptRepository]) -> String {
    let records: Vec<Record> = kept
        .iter()
        .map(|kept| {
            let mut record = Record::new();
            record.push("Repository", kept.address.as_str());
            record.push("Folder", kept.container_dir.as_str());
            record
        })
        .collect();
    under(REPOSITORIES, &records)
}

/// `drive.rec` of the drive `label` names: one `Drive`, `label` as `Drive`
/// and its target in `targets`, the drive its launches go to, as
/// `Target`; the descriptor alone where `targets` names no drive `label`.
pub fn drive_text(label: &str, targets: &BTreeMap<String, String>) -> String {
    let records: Vec<Record> = targets
        .get(label)
        .map(|target| {
            let mut record = Record::new();
            record.push("Drive", label);
            record.push("Target", target.as_str());
            record
        })
        .into_iter()
        .collect();
    under(DRIVE, &records)
}

/// `previews.rec` of `previews`, by request.
pub fn previews_text(previews: &BTreeMap<u64, Record>) -> String {
    under(PREVIEWS, &previews.values().cloned().collect::<Vec<_>>())
}

/// `unleased.rec` of `report`'s unleased places in the repositories of
/// `kept`, each by its place, in the order of their places.
pub fn unleased_text(report: &Report, kept: &[KeptRepository]) -> String {
    let records: Vec<Record> = report
        .unleased
        .iter()
        .filter(|(_, place)| {
            kept.iter()
                .any(|kept| kept.address.eq_ignore_ascii_case(&place.repository))
        })
        .map(|(place, unleased)| {
            let mut record = Record::new();
            record.push("Place", place.as_str());
            record.push("Repository", unleased.repository.as_str());
            record.push("At", unleased.status.at.to_string());
            record.push("Status", unleased.status.text.as_str());
            record
        })
        .collect();
    under(UNLEASED, &records)
}

/// A preview's record: its request, its outcome, sluice's answer as carried
/// as its `Text`, sluice's listing as carried as its `Status` with
/// `Listed`, its `Words`, and its `At`, the status's time where a status is
/// carried, else the answer's.
fn preview_record(number: u64, previewed: &Previewed) -> Record {
    let mut record = Record::new();
    record.push("Request", number.to_string());
    record.push("Outcome", outcome(previewed.outcome));
    record.push_optional("Text", previewed.text.as_deref());
    if let Some(status) = &previewed.status {
        record.push("Status", status.text.as_str());
        record.push("Listed", if status.listed { "yes" } else { "no" });
    }
    record.push_optional("Words", previewed.words.as_deref());
    let at = previewed
        .status
        .as_ref()
        .map_or(previewed.at, |status| status.at);
    record.push("At", at.to_string());
    record
}

/// The launches of partition `label` whose status `places.rec` holds, as
/// [`texts`] forms it from `report`: each request launched at a place with
/// a status, and each role's latest run with a status. The answer to a
/// report whose branch is written names these taken.
pub fn statuses_held(label: &str, report: &Report) -> BTreeSet<Id> {
    let mut held: BTreeSet<Id> = report
        .launches
        .iter()
        .filter(|(id, launched)| {
            matches!(ids::named(label, id), Some(Named::Request(_)))
                && launched.answer.place_dir.is_some()
                && launched.status.is_some()
        })
        .map(|(id, _)| id.clone())
        .collect();
    for (role, runs) in roles::runs(label, report) {
        if let Some(run) = runs.last().filter(|run| run.launched.status.is_some()) {
            held.insert(ids::run(label, &role, run.k));
        }
    }
    held
}

/// The files of partition `label` on `host`'s branch, formed from `report`
/// and the claims standing: one `Answer` per request the report answers and
/// per claim whose launch it does not, one `Place` per request launched
/// with a status, and one `Run` per role for its latest run, by its address
/// in `addresses`; `repositories.rec` of `kept`, the repositories of the
/// partition's drive the runner keeps; `drive.rec` of the target that
/// `targets` gives the partition's drive; and `previews.rec`, one `Preview`
/// per preview request the report answers, where the report holds one, or
/// the descriptor alone where it holds none and the tip, as `previews_held`
/// says, holds the file; and `unleased.rec` of each unleased place in
/// `kept`'s repositories, where the report holds one, or the descriptor
/// alone where the tip, as `unleased_held` says, holds the file.
#[allow(clippy::too_many_arguments)]
pub fn texts(
    label: &str,
    host: &str,
    version: &str,
    since: &str,
    report: &Report,
    claims: &[Record],
    addresses: &BTreeMap<String, String>,
    kept: &[KeptRepository],
    targets: &BTreeMap<String, String>,
    previews_held: bool,
    unleased_held: bool,
) -> Texts {
    let mut answers: BTreeMap<u64, Record> = claims
        .iter()
        .filter_map(|claim| Some((claim.get("Request").and_then(whole)?, claim.clone())))
        .collect();
    let statuses = statuses_held(label, report);
    let mut places = BTreeMap::new();
    for (id, launched) in &report.launches {
        if let Some(Named::Request(n)) = ids::named(label, id) {
            answers.insert(n, answer_record(n, &launched.answer));
            if let (true, Some(place), Some(status)) = (
                statuses.contains(id),
                &launched.answer.place_dir,
                &launched.status,
            ) {
                let mut record = Record::new();
                record.push("Request", n.to_string());
                record.push("Place", place.as_str());
                record.push("At", status.at.to_string());
                record.push("Status", status.text.as_str());
                places.insert(n, record);
            }
        }
    }
    for (id, acted) in &report.acts {
        if let Some(Named::Request(n)) = ids::named(label, id) {
            let mut record = Record::new();
            record.push("Request", n.to_string());
            record.push("Outcome", outcome(acted.outcome));
            record.push_optional("Words", acted.words.as_deref());
            record.push("At", acted.at.to_string());
            answers.insert(n, record);
        }
    }
    let mut previews = BTreeMap::new();
    for (id, previewed) in &report.previews {
        if let Some(Named::Request(n)) = ids::named(label, id) {
            previews.insert(n, preview_record(n, previewed));
        }
    }
    let mut runs = BTreeMap::new();
    for (role, held) in roles::runs(label, report) {
        let Some(run) = held.last() else { continue };
        let address = addresses
            .get(&role)
            .cloned()
            .unwrap_or_else(|| format!("{label}/{role}"));
        let answer = &run.launched.answer;
        let status = run
            .launched
            .status
            .as_ref()
            .filter(|_| statuses.contains(&ids::run(label, &role, run.k)));
        let refused = run
            .done
            .filter(|done| done.outcome == Outcome::Refused)
            .and_then(|done| done.words.as_deref());
        let mut record = Record::new();
        record.push("Address", address.as_str());
        record.push_optional("Place", answer.place_dir.as_deref());
        record.push(
            "At",
            status.map_or(answer.at, |status| status.at).to_string(),
        );
        record.push_optional("Status", status.map(|status| status.text.as_str()));
        record.push_optional("Words", refused.or(answer.words.as_deref()));
        runs.insert(address, record);
    }
    Texts {
        runner: runner_text(host, version, since),
        answers: answers_text(&answers),
        places: places_text(&places, &runs),
        repositories: repositories_text(kept),
        drive: drive_text(label, targets),
        previews: (!previews.is_empty() || previews_held).then(|| previews_text(&previews)),
        unleased: {
            let text = unleased_text(report, kept);
            (text != under(UNLEASED, &[]) || unleased_held).then_some(text)
        },
    }
}

/// What a write changes, as its commit names it: `runner`, then
/// `answers <n>…`, `places <n>…`, `runs <address>…`, `repositories
/// <address>…`, `drive <label>`, `previews <n>…` and `unleased <place>…`,
/// each naming the records added, changed or removed; none where every
/// file's text is the tip's.
pub fn what(old: &read::RunnerFiles, new: &Texts) -> Option<String> {
    let changed = new
        .by_path()
        .into_iter()
        .any(|(path, text)| old.get(path).cloned().flatten().as_ref() != Some(text));
    if !changed {
        return None;
    }
    let mut parts = Vec::new();
    if old.get("runner.rec").cloned().flatten().as_ref() != Some(&new.runner) {
        parts.push("runner".to_string());
    }
    for (path, set, key, name) in [
        ("answers.rec", "Answer", "Request", "answers"),
        ("places.rec", "Place", "Request", "places"),
        ("places.rec", "Run", "Address", "runs"),
        (
            "repositories.rec",
            "Repository",
            "Repository",
            "repositories",
        ),
        ("drive.rec", "Drive", "Drive", "drive"),
        ("previews.rec", "Preview", "Request", "previews"),
        ("unleased.rec", "Unleased", "Place", "unleased"),
    ] {
        let before = keyed(set, key, old.get(path).and_then(Option::as_ref));
        let after = keyed(
            set,
            key,
            match path {
                "answers.rec" => Some(&new.answers),
                "repositories.rec" => Some(&new.repositories),
                "drive.rec" => Some(&new.drive),
                "previews.rec" => new.previews.as_ref(),
                "unleased.rec" => new.unleased.as_ref(),
                _ => Some(&new.places),
            },
        );
        let mut keys: Vec<&String> = before
            .keys()
            .chain(after.keys())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|key| before.get(*key) != after.get(*key))
            .collect();
        keys.sort_by_key(|key| (whole(key), (*key).clone()));
        if !keys.is_empty() {
            let keys: Vec<&str> = keys.iter().map(|key| key.as_str()).collect();
            parts.push(format!("{name} {}", keys.join(" ")));
        }
    }
    Some(match parts.is_empty() {
        true => "files".to_string(),
        false => parts.join(", "),
    })
}

/// The records of `set` in `text`, by their `key`; none where `text` is
/// none or can't be read.
fn keyed(set: &str, key: &str, text: Option<&String>) -> BTreeMap<String, Record> {
    let sets = text
        .and_then(|text| records::read(text).ok())
        .unwrap_or_default();
    records::of(&sets, set)
        .filter_map(|record| Some((record.get(key)?.to_string(), record.clone())))
        .collect()
}

/// Whether `new` adds, changes or removes a `Place` of `old`'s
/// `places.rec`, each keyed by its `Request`: a place's status that a
/// report's commit changes, after which crew's own command runs (Boom
/// decision the-crew-control-plane-runs-crews-command-after-a-report). A
/// role's `Run` is no place, and no bolt's proof.
pub fn places_changed(old: &read::RunnerFiles, new: &Texts) -> bool {
    let before = keyed(
        "Place",
        "Request",
        old.get("places.rec").and_then(Option::as_ref),
    );
    before != keyed("Place", "Request", Some(&new.places))
}

/// Writes `host`'s branch of partition `label` by weir-branch's write,
/// its files `form` gives from the tip's: one commit, `who`
/// `boomdrive@<host>`, its `what` saying what changed, or `told` where one
/// is given. Gives what was written, none where nothing changed.
///
/// `held` is the branch as last read or written, or none where the copy's
/// could not be read, when it is read again. Where the files formed equal
/// its files nothing is started. Otherwise the write is formed on the copy's
/// tip and pushed, and fetches only once the state repository refuses the push
/// (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
/// A landed write leaves in `held` what it wrote, and a failed one the tip
/// it was last formed on, since only a landed push moves the copy past it. A
/// failed push may have landed all the same: the next is then refused, and
/// formed on the tip it left.
pub fn write<F>(
    store: &Store,
    label: &str,
    host: &str,
    told: Option<&str>,
    held: &mut Option<Standing>,
    mut form: F,
) -> Result<Option<String>, String>
where
    F: FnMut(&read::RunnerFiles) -> Result<Texts, String>,
{
    let mut standing = match held.take() {
        Some(standing) => standing,
        None => store.standing(label, host, None)?,
    };
    let Some(changed) = what(&standing.files, &form(&standing.files)?) else {
        *held = Some(standing);
        return Ok(None);
    };
    let branch = store.branch(&runner_branch(label, host));
    let what = told.map_or(changed, str::to_string);
    let who = format!("boomdrive@{host}");
    let clock = OffsetDateTime::now_utc;
    let ask = Ask {
        what: &what,
        who: &who,
        bound: None,
        stale_after: STALE_AFTER,
        clock: &clock,
    };
    // The branch's files once the write formed last has landed.
    let mut landing = read::RunnerFiles::new();
    let written = weir_branch::write(&branch, &ask, |tip| {
        let at = tip.map(Tip::commit);
        if at != standing.commit.as_deref() {
            standing = Standing {
                files: read::files_at(tip)?,
                commit: at.map(str::to_string),
            };
        }
        let old = standing.files.clone();
        let new = form(&old)?;
        let changed: Files = new
            .by_path()
            .into_iter()
            .filter(|(path, text)| old.get(path).cloned().flatten().as_ref() != Some(*text))
            .map(|(path, text)| (path.to_string(), text.clone()))
            .collect();
        landing = old;
        for (path, text) in new.by_path() {
            landing.insert(path, Some(text.clone()));
        }
        Ok(changed)
    });
    let (commit, what) = match written {
        Ok(Written::Landed(landed)) => (Some(landed.commit), Some(what)),
        Ok(Written::Nothing(nothing)) => (nothing.at, None),
        Err(error) => {
            *held = Some(standing);
            return Err(read::one_line(&error.to_string()));
        }
    };
    *held = Some(Standing {
        commit,
        files: landing,
    });
    Ok(what)
}

/// The answers on a branch's tip, by request; none where they can't be
/// read.
pub fn answers_at(files: &read::RunnerFiles) -> BTreeMap<u64, Record> {
    let text = files
        .get("answers.rec")
        .cloned()
        .flatten()
        .unwrap_or_default();
    let sets = records::read(&text).unwrap_or_default();
    records::of(&sets, "Answer")
        .filter_map(|record| Some((record.get("Request").and_then(whole)?, record.clone())))
        .collect()
}

/// When the branch's runner first wrote, as its `runner.rec` holds it.
pub fn since_at(files: &read::RunnerFiles) -> Option<String> {
    let text = files.get("runner.rec").cloned().flatten()?;
    let sets = records::read(&text).ok()?;
    let since = records::of(&sets, "Runner").next()?.get("Since")?;
    Some(since.to_string())
}

/// What of partition `label`'s report is let go: each request launch whose
/// place Flume no longer lists and whose work has left crew's plan at
/// `main`'s tip, and each a drop names that the runner holds unlaunched,
/// whatever the plan holds, with its acts; each role's earlier run once a
/// later one is recorded and its place is over; a role's last run once its
/// record has gone from `roles.rec` and its place is over, each run with
/// its done. Of the previews: each done the report holds, whatever the plan
/// holds, with each bring-up the report holds whose request names the
/// done's `Host`, `Repo` and `Revision`, as written, and was written before
/// it, which the done put away or found gone; then each other bring-up
/// whose work has left crew's plan and which holds no preview up, one
/// refused, or one brought up or held whose status sluice's listing no
/// longer holds. A bring-up written after a done is crew's new ask, and
/// stays.
pub fn let_go(label: &str, host: &str, main: &Main, report: &Report) -> BTreeSet<Id> {
    let mut gone = BTreeSet::new();
    let mut launches = BTreeSet::new();
    for (id, launched) in &report.launches {
        let Some(Named::Request(n)) = ids::named(label, id) else {
            continue;
        };
        let Some(request) = main.request(n) else {
            continue;
        };
        let over = launched.answer.outcome != Outcome::Launched
            || launched
                .status
                .as_ref()
                .is_some_and(|status| !status.listed);
        let dropped = main.dropped(n) && launched.answer.outcome != Outcome::Launched;
        if dropped || (over && !main.plans(request.work())) {
            gone.insert(id.clone());
            launches.insert(n);
        }
    }
    for id in report.acts.keys() {
        let Some(Named::Request(n)) = ids::named(label, id) else {
            continue;
        };
        let Some(request) = main.request(n) else {
            continue;
        };
        let of = request.of();
        let launch_gone = of.is_some_and(|of| {
            launches.contains(&of) || !report.launches.contains_key(&ids::request(label, of))
        });
        if launch_gone && !main.plans(request.work()) {
            gone.insert(id.clone());
        }
    }
    // Each preview the report holds of a request `main` names, a done or
    // a bring-up.
    let previews: Vec<(&Id, &Previewed, &read::Request)> = report
        .previews
        .iter()
        .filter_map(|(id, previewed)| {
            let Some(Named::Request(n)) = ids::named(label, id) else {
                return None;
            };
            Some((id, previewed, main.request(n)?))
        })
        .collect();
    // A done answered goes, with the bring-ups before it of its key.
    for (id, _, done) in previews.iter().filter(|(_, previewed, _)| previewed.done) {
        gone.insert((*id).clone());
        let Some(key) = done.preview_key() else {
            continue;
        };
        let put_away = previews.iter().filter(|(_, previewed, request)| {
            !previewed.done && request.number < done.number && request.preview_key() == Some(key)
        });
        gone.extend(put_away.map(|(earlier, _, _)| (*earlier).clone()));
    }
    // A bring-up goes once its work has left the plan and it is not up.
    for (id, previewed, request) in &previews {
        if previewed.done || gone.contains(*id) {
            continue;
        }
        let unlisted = previewed
            .status
            .as_ref()
            .is_some_and(|status| !status.listed);
        let up = matches!(previewed.outcome, Outcome::Done | Outcome::Held) && !unlisted;
        if !up && !main.plans(request.work()) {
            gone.insert((*id).clone());
        }
    }
    let kept = roles::of_host(main, host);
    for (role, runs) in roles::runs(label, report) {
        let Some(latest) = runs.last().map(|run| run.k) else {
            continue;
        };
        for run in &runs {
            let after_it = run.k < latest || !kept.contains_key(role.as_str());
            if after_it && !run.stands() {
                gone.insert(ids::run(label, &role, run.k));
                gone.insert(ids::done(label, &role, run.k));
            }
        }
    }
    gone.retain(|id| {
        report.launches.contains_key(id)
            || report.acts.contains_key(id)
            || report.previews.contains_key(id)
    });
    gone
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `Place` of request `n` at `/places/p<n>` with `status`.
    fn place(n: u64, status: &str) -> Record {
        let mut record = Record::new();
        record.push("Request", n.to_string());
        record.push("Place", format!("/places/p{n}"));
        record.push("At", "2026-12-03T10:00:00Z");
        record.push("Status", status);
        record
    }

    /// A role's `Run` at `address` with `status`.
    fn run(address: &str, status: &str) -> Record {
        let mut record = Record::new();
        record.push("Address", address);
        record.push("At", "2026-12-03T10:00:00Z");
        record.push("Status", status);
        record
    }

    /// `places.rec` holding `places` and `runs`.
    fn places(places: &[Record], runs: &[Record]) -> String {
        let by = |records: &[Record], key: &str| -> BTreeMap<String, Record> {
            records
                .iter()
                .map(|record| (record.get(key).unwrap().to_string(), record.clone()))
                .collect()
        };
        let places: BTreeMap<u64, Record> = by(places, "Request")
            .into_iter()
            .map(|(n, record)| (n.parse().unwrap(), record))
            .collect();
        places_text(&places, &by(runs, "Address"))
    }

    /// The tip's files, `places.rec` as `text` where one is given.
    fn tip(text: Option<String>) -> read::RunnerFiles {
        let mut files = read::RunnerFiles::new();
        files.insert("places.rec", text);
        files
    }

    /// Texts whose `places.rec` is `text`.
    fn texts(text: String) -> Texts {
        Texts {
            runner: String::new(),
            answers: String::new(),
            places: text,
            repositories: String::new(),
            drive: String::new(),
            previews: None,
            unleased: None,
        }
    }

    /// Each drive by its name with its target.
    fn targets(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(drive, target)| (drive.to_string(), target.to_string()))
            .collect()
    }

    #[test]
    fn a_drives_target_text() {
        let text = drive_text("home", &targets(&[("home", "drv-a"), ("work", "local")]));
        assert_eq!(text, format!("{DRIVE}\nDrive: home\nTarget: drv-a\n"));
        assert!(text.starts_with(DRIVE));
        assert!(!text.contains("work"), "{text}");
    }

    #[test]
    fn a_label_with_no_target_is_the_descriptor_alone() {
        let text = drive_text("home", &targets(&[("family", "local"), ("work", "drv-b")]));
        assert_eq!(text, DRIVE);
        assert_eq!(drive_text("home", &BTreeMap::new()), DRIVE);
    }

    #[test]
    fn a_target_that_changes_is_named_drive() {
        let before = Texts {
            runner: runner_text("host-a", "boomdrive 0.0.0", "2026-12-03T10:00:00Z"),
            answers: answers_text(&BTreeMap::new()),
            places: places(&[place(12, "code")], &[]),
            repositories: repositories_text(&[KeptRepository {
                address: "example/crew".to_string(),
                container_dir: "/data/repositories/example/crew".to_string(),
            }]),
            drive: drive_text("home", &targets(&[("home", "local")])),
            previews: None,
            unleased: None,
        };
        let old: read::RunnerFiles = before
            .by_path()
            .into_iter()
            .map(|(path, text)| (path, Some(text.clone())))
            .collect();
        let after = Texts {
            drive: drive_text("home", &targets(&[("home", "drv-a")])),
            ..before.clone()
        };
        assert_eq!(what(&old, &before), None);
        assert_eq!(what(&old, &after), Some("drive home".to_string()));
        assert!(!places_changed(&old, &after));
    }

    #[test]
    fn places_changed_by_a_place_added_changed_or_removed() {
        let one = places(&[place(12, "code")], &[]);
        assert!(places_changed(&tip(None), &texts(one.clone())));
        assert!(places_changed(
            &tip(Some(places(&[], &[]))),
            &texts(one.clone())
        ));
        assert!(places_changed(
            &tip(Some(one.clone())),
            &texts(places(&[place(12, "landed")], &[]))
        ));
        assert!(places_changed(
            &tip(Some(one.clone())),
            &texts(places(&[], &[]))
        ));
        assert!(places_changed(
            &tip(Some(one.clone())),
            &texts(places(&[place(12, "code"), place(13, "code")], &[]))
        ));
    }

    #[test]
    fn places_changed_by_no_run_and_no_place_that_stands() {
        let one = places(&[place(12, "code")], &[run("home/planner", "idle")]);
        assert!(!places_changed(
            &tip(Some(one.clone())),
            &texts(one.clone())
        ));
        assert!(!places_changed(
            &tip(Some(one)),
            &texts(places(
                &[place(12, "code")],
                &[run("home/planner", "working")]
            ))
        ));
        assert!(!places_changed(&tip(None), &texts(places(&[], &[]))));
    }
}
