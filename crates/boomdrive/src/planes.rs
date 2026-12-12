//! The control planes this binary carries: each implementation's word, as
//! an account's `control_plane` names it, against the function that opens
//! it and the one that enrolls a partition of it, where it has one. The
//! list is data, and the one place outside an implementation that names
//! one: every other module reaches the control planes through
//! `ControlPlane` alone, every plane an account names served as parts side
//! by side, `boomdrive enroll` through [`enroll`], and `boomdrive setup`
//! through [`set_up_entry`]. A control plane that holds the Boomdrive App
//! gives the forge tokens of its accounts' repositories through
//! [`forge_tokens`].

use crate::children::Calls;
use crate::config::{Address, Config, ControlPlaneTable};
use boomdrive_control::{ForgeTokens, Part, Wake};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use weir_resident::children::Run;

/// Where an implementation says what it did and could not do, one line
/// each.
pub type Say = Box<dyn FnMut(String) + Send>;

/// What makes the say of each part an implementation opens, by its
/// label.
pub type SayFor<'a> = &'a dyn Fn(&str) -> Say;

/// What makes the wake of each part an implementation opens, by its
/// label, which it calls when its control plane pushes that part's work.
pub type WakeFor<'a> = &'a dyn Fn(&str) -> Wake;

/// Opens an implementation from its own table, `[control_plane.<type>]`,
/// of the configuration file `file`, keeping what it keeps under the
/// runner's data directory, each part making a control pass each
/// `poll_interval`, as its parts: at least one, each label once, in its
/// table's order, each handed the say and the wake made for its label, so
/// each part runs on its own (no-drive-delays-another-drives-work), and
/// given `calls`, the runner's child calls: the plain call, through which
/// each process it starts runs, the halting call, through which each call
/// to a remote it makes for the runner runs and ends at the runner's halt,
/// and the halt, where it makes any
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds;
/// the-runners-processes-go-through-weir-residents-child-call).
pub type Opener = fn(
    table: &toml::Table,
    file: &Path,
    data_dir: &Path,
    poll_interval: Duration,
    say_for: SayFor<'_>,
    wake_for: WakeFor<'_>,
    calls: &Calls,
) -> Result<Vec<Part>, String>;

/// Enrolls the partition `label` of an implementation's own table, of the
/// configuration file `file`, with the one-time token `token` gives, or
/// words saying why it could not be read, each process it starts run
/// through `run`. The implementation asks for the token only once it has
/// found what it refuses before it.
pub type Enroller = fn(
    table: &toml::Table,
    file: &Path,
    label: &str,
    token: Token<'_>,
    run: Arc<dyn Run>,
) -> Result<Enrolled, Refusal>;

/// What gives an enrollment's one-time token when it is asked for, or
/// words saying why it could not be read.
pub type Token<'a> = Box<dyn FnOnce() -> Result<String, String> + 'a>;

/// Opens the forge tokens of an implementation whose control plane holds
/// the Boomdrive App, from its own table, `[control_plane.<type>]`, of the
/// configuration file `file`, reading that table alone, each process its
/// tokens start run through `run`.
pub type TokensOpener =
    fn(table: &toml::Table, file: &Path, run: Arc<dyn Run>) -> Result<Box<dyn ForgeTokens>, String>;

/// Reads an implementation's own table, `[control_plane.<type>]`, of the
/// configuration file `file`, opening nothing and asking nothing of the
/// host: words saying what it refuses, or nothing.
pub type Reader = fn(table: &toml::Table, file: &Path) -> Result<(), String>;

/// An implementation this binary carries.
pub struct Entry {
    /// The word an account's `control_plane` names it by.
    pub word: &'static str,
    pub open: Opener,
    /// Its enrollment, none where its partitions enroll nothing.
    pub enrolling: Option<Enrolling>,
    /// The keys of its table the runner's local layer may set, each taken
    /// whole.
    pub local_keys: &'static [&'static str],
    /// Its own reading of its table, which a local layer's table must
    /// pass to be taken.
    pub read: Reader,
    /// Where its control plane holds the Boomdrive App and mints the
    /// host's forge tokens, what opens them, which `boomdrive forge-token`
    /// and the running runner ask, and the reason the configuration's
    /// `[forge]` is refused beside it; none where the runner holds the
    /// App's key.
    pub holds_the_app: Option<TokensOpener>,
    /// Its setup of a person's drive, none where it sets up none.
    pub set_up: Option<SetUp>,
}

/// An implementation's enrollment of a partition: the enrollment itself,
/// whether its own table names one, and its own table with a partition
/// set, each reading and writing its own keys alone.
pub struct Enrolling {
    pub enroll: Enroller,
    /// Whether its own table `table`, of the configuration file `file`,
    /// names the enrollment of the partition `label` at the control plane
    /// `url`, serving each of `repositories`.
    pub names: fn(
        table: &toml::Table,
        file: &Path,
        url: &str,
        label: &str,
        repositories: &[String],
    ) -> bool,
    /// Its own table with the partition `label` at the control plane
    /// `url`, serving `repositories`, set over `held`, the table as it
    /// stands, where there is one; or why it is refused.
    pub with_partition: PartitionSetter,
}

/// An implementation's own table with the partition `label` at the
/// control plane `url`, serving `repositories`, set over `held`, the
/// table as it stands, of the configuration file `file`; or why it is
/// refused.
pub type PartitionSetter = fn(
    held: Option<&toml::Table>,
    url: &str,
    label: &str,
    repositories: &[String],
    file: &Path,
) -> Result<toml::Table, String>;

/// An implementation's setup of a drive on a host Nix does not manage:
/// what the host holds of the drive's answers, those answers settled, the
/// programs it runs found, and the drive set up. What it holds, settles
/// and finds is its own, carried by the runner from one step to the next
/// unread.
pub struct SetUp {
    /// What the host holds of the drive `drive`: from `table`, the
    /// implementation's own table of the runner's file where there is one,
    /// and from its tool's own files under the home `home`.
    pub held: fn(table: Option<&toml::Table>, home: &Path, drive: &str) -> Held,
    /// The drive's answers, each `asked` gives, else `held`, else the
    /// implementation's own, checked against the drive's `repositories`
    /// before any program runs; refused as the host's to fix.
    pub settle: fn(asked: &Asked, held: &Held, repositories: &[String]) -> Result<Settled, Refusal>,
    /// The programs it runs, each found by `find` on setup's `PATH`, and
    /// what it reads of the host before it writes anything, each program
    /// run through `run`.
    pub prepare: fn(find: Find<'_>, run: &dyn Run) -> Result<Prepared, Refusal>,
    /// The drive set up, each program run through `run`, a tool's refusal
    /// carried with its words.
    pub set_up: fn(
        prepared: &Prepared,
        settled: &Settled,
        drive: &Drive<'_>,
        run: &dyn Run,
    ) -> Result<DriveSetUp, Refusal>,
}

/// What finds a program on setup's `PATH` by its name, none where it is
/// not there.
pub type Find<'a> = &'a dyn Fn(&str) -> Option<PathBuf>;

/// What setup's flags gave an implementation, each as text: none or empty
/// where a flag was not given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// `--state-repository`.
    pub state_repository: Option<String>,
    /// Each `--blueprints`, in order.
    pub blueprints: Vec<String>,
    /// Each `--runs <role> <how>`, in order.
    pub runs: Vec<(String, String)>,
    /// `--review <after_changes> <after_hours>`.
    pub review: Option<(String, String)>,
}

/// What the host holds of a drive's answers, as an implementation read
/// it.
#[derive(Clone, Debug)]
pub struct Held(HeldBy);

#[derive(Clone, Debug)]
enum HeldBy {
    Crew(boomdrive_crew::setup::Held),
}

impl Held {
    /// The state repository the host holds for the drive, where it holds
    /// one: setup asks a terminal for it only where neither its flag nor
    /// this gives it.
    pub fn state_repository(&self) -> Option<&str> {
        match &self.0 {
            HeldBy::Crew(held) => held.state_repository.as_deref(),
        }
    }
}

/// A drive's answers, settled by an implementation.
#[derive(Clone, Debug)]
pub struct Settled(SettledBy);

#[derive(Clone, Debug)]
enum SettledBy {
    Crew(boomdrive_crew::setup::Settled),
}

/// The programs an implementation runs, found, and what it read of the
/// host.
#[derive(Clone, Debug)]
pub struct Prepared(PreparedBy);

#[derive(Clone, Debug)]
enum PreparedBy {
    Crew(boomdrive_crew::setup::Prepared),
}

/// The drive setup sets up: its name, its account, the folder its
/// repositories' views are kept under, each repository it keeps, and the
/// implementation's own table of the runner's file, where there is one.
pub struct Drive<'a> {
    pub drive: &'a str,
    pub account: &'a str,
    pub folder: &'a Path,
    pub kept: &'a [Kept],
    pub table: Option<&'a toml::Table>,
}

/// A repository the drive keeps, with the runner's clone's folder and its
/// view, so the implementation's tool is given the runner's own folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub repository: String,
    pub dir: PathBuf,
    pub checkout: PathBuf,
}

/// A drive set up by an implementation: its own table of the runner's
/// file, with the drive set; its answer, which setup carries as given; a
/// line for each step; and the command that starts its agents, which
/// setup names and runs not, since the runner starts no tool's
/// long-running process.
#[derive(Clone, Debug, PartialEq)]
pub struct DriveSetUp {
    pub table: toml::Table,
    pub answer: serde_json::Value,
    pub lines: Vec<String>,
    pub start: String,
}

/// Each implementation this binary carries, by its word.
pub const PLANES: [Entry; 2] = [
    Entry {
        word: "crew",
        open: crew,
        enrolling: None,
        local_keys: &boomdrive_crew::config::LOCAL_KEYS,
        read: crew_read,
        holds_the_app: None,
        set_up: Some(SetUp {
            held: crew_held,
            settle: crew_settle,
            prepare: crew_prepare,
            set_up: crew_set_up,
        }),
    },
    Entry {
        word: "hosted",
        open: hosted,
        enrolling: Some(Enrolling {
            enroll: hosted_enroll,
            names: hosted_names,
            with_partition: boomdrive_hosted::table::with_partition,
        }),
        local_keys: &boomdrive_hosted::table::LOCAL_KEYS,
        read: hosted_read,
        holds_the_app: Some(hosted_tokens),
        set_up: None,
    },
];

/// A partition enrolled: the control plane's id for the host, which the
/// runner shows and keeps nowhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enrolled {
    pub host: String,
}

/// An enrollment or a drive's setup refused, with words saying why, and
/// whether the host must be fixed, its configuration, its store, its token
/// or setup's answers, before it can go (exit 2), or the control plane or
/// a tool refused it or could not be reached (exit 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub words: String,
    pub host_to_fix: bool,
}

/// crew's implementation, a part for each partition, which never wakes
/// the runner: crew's control plane pushes nothing, its records are read
/// at each pull, and nothing of it waits on `poll_interval`. It is given
/// the runner's halt, at which every read and write of a state repository
/// by weir-branch ends, and the runner's halting call, through which its
/// listing and crew's command run and end at the halt
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
fn crew(
    table: &toml::Table,
    file: &Path,
    data_dir: &Path,
    _poll_interval: Duration,
    say_for: SayFor<'_>,
    _wake_for: WakeFor<'_>,
    calls: &Calls,
) -> Result<Vec<Part>, String> {
    boomdrive_crew::open(table, file, data_dir, say_for, &calls.halt, &calls.halting)
}

/// The hosted control plane's forge tokens, opened from its table, which
/// ask it for each token under the key of a partition served the
/// repository, the key read from the host's store through `run`
/// (a-repositorys-forge-tokens-come-from-the-control-plane-of-its-account).
fn hosted_tokens(
    table: &toml::Table,
    file: &Path,
    run: Arc<dyn Run>,
) -> Result<Box<dyn ForgeTokens>, String> {
    boomdrive_hosted::forge_tokens(table, file, run)
}

/// crew's reading of its table.
fn crew_read(table: &toml::Table, file: &Path) -> Result<(), String> {
    boomdrive_crew::config::read(table, file).map(drop)
}

/// crew's reading of what the host holds of a drive: its partition in
/// crew's table, and its entry in crew's own file under `home`.
fn crew_held(table: Option<&toml::Table>, home: &Path, drive: &str) -> Held {
    let teams = boomdrive_crew::setup::teams_file(home);
    Held(HeldBy::Crew(boomdrive_crew::setup::held(
        table, &teams, drive,
    )))
}

/// crew's settling of a drive's answers.
fn crew_settle(asked: &Asked, held: &Held, repositories: &[String]) -> Result<Settled, Refusal> {
    let HeldBy::Crew(held) = &held.0;
    let asked = boomdrive_crew::setup::Asked {
        state_repository: asked.state_repository.clone(),
        blueprints: asked.blueprints.clone(),
        runs: asked.runs.clone(),
        review: asked.review.clone(),
    };
    boomdrive_crew::setup::settle(&asked, held, repositories)
        .map(|settled| Settled(SettledBy::Crew(settled)))
        .map_err(crew_refusal)
}

/// crew's finding of `hostname`, `gh` and `crew`, and of this host's name.
fn crew_prepare(find: Find<'_>, run: &dyn Run) -> Result<Prepared, Refusal> {
    boomdrive_crew::setup::prepare(find, run)
        .map(|prepared| Prepared(PreparedBy::Crew(prepared)))
        .map_err(crew_refusal)
}

/// crew's setup of a drive: its state repository, `crew drive set`, and
/// its table.
fn crew_set_up(
    prepared: &Prepared,
    settled: &Settled,
    drive: &Drive<'_>,
    run: &dyn Run,
) -> Result<DriveSetUp, Refusal> {
    let PreparedBy::Crew(prepared) = &prepared.0;
    let SettledBy::Crew(settled) = &settled.0;
    let kept: Vec<boomdrive_crew::setup::Kept> = drive
        .kept
        .iter()
        .map(|kept| boomdrive_crew::setup::Kept {
            repository: kept.repository.clone(),
            dir: kept.dir.clone(),
            checkout: kept.checkout.clone(),
        })
        .collect();
    boomdrive_crew::setup::set_up(
        prepared,
        settled,
        drive.drive,
        drive.account,
        drive.folder,
        &kept,
        drive.table,
        run,
    )
    .map(|done| DriveSetUp {
        table: done.table,
        answer: done.answer,
        lines: done.lines,
        start: done.start,
    })
    .map_err(crew_refusal)
}

/// crew's refusal of a setup, as the interface's.
fn crew_refusal(refused: boomdrive_crew::setup::Refusal) -> Refusal {
    Refusal {
        words: refused.words,
        host_to_fix: refused.host_to_fix,
    }
}

/// The hosted implementation's reading of its table.
fn hosted_read(table: &toml::Table, file: &Path) -> Result<(), String> {
    boomdrive_hosted::table::Table::read(table, file).map(drop)
}

/// The hosted control plane's implementation, a part for each partition,
/// whose connections' backoff stops at `poll_interval`
/// (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff), and
/// which keeps nothing under the data directory. It makes no call to a
/// remote by a process, so the runner's halting call is not given it: its
/// key store runs through the runner's plain call.
fn hosted(
    table: &toml::Table,
    file: &Path,
    _data_dir: &Path,
    poll_interval: Duration,
    say_for: SayFor<'_>,
    wake_for: WakeFor<'_>,
    calls: &Calls,
) -> Result<Vec<Part>, String> {
    boomdrive_hosted::open(
        table,
        file,
        poll_interval,
        say_for,
        wake_for,
        calls.run.clone(),
    )
}

/// The hosted implementation's enrollment, its key kept in the host's own
/// credential store
/// (the-hosts-key-is-kept-only-in-the-hosts-credential-store).
fn hosted_enroll(
    table: &toml::Table,
    file: &Path,
    label: &str,
    token: Token<'_>,
    run: Arc<dyn Run>,
) -> Result<Enrolled, Refusal> {
    boomdrive_hosted::enroll(table, file, label, token, run)
        .map(|enrolled| Enrolled {
            host: enrolled.host,
        })
        .map_err(|refused| Refusal {
            words: refused.words,
            host_to_fix: refused.host_to_fix,
        })
}

/// Whether the hosted table `table` names the enrollment of the partition
/// `label` at `url`, serving each of `repositories`.
fn hosted_names(
    table: &toml::Table,
    file: &Path,
    url: &str,
    label: &str,
    repositories: &[String],
) -> bool {
    let (Ok(read), Ok(url)) = (
        boomdrive_hosted::table::Table::read(table, file),
        boomdrive_hosted::table::control_plane_address(url),
    ) else {
        return false;
    };
    read.names(&url, label, repositories)
}

/// The one entry that enrolls a partition, with its enrollment, none
/// where no implementation this binary carries enrolls one.
pub fn enrolling_entry() -> Option<(&'static Entry, &'static Enrolling)> {
    PLANES
        .iter()
        .find_map(|entry| Some((entry, entry.enrolling.as_ref()?)))
}

/// The one entry that sets up a drive, with its setup, none where no
/// implementation this binary carries sets one up.
pub fn set_up_entry() -> Option<(&'static Entry, &'static SetUp)> {
    PLANES
        .iter()
        .find_map(|entry| Some((entry, entry.set_up.as_ref()?)))
}

/// The entry whose word is `word`, none where this binary carries none.
pub fn carried(word: &str) -> Option<&'static Entry> {
    PLANES.iter().find(|entry| entry.word == word)
}

/// The words this binary carries, each quoted, joined by commas.
pub fn words() -> String {
    listed(PLANES.iter())
}

/// Each entry's word, quoted, joined by commas.
fn listed<'a>(entries: impl Iterator<Item = &'a Entry>) -> String {
    let words: Vec<String> = entries.map(|entry| format!("`{}`", entry.word)).collect();
    words.join(", ")
}

/// Opens each implementation whose table `table`, the configuration's
/// `[control_plane]`, holds, of the configuration file `file`, in this
/// list's order, keeping what each keeps under `data_dir`, each part
/// making a control pass each `poll_interval`, as one list of parts, each
/// handed the say and the wake `say_for` and `wake_for` make for its
/// label, and given `calls`, the runner's child calls; or why one could not
/// be opened. A label two parts give is refused, naming both
/// implementations, since the report file keeps each part's share by its
/// label.
pub fn open(
    table: &ControlPlaneTable,
    file: &Path,
    data_dir: &Path,
    say_for: SayFor<'_>,
    wake_for: WakeFor<'_>,
    calls: &Calls,
) -> Result<Vec<Part>, String> {
    let mut parts: Vec<Part> = Vec::new();
    let mut words: Vec<&str> = Vec::new();
    for entry in &PLANES {
        let Some(own) = table.table(entry.word) else {
            continue;
        };
        let opened = (entry.open)(
            own,
            file,
            data_dir,
            table.poll_interval,
            say_for,
            wake_for,
            calls,
        )?;
        for part in opened {
            if let Some(at) = parts.iter().position(|kept| kept.label == part.label) {
                return Err(format!(
                    "{}: the partition `{}` is named by `[control_plane.{}]` and \
                     `[control_plane.{}]`: a part's label is given once on the host",
                    file.display(),
                    part.label,
                    words[at],
                    entry.word
                ));
            }
            parts.push(part);
            words.push(entry.word);
        }
    }
    Ok(parts)
}

/// A control plane's forge tokens, opened, or why they could not be.
pub type Opened = Result<Box<dyn ForgeTokens>, String>;

/// The forge tokens of the control plane that holds the Boomdrive App, of
/// `config`, read from the configuration file `file`, where an account
/// names it: opened from its own table, or why they could not be, with the
/// repositories of every account that names it, whose tokens are asked of
/// it, each process they start run through `run`; none where no account
/// names a plane that holds the App.
pub fn forge_tokens(
    config: &Config,
    file: &Path,
    run: &Arc<dyn Run>,
) -> Option<(Opened, Vec<Address>)> {
    let plane = config.control_plane.as_ref()?;
    PLANES.iter().find_map(|entry| {
        let opener = entry.holds_the_app?;
        let accounts: Vec<_> = config
            .accounts
            .iter()
            .filter(|account| account.control_plane.as_deref() == Some(entry.word))
            .collect();
        if accounts.is_empty() {
            return None;
        }
        let repositories = accounts
            .iter()
            .flat_map(|account| &account.drives)
            .flat_map(|drive| drive.repositories.iter().cloned())
            .collect();
        Some((
            opener(plane.table(entry.word)?, file, run.clone()),
            repositories,
        ))
    })
}

/// Enrolls the partition `label` of the control plane whose implementation
/// enrolls, from its own table in `table`, the configuration's
/// `[control_plane]`, of the configuration file `file`, with the one-time
/// token `token` gives, or words saying why it could not be read, each
/// process it starts run through `run`. Where `table` holds no table of an
/// implementation that enrolls, it is refused as the host's to fix before
/// the token is asked for.
pub fn enroll(
    table: &ControlPlaneTable,
    file: &Path,
    label: &str,
    token: impl FnOnce() -> Result<String, String>,
    run: Arc<dyn Run>,
) -> Result<Enrolled, Refusal> {
    let enrolling = PLANES.iter().find_map(|entry| {
        let enroller = entry.enrolling.as_ref()?.enroll;
        Some((enroller, table.table(entry.word)?))
    });
    let Some((enroller, own)) = enrolling else {
        return Err(Refusal {
            words: format!(
                "{}: no account names a control plane that enrolls: `boomdrive enroll` enrolls a \
                 partition of {}",
                file.display(),
                listed(PLANES.iter().filter(|entry| entry.enrolling.is_some()))
            ),
            host_to_fix: true,
        });
    };
    enroller(own, file, label, Box::new(token), run)
}

#[cfg(test)]
mod tests {
    use super::carried;
    use std::path::Path;
    use std::sync::Arc;
    use weir_resident::children::Run;

    /// crew's entry holds no App, and the hosted control plane's opens its
    /// forge tokens from a hosted table, reading that table alone, so
    /// opening them asks no store and no control plane anything.
    #[test]
    fn only_the_hosted_control_plane_holds_the_app() {
        let crew = carried("crew").expect("crew's entry");
        assert!(crew.holds_the_app.is_none());
        let hosted = carried("hosted").expect("the hosted entry");
        let opener = hosted
            .holds_the_app
            .expect("the hosted control plane holds the App");
        let table: toml::Table = toml::from_str(
            "url = \"https://control.example\"\n\n[[partitions]]\nlabel = \"home\"\n\
             repositories = [\"example/app\"]\n",
        )
        .expect("a hosted table");
        let file = Path::new("/h/.config/boomdrive/config.toml");
        let run: Arc<dyn Run> = Arc::new(weir_resident::kit::Scripted::default());
        assert!(opener(&table, file, run.clone()).is_ok());
        let unread = opener(&toml::Table::new(), file, run)
            .err()
            .expect("a table with no url is refused");
        assert!(
            unread.contains("/h/.config/boomdrive/config.toml"),
            "{unread}"
        );
    }
}
