//! The control pass. It takes the runner's report, reads the host from
//! Flume's status, hands the hello to the pull, and carries each want the
//! pull gives on a thread of its own as soon as the pull gives it, so no
//! want waits on another want's command ([`crate::hands`]). A pull's
//! launches take the stream's room in the control plane's order, and each
//! runs at once; an act on a launch waits only until that launch is made
//! and for the acts before it on the same launch; acts on different
//! launches run side by side. Each answer comes back over the part's
//! channel and goes up in the part's next send, which waits on no command
//! and on no pass's end: between its passes a part takes each answer as it
//! comes, starts what waited on it, and sends ([`Carrier::collect`]). A
//! want being carried is not taken again from a later pull, and an answer
//! for a lease the control plane let go or refused while its command ran
//! is not reported
//! (each-leased-event-names-its-lease-and-each-act-runs-once).
//! `run --once`'s one pass, and [`Carrier::pass`], wait for every command
//! they started before they carry the statuses and send.
//!
//! The pass carries each place's status against Flume's listing as it
//! stands once the answers it took are made, opens each terminal pulled,
//! and sends the whole report. It then confirms to Flume, as the runner,
//! the ends Flume still lists owed to it, in the order of their numbers in
//! the host's feed, and stops at the first it may not confirm, since Flume
//! takes a confirm as delivering every earlier end owed to the runner: so
//! no end leaves Flume before its control plane holds it
//! (the-runner-confirms-as-boomdrive-in-feed-order-only). An end of a
//! place's status it may confirm once its control plane has taken a
//! report holding that status. An end on a place no launch it carries
//! holds, such as Flume's fix of a base place it launched, which takes the
//! base place's recipients, or the place of a launch its control plane let
//! go, it may confirm at once, since no control plane takes it. An act on
//! a place the listing read before the pull does not hold reads Flume's
//! status of the place first, and takes Flume's refusal of it as its answer
//! (flume-refuses-an-act-on-a-place-it-does-not-hold). A drop Flume
//! refuses as its agent not quiet is asked again, forced, once
//! [`DROP_WAIT`] has passed on the runner's clock, and the act is answered
//! as Flume answers that forced drop; a drop refused for any other reason
//! is answered in Flume's words and never forced. The runner takes only
//! what it was offered, launches only through Flume's command line, and
//! carries each answer as Flume gave it
//! (a-host-runs-only-the-work-that-planning-or-a-person-asked-for,
//! flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room). It
//! reaches its control plane only through `ControlPlane`, and acts on no
//! place it did not launch, but for confirming the ends Flume owes it.
//! Work under a lease that has lapsed by the
//! pass's clock waits for a live one
//! (an-expired-offer-is-neither-launched-nor-acted-on). A preview its
//! control plane asks for is brought up in a repository the runner keeps
//! by sluice's own preview command, on a thread of its own once every
//! launch its pull offers is under way, its ask awaited no longer than the
//! runner's patience; sluice's listing of it is carried until sluice lists
//! it no more; and on its done, only what the runner asked sluice for is
//! put away, by sluice's own release, with no output of a command carried
//! (sluice-starts-a-preview-only-at-the-clouds-asking). A pass is over one
//! part of the control plane, and no part's pass waits on another's
//! (no-drive-delays-another-drives-work): it reads and saves that part's
//! share of the report file alone, and each of its lines names the part's
//! label after `boomdrive:`. Each act is said on standard error, one line
//! each, prefixed with its id, which is the part's own, and a pass that
//! changes nothing says nothing.

use crate::attached::{self, Attachments, CloudDrive, Named, Target, Unattached};
use crate::config::{Address, Config, Drive};
use crate::flume::{self, Flume, LaunchArgs, Reply, Unrun};
use crate::git::Git;
use crate::hands::{self, ActRan, Done, Flight, Job, Ran, Underway};
use crate::hello::{self, Tools};
use crate::locks::Locks;
use crate::report::{self, ReportFile};
use crate::run::Notices;
use crate::sluice::{self, Asked, Sluice};
use crate::status::{self, Status, Unkept};
use crate::terminal::Relays;
use crate::{clone, facts, inbox};
use boomdrive_control::{
    Act, ActSort, Acted, Answer, At, Carried, Carrying, Command, CommandSort, Commanded,
    ControlPlane, EntryRefused, Id, Inbox, InboxCarried, InboxFile, KeptRepository, Launched,
    Lease, Offer, Outcome, Preview, Previewed, Report, Reported, ToolVersion, UnkeptRepository,
    Unleased, Unread, Unsent, Want,
};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::time::Instant;

/// How long the runner waits, after Flume refused a drop as its agent not
/// quiet, before it asks Flume again, forced: time for an agent ending
/// its turn to go quiet, and little for a dropped agent to submit.
pub const DROP_WAIT: Duration = Duration::from_secs(60);

/// How the runner keeps the repository a launch names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keeping {
    /// The configuration names it, and its clone is made in this
    /// container.
    Ready(PathBuf),
    /// The configuration names it, and its clone is not yet made.
    NotYet,
    /// The configuration does not name it, and no clone of it is made.
    NotNamed,
    /// The configuration does not name it, and its clone stands in this
    /// container, dropped: the keeper fetches it no more, and keeps it only
    /// while something holds it.
    Dropped(PathBuf),
}

/// The repositories the runner keeps, as a control pass reads them.
pub trait Clones {
    /// How the runner keeps the repository at `address`, `owner/name`.
    fn keeping(&self, address: &str) -> Keeping;
    /// Each address the configuration names whose clone is made, in the
    /// configuration's order and as it writes each.
    fn made(&self) -> Vec<String>;
    /// Each address whose clone stands while the configuration does not
    /// name it, as its clone is found.
    fn dropped(&self) -> Vec<String>;
    /// Each drive of the configuration, by its name, with each address it
    /// names whose clone is made, in the configuration's order and as it
    /// writes each, at its clone's container. A drive none of whose
    /// clones is made is given with none, and an address no drive names
    /// is given in none.
    fn drives(&self) -> BTreeMap<String, Vec<KeptRepository>>;
    /// Each drive of the configuration, by its name, with each address it
    /// names whose clone is not made and that the runner's status names,
    /// its folder left, else its clone not made, in the configuration's
    /// order and as it writes each, with the words the status's line gives
    /// after its address. A drive that names none is given with none
    /// (the-runner-reports-each-repository-it-leaves-and-why).
    fn unkept(&self) -> BTreeMap<String, Vec<UnkeptRepository>>;
    /// Each address whose clone stands, named or dropped, with its clone's
    /// container, as its clone is found.
    fn containers(&self) -> Vec<(String, PathBuf)>;
    /// The configured drive that keeps `address`: its name, with the cloud
    /// drive it names by its `cloud_id` or takes from the registered layer,
    /// where it names or takes one; none where no drive keeps `address`
    /// (a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names).
    fn drive_of(&self, address: &str) -> Option<ConfiguredDrive>;
    /// Each drive of the configuration, with the cloud drive it names by
    /// its `cloud_id` or takes from the registered layer, where it names or
    /// takes one, in the configuration's order: a drive none of whose
    /// clones is made among them.
    fn configured(&self) -> Vec<ConfiguredDrive>;
}

/// The drive of the configuration that keeps a repository: its name, and
/// the cloud drive it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredDrive {
    /// The drive's name, its key in the configuration.
    pub name: String,
    /// The id of the drive in the cloud it names: its `cloud_id` where
    /// either layer sets one, else the one it takes from the registered
    /// layer; none where it names none and takes none.
    pub cloud_id: Option<String>,
}

/// The runner's clones against its configuration: `Clones` on a host.
#[derive(Clone, Debug)]
pub struct Configured {
    named: Vec<Address>,
    /// Each drive the host keeps, the configuration's then the
    /// attachments' own, with the addresses it keeps, its own in the
    /// file's order then those registered to it, and the drive in the
    /// cloud it names.
    drives: Vec<Drive>,
    clones: Vec<(Address, PathBuf)>,
    /// The runner's status, as the control pass read it, which names each
    /// repository the runner does not keep: none where it was not read.
    status: Status,
}

impl Configured {
    /// `clones`, as `clone::find` gives them, against `config`.
    pub fn new(config: &Config, clones: Vec<clone::Found>) -> Configured {
        let drives: Vec<Drive> = config.drives().cloned().collect();
        Configured {
            named: drives
                .iter()
                .flat_map(|drive| drive.kept().cloned())
                .collect(),
            drives,
            clones: clones
                .into_iter()
                .map(|found| (found.address, found.container))
                .collect(),
            status: Status::default(),
        }
    }

    /// These clones with the runner's status in `data`, read once for the
    /// control pass, from which [`Clones::unkept`] names each repository
    /// the runner does not keep. A status that is missing or does not
    /// read is taken as naming none, and no line is said of it: the
    /// keeping pass names it, and writes it whole
    /// (the-runner-reports-each-repository-it-leaves-and-why).
    pub fn read_status(self, data: &Path) -> Configured {
        Configured {
            status: status::read(data).ok().flatten().unwrap_or_default(),
            ..self
        }
    }

    /// The status's entry naming `address` unkept: its folder left, else
    /// its clone not made, compared as GitHub compares addresses.
    fn unkept_entry(&self, address: &Address) -> Option<Unkept<'_>> {
        let names = |written: &str| Address::parse(written).is_ok_and(|of| of == *address);
        let left = self
            .status
            .folders_left
            .iter()
            .find(|entry| names(&entry.address));
        let not_cloned = || {
            self.status
                .not_cloned
                .iter()
                .find(|entry| names(&entry.address))
        };
        left.map(Unkept::FolderLeft)
            .or_else(|| not_cloned().map(Unkept::NotCloned))
    }

    fn container(&self, address: &Address) -> Option<&PathBuf> {
        self.clones
            .iter()
            .find(|(made, _)| made == address)
            .map(|(_, container)| container)
    }
}

impl Clones for Configured {
    fn keeping(&self, address: &str) -> Keeping {
        let Ok(address) = Address::parse(address) else {
            return Keeping::NotNamed;
        };
        if !self.named.contains(&address) {
            return match self.container(&address) {
                Some(container) => Keeping::Dropped(container.clone()),
                None => Keeping::NotNamed,
            };
        }
        match self.container(&address) {
            Some(container) => Keeping::Ready(container.clone()),
            None => Keeping::NotYet,
        }
    }

    fn made(&self) -> Vec<String> {
        self.named
            .iter()
            .filter(|address| self.container(address).is_some())
            .map(Address::to_string)
            .collect()
    }

    fn dropped(&self) -> Vec<String> {
        self.clones
            .iter()
            .filter(|(address, _)| !self.named.contains(address))
            .map(|(address, _)| address.to_string())
            .collect()
    }

    fn drives(&self) -> BTreeMap<String, Vec<KeptRepository>> {
        self.drives
            .iter()
            .map(|drive| {
                let kept = drive
                    .kept()
                    .filter_map(|address| {
                        self.container(address).map(|container| KeptRepository {
                            address: address.to_string(),
                            container_dir: container.to_string_lossy().into_owned(),
                        })
                    })
                    .collect();
                (drive.name.clone(), kept)
            })
            .collect()
    }

    fn unkept(&self) -> BTreeMap<String, Vec<UnkeptRepository>> {
        self.drives
            .iter()
            .map(|drive| {
                let unkept = drive
                    .kept()
                    .filter(|address| self.container(address).is_none())
                    .filter_map(|address| {
                        self.unkept_entry(address).map(|entry| UnkeptRepository {
                            address: address.to_string(),
                            why: status::words(entry),
                        })
                    })
                    .collect();
                (drive.name.clone(), unkept)
            })
            .collect()
    }

    fn containers(&self) -> Vec<(String, PathBuf)> {
        self.clones
            .iter()
            .map(|(address, container)| (address.to_string(), container.clone()))
            .collect()
    }

    fn drive_of(&self, address: &str) -> Option<ConfiguredDrive> {
        let address = Address::parse(address).ok()?;
        let drive = self
            .drives
            .iter()
            .find(|drive| drive.kept().any(|kept| *kept == address))?;
        Some(ConfiguredDrive {
            name: drive.name.clone(),
            cloud_id: drive.cloud().map(str::to_string),
        })
    }

    fn configured(&self) -> Vec<ConfiguredDrive> {
        self.drives
            .iter()
            .map(|drive| ConfiguredDrive {
                name: drive.name.clone(),
                cloud_id: drive.cloud().map(str::to_string),
            })
            .collect()
    }
}

/// What a control pass of one part runs over.
pub struct Carrier<'a> {
    /// The part's label, which each of the pass's own lines names.
    pub label: &'a str,
    pub flume: &'a dyn Flume,
    pub sluice: &'a dyn Sluice,
    /// git, for an inbox read from its clone.
    pub git: &'a Git,
    pub clones: &'a dyn Clones,
    pub tools: &'a dyn Tools,
    /// Told of each landing the pass reads, so its repository is kept at
    /// once.
    pub notices: &'a Notices,
    /// The runner's control directory, `<data>/control`: the folder its
    /// briefs pass through.
    pub control_dir: &'a Path,
    /// The one report file, of which the pass reads and saves its part's
    /// share alone.
    pub report: &'a ReportFile,
    /// Each clone's lock, which a launch into the clone holds shared.
    pub locks: &'a Locks,
    /// The terminals relaying, kept across passes: the pass opens each
    /// terminal pulled, and closes those on a launch it lets go.
    pub relays: &'a Relays,
    /// Whether the last pull was read, kept across passes.
    pub reach: &'a Reach,
    /// What was last said of Flume's version, kept across passes.
    pub least: &'a Least,
    /// The host's attachments, read at each launch's turn for the drive
    /// it names.
    pub attachments: &'a Attachments,
    /// What was last said of each drive whose cloud drive no attachment
    /// names, kept across passes.
    pub unattached: &'a Unattached,
    /// The places the part was last given that it did not launch, kept
    /// across passes, so a place carried again as it stood keeps its time.
    pub elsewhere: &'a Elsewhere,
    /// The runner's pause, on its clock until its stop, which a drop asked
    /// again forced waits [`DROP_WAIT`] on.
    pub pause: hands::Pause<'a>,
}

/// The places in kept repositories a part was last given that it did not
/// launch, kept across its control passes and never written.
#[derive(Debug, Default)]
pub struct Elsewhere {
    last: RefCell<BTreeMap<String, Unleased>>,
}

impl Elsewhere {
    /// Each place Flume's listing, `text`, holds in a clone of
    /// `containers`, each an address with its clone's container, whose mark
    /// is not the runner's of a launch `share` holds: by its location as
    /// Flume printed it, with the address and its entry as Flume printed
    /// it, read `now`, or when it was last given where it stands as it
    /// stood. What it gives is kept for the next pass.
    fn read(
        &self,
        text: &str,
        containers: &[(String, PathBuf)],
        share: &Report,
        now: At,
    ) -> BTreeMap<String, Unleased> {
        let launched: Vec<String> = share.launches.keys().map(mark).collect();
        let mut last = self.last.borrow_mut();
        let given: BTreeMap<String, Unleased> = facts::raw_places(text)
            .into_iter()
            .filter_map(|(entry, raw)| {
                let place = facts::location(&entry)?.to_string();
                if facts::mark(&entry).is_some_and(|marked| launched.iter().any(|m| m == marked)) {
                    return None;
                }
                let repository = entry.get("repository")?.as_str()?;
                let (address, _) = containers
                    .iter()
                    .find(|(_, container)| container.as_path() == Path::new(repository))?;
                let at = match last.get(&place) {
                    Some(was) if was.status.text == raw && was.repository == *address => {
                        was.status.at
                    }
                    _ => now,
                };
                let unleased = Unleased {
                    repository: address.clone(),
                    status: Carried {
                        text: raw,
                        at,
                        listed: true,
                    },
                };
                Some((place, unleased))
            })
            .collect();
        *last = given.clone();
        given
    }
}

/// Whether the control plane's last pull was read, kept across control
/// passes, so its reach is said once each way: when a pull first cannot be
/// read, with the pull's words, and when one is next read, and at no pass
/// between
/// (a-tool-says-one-line-when-the-cloud-goes-and-one-when-it-returns). The
/// first pull is said unread as one after a pull that was read.
#[derive(Debug, Default)]
pub struct Reach {
    unread: Cell<bool>,
}

impl Reach {
    /// Takes a pull of the part `label` that could not be read, with the
    /// pull's `words`.
    fn unread(&self, label: &str, words: &str, say: &mut dyn FnMut(String)) {
        if !self.unread.replace(true) {
            say(format!(
                "boomdrive: {label}: the control plane could not be read: {words}"
            ));
        }
    }

    /// Takes a pull of the part `label` that was read.
    fn read(&self, label: &str, say: &mut dyn FnMut(String)) {
        if self.unread.replace(false) {
            say(format!(
                "boomdrive: {label}: the control plane is read again"
            ));
        }
    }
}

/// What the runner last said of Flume's version, kept across control
/// passes beside its reach, so a Flume older than the least the runner
/// launches with is said once while it lasts: at the first pass that reads
/// it so, and again only once what Flume says changes.
#[derive(Debug, Default)]
pub struct Least {
    said: RefCell<Option<String>>,
}

impl Least {
    /// Takes Flume's `version` as the part `label`'s hello read it, and
    /// gives why no launch is made, where Flume printed a version older
    /// than [`flume::LEAST`] or none; else none, where it runs with the
    /// least, or is missing, whose launch is tried and named as it fails.
    fn read(
        &self,
        label: &str,
        version: Option<&ToolVersion>,
        say: &mut dyn FnMut(String),
    ) -> Option<String> {
        let Some(ToolVersion::Printed(printed)) = version else {
            return None;
        };
        let Err(words) = flume::runs_with(printed) else {
            self.said.replace(None);
            return None;
        };
        if self.said.borrow().as_deref() != Some(words.as_str()) {
            say(format!("boomdrive: {label}: {words}"));
            self.said.replace(Some(words.clone()));
        }
        Some(words)
    }
}

/// What a control pass leaves for the loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passed {
    /// The earliest expiry of a lease the report holds not yet lapsed at
    /// the pass's end, where one has an expiry.
    pub expires: Option<At>,
    /// Whether the pass pulled and the control plane took its report,
    /// which is what `boomdrive run --once` asks of a control pass. A tool
    /// that could not run is named, and does not count against it.
    pub reported: bool,
}

impl Passed {
    /// When the control pass after this one, which began at `began` and
    /// ended at `ended`, is due, each `poll_interval`, by the clock as it
    /// reads now: [`next_due`], with the time left of the earliest lease
    /// not yet lapsed.
    pub fn next_due(&self, began: Instant, ended: Instant, poll_interval: Duration) -> Instant {
        let left = self.expires.and_then(|expires| left(expires, At::now()));
        next_due(began, ended, poll_interval, left, self.reported)
    }
}

impl Carrier<'_> {
    /// One of the pass's own lines, naming the part's label.
    fn line(&self, words: &str) -> String {
        format!("boomdrive: {}: {words}", self.label)
    }

    /// One control pass of the part whose control plane is `plane`, each
    /// line said to `say` as it is said, which waits for every command it
    /// started before it carries the statuses and sends, as `run --once`'s
    /// pass does. Its report is the part's share of the report file, where
    /// the file holds it, else what the pull gives back.
    pub fn pass(&self, plane: &mut dyn ControlPlane, say: &mut dyn FnMut(String)) -> Passed {
        hands::carried(
            self.flume,
            self.sluice,
            self.locks,
            &|| {},
            self.pause,
            |carrying| self.carry(plane, carrying, true, say),
        )
    }

    /// One control pass of a part that carries its commands across its
    /// passes on `carrying`: the pass starts each want's command and waits
    /// on none, so the part's next pull, listing, report and settle keep
    /// their own pace. Each answer that came back since the part last took
    /// one is taken first.
    pub fn carry_pass(
        &self,
        plane: &mut dyn ControlPlane,
        carrying: &Underway,
        say: &mut dyn FnMut(String),
    ) -> Passed {
        self.carry(plane, carrying, false, say)
    }

    /// Takes each answer that came back on `carrying` since the part last
    /// took one, between its passes, starts each act or preview of the
    /// last pull that waited on one of them, and sends the part's share
    /// where it changed, so no answer waits for the next pass.
    /// Nothing is pulled and no listing read: Flume's is the last pass's.
    /// Where the share cannot be read, the answers wait for the pass that
    /// reads it.
    pub fn collect(
        &self,
        plane: &mut dyn ControlPlane,
        carrying: &Underway,
        say: &mut dyn FnMut(String),
    ) {
        self.taking(plane, carrying, false, say);
    }

    /// Waits for every command in flight on `carrying` to end, as a part
    /// does once the runner stops, takes their answers and sends them,
    /// starting nothing more: a command once started is left to finish,
    /// and its answer reported once
    /// (each-leased-event-names-its-lease-and-each-act-runs-once).
    pub fn finish(
        &self,
        plane: &mut dyn ControlPlane,
        carrying: &Underway,
        say: &mut dyn FnMut(String),
    ) {
        self.taking(plane, carrying, true, say);
    }

    /// Takes the answers `carrying` holds, every one in flight where
    /// `finish`, then starts what waited on them unless `finish`, and sends
    /// the share where it changed.
    fn taking(
        &self,
        plane: &mut dyn ControlPlane,
        carrying: &Underway,
        finish: bool,
        say: &mut dyn FnMut(String),
    ) {
        let done = if finish {
            carrying.all()
        } else {
            carrying.arrived()
        };
        if done.is_empty() {
            return;
        }
        let kept = match self.report.share(self.label, &|id| plane.owns(id)) {
            Ok(kept) => kept.unwrap_or_default(),
            Err(why) => {
                say(self.line(&format!("{why}: the answers made wait for the next pass")));
                return;
            }
        };
        let wants = carrying.wants();
        let listing = carrying.listing();
        let mut work = Work {
            carrier: self,
            plane,
            carrying,
            wants: &wants,
            saved: kept.clone(),
            report: kept,
            room: Room::read(None),
            listing,
            below_least: None,
            ran: false,
            now: At::now(),
            unsent: false,
            halted: false,
            stopping: finish,
        };
        work.take(done, say);
        if !finish && work.save(say) {
            work.followers(false, say);
        }
        if work.save(say) && work.unsent {
            work.send(say);
        }
    }

    /// One control pass on `carrying`, waiting for every command it
    /// started where `wait`.
    fn carry(
        &self,
        plane: &mut dyn ControlPlane,
        carrying: &Underway,
        wait: bool,
        say: &mut dyn FnMut(String),
    ) -> Passed {
        // The pass's clock, read once, by which the work under each lease
        // is judged (an-expired-offer-is-neither-launched-nor-acted-on).
        let now = At::now();
        let kept = match self.report.share(self.label, &|id| plane.owns(id)) {
            Ok(kept) => kept,
            Err(why) => {
                say(self.line(&format!("{why}: nothing carried this pass")));
                return Passed {
                    expires: None,
                    reported: false,
                };
            }
        };
        let saved = kept.clone().unwrap_or_default();
        let drives = self.clones.drives();
        let folders = hello::folders(&drives);
        let mut status = self.flume.status(&folders);
        let listing = listing_of(&status, self.label, say);
        let mut hello = hello::hello(
            self.tools,
            self.clones.made(),
            hello::capacity(&status),
            &saved,
        );
        hello.draining = hello::draining(self.clones.dropped(), &saved);
        hello.repository_statuses = hello::repository_statuses(&status, &drives);
        hello.drives = drives;
        hello.unkept = self.clones.unkept();
        // Each configured drive's target, read as a launch reads it, over
        // the attachments read once for the pull; no line of an unattached
        // `cloud_id` is said here, but at a launch alone
        // (a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names).
        let named = self.attachments.named();
        hello.targets = self
            .clones
            .configured()
            .iter()
            .map(|drive| {
                let target = target_of(drive, &named);
                (drive.name.clone(), target.id().to_string())
            })
            .collect();
        let pulled = match plane.pull(&hello, &saved) {
            Ok(pulled) => pulled,
            Err(Unread(words)) => {
                self.reach.unread(self.label, &words, say);
                return Passed {
                    expires: expires(&saved, At::now()),
                    reported: false,
                };
            }
        };
        self.reach.read(self.label, say);
        let below_least = self
            .least
            .read(self.label, hello.tool_versions.get("flume"), say);
        // A share the report file does not hold, the file lost with the
        // data directory among it, is taken from the control plane, which
        // holds every answer the runner reported.
        let report = kept.or(pulled.report).unwrap_or_default();
        carrying.begin_pass();
        let mut room = Room::read(listing.as_ref());
        // A launch in flight whose place Flume does not list yet holds its
        // room, as the control plane's order gave it.
        for (stream, mark) in carrying.launches() {
            let listed = listing
                .as_ref()
                .is_some_and(|listing| facts::marked(listing, &mark).is_some());
            if !listed {
                room.take(stream.as_deref());
            }
        }
        let mut work = Work {
            carrier: self,
            plane,
            carrying,
            wants: &pulled.wants,
            saved,
            report,
            room,
            listing,
            below_least,
            ran: false,
            now,
            unsent: false,
            halted: false,
            stopping: false,
        };
        // The answers that came back since the part last took one, which a
        // pass of a part that carries across its passes takes first.
        let arrived = carrying.arrived();
        work.take(arrived, say);
        if !work.save(say) || !work.answer_wants(say) {
            say(self.line("nothing more is carried out this pass"));
        } else if wait {
            while !carrying.idle() && !work.halted {
                let done = carrying.all();
                work.take(done, say);
                if !work.save(say) {
                    break;
                }
                work.followers(true, say);
            }
        }
        // The commands the wants ran may have taken minutes, while Flume
        // moved places on, tidied some and let their records go: the
        // statuses are carried against its listing as it stands now.
        if work.ran {
            status = self.flume.status(&folders);
            work.listing = listing_of(&status, self.label, say);
        }
        carrying.keep(work.wants, work.listing.as_ref());
        work.carry_statuses(say);
        work.carry_entries(say);
        work.carry_previews(say);
        // Every place in a kept repository the part did not launch goes
        // with its report, with no lease, as Flume's listing gives it, so
        // the control plane is told of every place in its repositories.
        work.report.unleased = match &status {
            Ok(Reply::Given(text)) => {
                self.elsewhere
                    .read(text, &self.clones.containers(), &work.report, At::now())
            }
            _ => BTreeMap::new(),
        };
        work.save(say);
        for terminal in pulled.terminals {
            self.relays.open(terminal, &work.report);
        }
        let sent = work.send(say);
        // The ends Flume owes the runner are confirmed in feed order, up to
        // the first the pass may not confirm. An end on a place a launch it
        // carries holds may be confirmed only once its control plane has
        // taken the status that gives it, in a pass whose share the file
        // holds after the answer; one on a place no launch it carries holds
        // may be at once; and none below the least Flume.
        if work.below_least.is_none() {
            let taken = match &sent {
                Some((answer, true)) => Some(answer),
                _ => None,
            };
            work.confirm(taken, say);
        }
        Passed {
            expires: expires(&work.report, At::now()),
            reported: sent.is_some(),
        }
    }
}

/// One pass's work: the report as it stands, what was read of the host,
/// the commands in flight, and the control plane it answers.
struct Work<'p> {
    carrier: &'p Carrier<'p>,
    plane: &'p mut dyn ControlPlane,
    /// The part's commands in flight, kept across its passes.
    carrying: &'p Underway<'p>,
    /// What the pull gave, in the control plane's order.
    wants: &'p [Want],
    /// The part's share as the file holds it.
    saved: Report,
    /// The part's share as it stands.
    report: Report,
    /// Flume's listing, `flume --json status`, where Flume gave it: the
    /// pass's own, read before the pull, and read again before the
    /// statuses are carried where the pass took the answer of a launch or
    /// an act of Flume's.
    listing: Option<Value>,
    room: Room,
    /// Why no offer is launched this pass, where Flume is older than the
    /// least the runner launches with.
    below_least: Option<String>,
    /// Whether the pass took the answer of a tool's command: a launch or
    /// an act of Flume's. A command runs none.
    ran: bool,
    /// The pass's clock, read once at its start.
    now: At,
    /// Whether the share the file holds has an answer the control plane
    /// has not been sent.
    unsent: bool,
    /// Whether the share could not be saved, which ends the pass's
    /// answers.
    halted: bool,
    /// Whether the part is stopping, so it starts no command more: a drop
    /// refused as not quiet is not asked again.
    stopping: bool,
}

impl Work<'_> {
    /// Answers the pull's wants in the control plane's order, starting
    /// each one's command and waiting on none, saving the share once each
    /// is answered, and says whether every want was taken: where the file
    /// does not hold the share, the pass carries out nothing more.
    fn answer_wants(&mut self, say: &mut dyn FnMut(String)) -> bool {
        // A preview's command starts once every launch its pull offers is
        // under way, and waits on none.
        let (previews, rest): (Vec<&Want>, Vec<&Want>) = self
            .wants
            .iter()
            .partition(|want| matches!(want, Want::Preview(_)));
        for want in rest.into_iter().chain(previews) {
            self.want(want, say);
            if self.halted || !self.save(say) {
                return false;
            }
        }
        true
    }

    /// Starts each want that waited on an answer now taken: an act on a
    /// launch now made, or after an act on the same launch now answered,
    /// a done of a preview whose bring-up has returned, and, where
    /// `offers`, an offer whose After names a launch now made. Between
    /// passes no offer is taken, since the room is the next pass's to
    /// read.
    fn followers(&mut self, offers: bool, say: &mut dyn FnMut(String)) {
        for want in self.wants {
            let follows = match want {
                Want::Act(_) | Want::Preview(_) => true,
                Want::Offer(_) => offers,
                Want::Inbox(_) | Want::Command(_) => false,
            };
            if follows {
                self.want(want, say);
                if self.halted || !self.save(say) {
                    return;
                }
            }
        }
    }

    fn want(&mut self, want: &Want, say: &mut dyn FnMut(String)) {
        // A want in flight is not taken again
        // (each-leased-event-names-its-lease-and-each-act-runs-once), nor
        // one started this pass whose tool could not be run, which waits
        // for the next pass; nor one the control plane let go or refused
        // while its command, or its launch's, ran.
        let id = want.id();
        if self.carrying.flying(id) || self.carrying.started(id) || self.carrying.gone(id) {
            return;
        }
        if let Want::Act(act) = want {
            if self.carrying.gone(&act.launch) {
                return;
            }
        }
        match want {
            Want::Offer(offer) => self.offer(offer, say),
            Want::Act(act) => self.act(act, say),
            Want::Inbox(inbox) => self.inbox(inbox, say),
            Want::Command(command) => self.command(command, say),
            Want::Preview(preview) => self.preview(preview, say),
        }
    }

    /// Takes each of `done`, the answers of commands that returned, in
    /// their order: an answer for a want, or an act on a launch, the
    /// control plane let go or refused while it ran is not reported.
    fn take(&mut self, done: Vec<Done>, say: &mut dyn FnMut(String)) {
        for Done { want, ran, .. } in done {
            let launch = match &want {
                Want::Act(act) => Some(&act.launch),
                _ => None,
            };
            if self.carrying.gone(want.id()) || launch.is_some_and(|id| self.carrying.gone(id)) {
                say(format!(
                    "{}: let go by the control plane while its command ran: its answer is not reported",
                    want.id()
                ));
                continue;
            }
            match (&want, ran) {
                (Want::Offer(offer), Ran::Launch(reply)) => self.launched(offer, reply, say),
                (Want::Act(act), Ran::Act(ran)) => self.acted_on(act, ran, say),
                (Want::Preview(preview), Ran::Preview(asked)) => {
                    self.brought_up(preview, asked, say)
                }
                (Want::Preview(preview), Ran::Release(reply)) => self.put_away(preview, reply, say),
                _ => {}
            }
        }
    }

    /// Takes, leaves or refuses `offer`. An offer whose lease has lapsed
    /// is left unanswered, and one already answered keeps its answer, until
    /// a pull gives it under a live lease
    /// (an-expired-offer-is-neither-launched-nor-acted-on). A launch is
    /// taken only for a repository the runner keeps
    /// (flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room):
    /// an offer for one it neither keeps nor drains is refused before any
    /// mark is read, and one in a repository it drains is answered
    /// `launched` only where Flume's listing holds its place under its
    /// mark, so a launch made just before a stop is not made twice, and
    /// refused otherwise. One taken is launched on a thread of its own, its
    /// room counted at its turn.
    fn offer(&mut self, offer: &Offer, say: &mut dyn FnMut(String)) {
        let id = &offer.id;
        let repository = &offer.launch.repository;
        if let Some(launched) = self.report.launches.get_mut(id) {
            // The lease is the one the control plane gives now.
            launched.lease = offer.lease;
            // A launch a report of before holds with no repository takes
            // the offer's.
            if launched.repository.is_none() {
                launched.repository = Some(repository.clone());
            }
            if launched.answer.outcome != Outcome::Held {
                return;
            }
        }
        if lapsed(offer.lease, self.now) {
            return;
        }
        // Without Flume's listing no mark can be read, so nothing is
        // launched.
        let Some(listing) = &self.listing else {
            return;
        };
        let keeping = self.carrier.clones.keeping(repository);
        let drained = matches!(keeping, Keeping::Dropped(_)) && self.drains(repository);
        let refuse = |work: &mut Work, say: &mut dyn FnMut(String)| {
            let words = format!("this host's configuration does not keep {repository}");
            say(format!("{id}: refused: {words}"));
            work.answer(offer, Outcome::Refused, None, Some(words));
        };
        if keeping == Keeping::NotNamed || (matches!(keeping, Keeping::Dropped(_)) && !drained) {
            return refuse(self, say);
        }
        let mark = mark(id);
        if let Some(place) = facts::marked(listing, &mark).and_then(place_of) {
            say(format!(
                "{id}: launched at {place}, as its mark {mark} shows"
            ));
            self.answer(offer, Outcome::Launched, Some(place), None);
            return;
        }
        // Nothing more is launched in a repository the runner drains.
        let container = match keeping {
            Keeping::Ready(container) => container,
            Keeping::NotYet => return,
            Keeping::NotNamed | Keeping::Dropped(_) => return refuse(self, say),
        };
        // An offer whose After names a launch being made, or whose base is
        // the branch of a place being made, as a unit's on its bolt's, waits
        // until that launch is made, so its answer reads where that launch
        // stands and its base stands.
        let after_flying = offer
            .launch
            .after
            .iter()
            .any(|launch| self.carrying.flying(launch));
        let base_making = offer
            .launch
            .base
            .as_deref()
            .is_some_and(|base| self.carrying.making(base));
        if after_flying || base_making {
            return;
        }
        if let Some(words) = self.waits(&offer.launch.after) {
            if self.answer(offer, Outcome::Held, None, Some(words.clone())) {
                say(format!("{id}: held: {words}"));
            }
            return;
        }
        let stream = offer.launch.stream.as_deref();
        if let Some(words) = self.room.lacks(stream) {
            // A new offer with no room is left for the control plane to
            // give where it will; one already held stays held.
            if self.report.launches.contains_key(id)
                && self.answer(offer, Outcome::Held, None, Some(words.clone()))
            {
                say(format!("{id}: held: {words}"));
            }
            return;
        }
        // Below the least Flume nothing is launched: a new offer is left
        // unanswered, and one held stays held.
        if self.below_least.is_some() {
            return;
        }
        // A clone the keeper let go meanwhile is one not yet made, and the
        // offer is left unanswered.
        if !container.is_dir() {
            return;
        }
        // Its room is counted now, at its turn, so the launch is the one
        // the control plane's order makes; it then runs at once, on a
        // thread of its own, waiting only on its own clone's keep.
        self.room.take(stream);
        // The drive in the cloud that the repository's configured drive
        // names, from the pass's configuration, by its `cloud_id`, else the
        // one it takes from the registered layer, where the host's
        // attachments, read now, at the offer's turn, name it; else
        // `local`. No drive is linked to a cloud drive by its name. A
        // `cloud_id` written into either layer, and a take, are read at the
        // next pass, and an attach made while the runner runs at the next
        // launch
        // (a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names).
        let named = self.carrier.attachments.named();
        let target = self
            .carrier
            .clones
            .drive_of(repository)
            .map_or(Target::Local, |drive| target_of(&drive, &named));
        self.carrier
            .unattached
            .read(self.carrier.label, &target, say);
        let args = launch_args(
            offer,
            &container,
            target.id(),
            self.priority(offer),
            self.plane.read_through_the_runner(),
        );
        let job = Job::Launch {
            args: Box::new(args),
            briefs: self.carrier.control_dir.join("briefs"),
            address: Address::parse(repository).ok(),
            container,
        };
        let branch = branch_of(&offer.launch.kind, &offer.launch.name);
        let flight = Flight::launch(offer.launch.stream.clone(), mark, branch);
        self.carrying
            .start(&Want::Offer(offer.clone()), job, flight);
    }

    /// Takes Flume's answer to `offer`'s launch, `reply`, or none where its
    /// clone was let go before the launch held its lock, which leaves the
    /// offer unanswered.
    fn launched(
        &mut self,
        offer: &Offer,
        reply: Option<Result<Reply, Unrun>>,
        say: &mut dyn FnMut(String),
    ) {
        let id = &offer.id;
        let Some(reply) = reply else {
            return;
        };
        self.ran = true;
        match reply {
            Ok(Reply::Given(text)) => {
                let answer = serde_json::from_str::<Value>(&text).ok();
                let place = answer
                    .as_ref()
                    .and_then(facts::launched)
                    .and_then(facts::location)
                    .map(str::to_string);
                match &place {
                    Some(place) => say(format!("{id}: launched at {place}")),
                    None => say(format!(
                        "{id}: launched, though Flume's answer names no place"
                    )),
                }
                self.answer(offer, Outcome::Launched, place, None);
            }
            Ok(Reply::Refused(words)) => {
                say(format!("{id}: refused by Flume: {words}"));
                self.answer(offer, Outcome::Refused, None, Some(words));
            }
            Err(Unrun(words)) => {
                say(format!("{id}: not launched: {words}"));
            }
        }
    }

    /// What `after` still waits on, each launch with where it stands, or
    /// none where every one's place has read landed. The runner reads only
    /// whether Flume says a place landed.
    fn waits(&self, after: &[Id]) -> Option<String> {
        let waiting: Vec<String> = after
            .iter()
            .filter_map(|launch| match self.standing(launch) {
                Standing::Landed => None,
                standing => Some(format!("{launch} ({})", standing.words())),
            })
            .collect();
        (!waiting.is_empty()).then(|| format!("waits on {}", waiting.join(", ")))
    }

    /// Where launch `id` stands, as the report holds it and Flume's status
    /// reads its place: the pass's listing where it holds the place, else
    /// the status last carried.
    fn standing(&self, id: &Id) -> Standing {
        let Some(launched) = self.report.launches.get(id) else {
            return Standing::Unlaunched;
        };
        let answer = &launched.answer;
        match answer.outcome {
            Outcome::Held => Standing::Unlaunched,
            Outcome::Refused => Standing::Refused(answer.words.clone()),
            Outcome::Done => Standing::Dropped,
            Outcome::Launched => match &answer.place_dir {
                Some(place) if self.landed(launched, place) => Standing::Landed,
                place => Standing::Launched(place.clone()),
            },
        }
    }

    /// Whether the place at `place` reads landed in the pass's listing,
    /// where it holds the place, else in the status `launched` carries.
    fn landed(&self, launched: &Launched, place: &str) -> bool {
        let listed = self
            .listing
            .as_ref()
            .and_then(|listing| facts::entry(listing, place).cloned());
        let entry = listed.or_else(|| carried_entry(launched, place));
        reads_landed(entry.as_ref())
    }

    /// The priority `offer` is launched with: the newest an act on it set
    /// while it was not yet launched, in the control plane's order, else
    /// its own.
    fn priority(&self, offer: &Offer) -> Option<i64> {
        let mut set = self.wants.iter().filter_map(|want| match want {
            Want::Act(act) if act.launch == offer.id => match act.what {
                ActSort::Priority(priority) if self.done(&act.id) => Some(priority),
                _ => None,
            },
            _ => None,
        });
        set.next_back().or(offer.launch.priority)
    }

    /// Whether the report holds act `id` done.
    fn done(&self, id: &Id) -> bool {
        self.report
            .acts
            .get(id)
            .is_some_and(|acted| acted.outcome == Outcome::Done)
    }

    /// Whether the runner drains `repository`: a launch of the report
    /// holds it, at a place that has not ended. Only a repository whose
    /// clone stands dropped is drained.
    fn drains(&self, repository: &str) -> bool {
        Address::parse(repository)
            .is_ok_and(|address| !report::holding(&self.report, &address).is_empty())
    }

    /// Whether the pull offers launch `id`.
    fn offered(&self, id: &Id) -> bool {
        self.wants
            .iter()
            .any(|want| matches!(want, Want::Offer(offer) if offer.id == *id))
    }

    /// Carries out or answers `act` on its launch. An act the report
    /// holds is left as it stands, and one whose launch's lease in the
    /// report has lapsed is left untaken
    /// (an-expired-offer-is-neither-launched-nor-acted-on). One on a launch
    /// being made waits until it is made. A confirm as the runner, or of no
    /// key, is refused at once, running nothing
    /// (each-recipient-confirms-its-own-ends), as is a hold with no words.
    /// One on its launch's place is Flume's own command there, run on a
    /// thread of its own once every act before it on the same launch is
    /// answered, so acts on one launch run one at a time in the control
    /// plane's order and acts on different launches side by side.
    fn act(&mut self, act: &Act, say: &mut dyn FnMut(String)) {
        if self.report.acts.contains_key(&act.id) {
            return;
        }
        // An act on a launch being made waits until it is made.
        if self.carrying.flying(&act.launch) {
            return;
        }
        let Some(launched) = self.report.launches.get(&act.launch) else {
            // A launch the pull offers and the runner has not yet taken is
            // the control plane's to give: its act waits with it.
            if !self.offered(&act.launch) {
                let words = format!("{} is no launch of this runner's", act.launch);
                self.acted(act, Outcome::Refused, Some(words), None, say);
            }
            return;
        };
        if lapsed(launched.lease, self.now) {
            return;
        }
        if let Some(words) = refused_confirm(&act.what).or_else(|| refused_hold(&act.what)) {
            self.acted(act, Outcome::Refused, Some(words), None, say);
            return;
        }
        if launched.answer.outcome != Outcome::Launched {
            self.act_unlaunched(act, say);
            return;
        }
        let Some(place) = launched.answer.place_dir.clone() else {
            let words = format!("{} was launched at no place Flume named", act.launch);
            self.acted(act, Outcome::Refused, Some(words), None, say);
            return;
        };
        if self.earlier_on_launch(act) {
            return;
        }
        let listed = self
            .listing
            .as_ref()
            .and_then(|listing| facts::entry(listing, &place).cloned());
        let job = Job::Act {
            place,
            listed,
            what: act.what.clone(),
        };
        self.carrying.start(
            &Want::Act(act.clone()),
            job,
            Flight::act(act.launch.clone()),
        );
    }

    /// Whether an act before `act` in the control plane's order, on the
    /// same launch, is not yet answered: in flight, or left by a Flume
    /// that could not be run.
    fn earlier_on_launch(&self, act: &Act) -> bool {
        self.wants
            .iter()
            .take_while(|want| want.id() != &act.id)
            .any(|want| match want {
                Want::Act(earlier) => {
                    earlier.launch == act.launch
                        && !self.report.acts.contains_key(&earlier.id)
                        && !self.carrying.gone(&earlier.id)
                }
                _ => false,
            })
    }

    /// Takes what Flume's command on `act`'s launch's place gave, `ran`,
    /// as the act's answer. A drop Flume refused as its agent not quiet
    /// is not answered: it is asked again, forced, and the forced drop's
    /// answer is the act's. Where Flume could not be run, or the runner
    /// stopped before it asked again forced, nothing is kept, and the next
    /// pass carries it out.
    fn acted_on(&mut self, act: &Act, ran: ActRan, say: &mut dyn FnMut(String)) {
        let Some(place) = self
            .report
            .launches
            .get(&act.launch)
            .and_then(|launched| launched.answer.place_dir.clone())
        else {
            return;
        };
        let unrun = |words: String, say: &mut dyn FnMut(String)| {
            let what = sort(&act.what);
            say(format!(
                "{}: {what} of {} at {place}: not carried out: {words}",
                act.id, act.launch
            ));
        };
        match ran {
            ActRan::StatusRefused(words) => {
                self.acted(act, Outcome::Refused, Some(words), Some(&place), say)
            }
            ActRan::StatusUnrun(words) => unrun(words, say),
            ActRan::Unheld(key) => {
                let words = format!("{key} is the delivery of no end of {place} as Flume gives it");
                self.acted(act, Outcome::Refused, Some(words), None, say);
            }
            ActRan::Acted(reply) => {
                self.ran = true;
                match reply {
                    Ok(Reply::Given(_)) => self.acted(act, Outcome::Done, None, Some(&place), say),
                    Ok(Reply::Refused(words))
                        if matches!(act.what, ActSort::Drop) && flume::not_quiet(&words) =>
                    {
                        if self.stopping {
                            unrun(STOPPED_BEFORE_FORCE.to_string(), say);
                        } else {
                            self.ask_forced(act, place, &words, say);
                        }
                    }
                    Ok(Reply::Refused(words)) => {
                        self.acted(act, Outcome::Refused, Some(words), Some(&place), say)
                    }
                    Err(Unrun(words)) => unrun(words, say),
                }
            }
            ActRan::Forced(reply) => {
                self.ran = true;
                match reply {
                    Some(Ok(Reply::Given(_))) => {
                        self.acted(act, Outcome::Done, None, Some(&place), say)
                    }
                    Some(Ok(Reply::Refused(words))) => {
                        self.acted(act, Outcome::Refused, Some(words), Some(&place), say)
                    }
                    Some(Err(Unrun(words))) => unrun(words, say),
                    None => unrun(STOPPED_BEFORE_FORCE.to_string(), say),
                }
            }
        }
    }

    /// Asks Flume again, forced, the drop `act` of the place at `place`,
    /// which Flume refused as its agent not quiet with `words`, once
    /// [`DROP_WAIT`] has passed on the runner's clock: a job of the act's
    /// own, in flight while it waits, so the act is not taken again and
    /// the acts after it on its launch wait for its answer.
    /// Flume's force acts only on an agent that is not quiet, so one that
    /// went quiet meanwhile is dropped as the unforced drop would drop it
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    fn ask_forced(&mut self, act: &Act, place: String, words: &str, say: &mut dyn FnMut(String)) {
        say(format!(
            "{}: drop of {} at {place}: refused by Flume: {words}: asked again forced in {}s",
            act.id,
            act.launch,
            DROP_WAIT.as_secs()
        ));
        let job = Job::ForcedDrop {
            place,
            wait: DROP_WAIT,
        };
        self.carrying.start(
            &Want::Act(act.clone()),
            job,
            Flight::act(act.launch.clone()),
        );
    }

    /// Answers `act` on a launch the runner holds not yet launched, from
    /// the report, running no command. A priority is done, and the launch
    /// carries it when made; a drop is done, and the launch is never made;
    /// a retry, a land, a confirm, a hold or a done is refused, naming
    /// where the launch stands, and a land or a hold so refused changes
    /// nothing of the launch when it is made.
    fn act_unlaunched(&mut self, act: &Act, say: &mut dyn FnMut(String)) {
        let launched = &self.report.launches[&act.launch];
        let (lease, answer) = (launched.lease, launched.answer.clone());
        match act.what {
            ActSort::Priority(_) => self.acted(act, Outcome::Done, None, None, say),
            ActSort::Drop => {
                self.acted(act, Outcome::Done, None, None, say);
                if answer.outcome == Outcome::Held {
                    let words = format!("dropped by {} before it was launched", act.id);
                    say(format!("{}: done: {words}", act.launch));
                    let dropped = Answer {
                        outcome: Outcome::Done,
                        place_dir: None,
                        words: Some(words),
                        at: At::now(),
                    };
                    self.report.answer(&act.launch, lease, dropped);
                }
            }
            ActSort::Retry { .. }
            | ActSort::Land
            | ActSort::Confirm { .. }
            | ActSort::Hold { .. }
            | ActSort::Done => {
                let outcome = match answer.outcome {
                    Outcome::Held => "held",
                    Outcome::Done => "done",
                    Outcome::Refused | Outcome::Launched => "refused",
                };
                let why = answer
                    .words
                    .map_or(String::new(), |words| format!(": {words}"));
                let words = format!("{} is {outcome}, not launched{why}", act.launch);
                self.acted(act, Outcome::Refused, Some(words), None, say);
            }
        }
    }

    /// Records `act` answered `outcome`, with `words`, and says so: as
    /// Flume answered it on the place at `place`, where it ran there, else
    /// as the runner answered it from the report.
    fn acted(
        &mut self,
        act: &Act,
        outcome: Outcome,
        words: Option<String>,
        place: Option<&str>,
        say: &mut dyn FnMut(String),
    ) {
        let what = sort(&act.what);
        let at = place.map_or(String::new(), |place| format!(" at {place}"));
        let by = if place.is_some() { " by Flume" } else { "" };
        match (&outcome, &words) {
            (Outcome::Refused, Some(words)) => say(format!(
                "{}: {what} of {}{at}: refused{by}: {words}",
                act.id, act.launch
            )),
            _ => say(format!("{}: {what} of {}{at}: done", act.id, act.launch)),
        }
        let acted = Acted {
            launch: act.launch.clone(),
            lease: act.lease,
            outcome,
            words,
            at: At::now(),
        };
        self.report.acts.insert(act.id.clone(), acted);
    }

    /// Gives `offer` the answer `outcome`, at `place_dir`, with `words`.
    /// The first answer records the repository the offer names, which no
    /// later answer changes.
    fn answer(
        &mut self,
        offer: &Offer,
        outcome: Outcome,
        place_dir: Option<String>,
        words: Option<String>,
    ) -> bool {
        let answer = Answer {
            outcome,
            place_dir,
            words,
            at: At::now(),
        };
        let changed = self.report.answer(&offer.id, offer.lease, answer);
        let recorded = match self.report.launches.get_mut(&offer.id) {
            Some(launched) if launched.repository.is_none() => {
                launched.repository = Some(offer.launch.repository.clone());
                true
            }
            _ => false,
        };
        changed || recorded
    }

    /// Answers `command`. A command the report holds is left as it
    /// stands, under the lease the control plane gives now. One whose
    /// lease has lapsed is left untaken
    /// (an-expired-offer-is-neither-launched-nor-acted-on). Every other is
    /// refused, naming its tool, a branch command's being sluice
    /// (the-cloud-moves-branches-only-through-flumes-acts-on-a-place): this
    /// binary carries no tool's command, so it reads neither the command's
    /// repository nor its clone, and runs nothing.
    fn command(&mut self, command: &Command, say: &mut dyn FnMut(String)) {
        if let Some(commanded) = self.report.commands.get_mut(&command.id) {
            commanded.lease = command.lease;
            return;
        }
        if lapsed(command.lease, self.now) {
            return;
        }
        let tool = match &command.what {
            CommandSort::Branch { .. } => "sluice",
            CommandSort::Other { tool, .. } => tool,
        };
        let words = format!("this binary does not carry {tool}'s commands");
        say(format!("{}: refused: {words}", command.id));
        self.commanded(command, Outcome::Refused, Some(words));
    }

    /// Records `command` answered `outcome`, with `words`: no tool ran
    /// for it, so it has no text and no origin commit.
    fn commanded(&mut self, command: &Command, outcome: Outcome, words: Option<String>) {
        let commanded = Commanded {
            lease: command.lease,
            outcome,
            text: None,
            words,
            origin_commit: None,
            at: At::now(),
        };
        self.report.commands.insert(command.id.clone(), commanded);
    }

    /// Answers or starts `preview`
    /// (sluice-starts-a-preview-only-at-the-clouds-asking). A preview the
    /// report holds `done` or `refused` keeps its answer, under the lease
    /// the control plane gives now, and one whose lease has lapsed is left
    /// untaken, one held not asked again
    /// (an-expired-offer-is-neither-launched-nor-acted-on). A bring-up in a
    /// repository the runner neither keeps nor drains, or one it drains, is
    /// refused, since nothing new is made in one, and one whose clone is
    /// not yet made waits. A done whose repository has no clone is refused,
    /// since its checkout went with the clone. Every other runs sluice's
    /// command on a thread of its own, waiting on no other want's command.
    fn preview(&mut self, preview: &Preview, say: &mut dyn FnMut(String)) {
        if let Some(previewed) = self.report.previews.get_mut(&preview.id) {
            previewed.lease = preview.lease;
            if previewed.outcome != Outcome::Held {
                return;
            }
        }
        if lapsed(preview.lease, self.now) {
            return;
        }
        let repository = &preview.repository;
        match (preview.done, self.carrier.clones.keeping(repository)) {
            (false, Keeping::NotNamed | Keeping::Dropped(_)) => {
                let words = format!("this host's configuration does not keep {repository}");
                self.preview_refused(preview, words, say);
            }
            (true, Keeping::NotYet | Keeping::NotNamed) => {
                let words = format!("no clone of {repository} stands on this host");
                self.preview_refused(preview, words, say);
            }
            (false, _) => self.bring_up(preview),
            (true, _) => self.release(preview, say),
        }
    }

    /// Starts `preview`'s bring-up by `sluice preview <branch> <revision>
    /// --json`, in its repository's clone, once. A preview held whose done
    /// the pull gives is not asked again: the done puts away what sluice
    /// holds of it.
    fn bring_up(&mut self, preview: &Preview) {
        let Keeping::Ready(container) = self.carrier.clones.keeping(&preview.repository) else {
            return;
        };
        let held = self.report.previews.contains_key(&preview.id);
        if held && self.done_given(preview) {
            return;
        }
        let job = Job::Preview {
            container,
            branch: preview.branch.clone(),
            revision: preview.revision.clone(),
        };
        let flight = Flight::preview(preview.repository.clone(), preview.revision.clone());
        self.carrying
            .start(&Want::Preview(preview.clone()), job, flight);
    }

    /// Takes sluice's answer to `preview`'s ask: `done` with what is
    /// carried of it, or `refused` with sluice's words. Where sluice was
    /// interrupted at the runner's patience, waiting at the host's bound,
    /// the preview is held, said once, and asked again at the next pass.
    /// Where sluice could not be run, nothing is kept, and the next pass
    /// asks again.
    fn brought_up(
        &mut self,
        preview: &Preview,
        asked: Result<Asked, sluice::Unrun>,
        say: &mut dyn FnMut(String),
    ) {
        let held = self.report.previews.contains_key(&preview.id);
        let what = what_preview(preview);
        match asked {
            Ok(Asked::Replied(sluice::Reply::Given(answer))) => {
                let Some(text) = sluice::preview_carried(&answer) else {
                    let words = "sluice's answer is no preview".to_string();
                    return self.preview_refused(preview, words, say);
                };
                match sluice::text_of(&text, "state") {
                    Some(state) => say(format!("{what}: brought up, {state}")),
                    None => say(format!("{what}: brought up")),
                }
                self.previewed(preview, Outcome::Done, Some(text), None);
                // A listing that held it no more while it waited was of a
                // preview sluice no longer kept: the one brought up is read
                // anew.
                if let Some(previewed) = self.report.previews.get_mut(&preview.id) {
                    if previewed
                        .status
                        .as_ref()
                        .is_some_and(|status| !status.listed)
                    {
                        previewed.status = None;
                    }
                }
            }
            Ok(Asked::Replied(sluice::Reply::Refused(words))) => {
                say(format!("{what}: refused by sluice: {words}"));
                self.previewed(preview, Outcome::Refused, None, Some(words));
            }
            Ok(Asked::Waiting) => {
                if !held {
                    say(format!(
                        "{what}: waits at sluice's bound, asked again at the next pass"
                    ));
                }
                self.previewed(preview, Outcome::Held, None, None);
            }
            Err(sluice::Unrun(words)) => say(format!("{what}: not carried out: {words}")),
        }
    }

    /// The previews the report holds of `preview`'s repository and
    /// revision asked of sluice, brought up or held, and not yet put away.
    fn asked_of(&self, preview: &Preview) -> Vec<Id> {
        self.report
            .previews
            .iter()
            .filter(|(_, previewed)| {
                !previewed.done
                    && matches!(previewed.outcome, Outcome::Done | Outcome::Held)
                    && previewed.revision == preview.revision
                    && same_repository(&previewed.repository, &preview.repository)
            })
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Starts the putting away, on `preview`'s done, of what the report
    /// holds of its repository and revision asked of sluice, by one `sluice
    /// release <name> --json` in its repository's clone, named or dropped,
    /// once no bring-up of that revision is in flight. The name is the one
    /// sluice gave the first such preview, in its answer or else its
    /// listing, else the revision. Where the report holds none,
    /// the done is refused and sluice is not run, so a person's own preview
    /// is never put away.
    fn release(&mut self, preview: &Preview, say: &mut dyn FnMut(String)) {
        let repository = &preview.repository;
        let container = match self.carrier.clones.keeping(repository) {
            Keeping::Ready(container) | Keeping::Dropped(container) => container,
            Keeping::NotYet | Keeping::NotNamed => return,
        };
        if self.carrying.previewing(
            |flying| same_repository(flying, repository),
            &preview.revision,
        ) {
            return;
        }
        let asked = self.asked_of(preview);
        let Some(first) = asked.first().map(|id| &self.report.previews[id]) else {
            let words = format!(
                "no preview of {} in {repository} was brought up here at the control plane's asking",
                preview.revision
            );
            return self.preview_refused(preview, words, say);
        };
        let name = first
            .text
            .as_deref()
            .and_then(|text| sluice::text_of(text, "name"))
            .or_else(|| {
                let status = first.status.as_ref()?;
                sluice::text_of(&status.text, "name")
            })
            .unwrap_or_else(|| preview.revision.clone());
        let flight = Flight::preview(repository.clone(), preview.revision.clone());
        self.carrying.start(
            &Want::Preview(preview.clone()),
            Job::Release { container, name },
            flight,
        );
    }

    /// Takes sluice's answer to `preview`'s release, `reply`, as the
    /// done's. A preview held so put away is refused, and asked of sluice
    /// no more; one brought up keeps its answer, and its listing reads it
    /// gone.
    fn put_away(
        &mut self,
        preview: &Preview,
        reply: Result<sluice::Reply, sluice::Unrun>,
        say: &mut dyn FnMut(String),
    ) {
        let what = what_preview(preview);
        match reply {
            Ok(sluice::Reply::Given(answer)) => {
                let Some(text) = sluice::release_carried(&answer) else {
                    let words = "sluice's answer is no release".to_string();
                    return self.preview_refused(preview, words, say);
                };
                say(format!("{what}: put away"));
                let asked = self.asked_of(preview);
                self.previewed(preview, Outcome::Done, Some(text), None);
                for id in asked {
                    let Some(previewed) = self.report.previews.get_mut(&id) else {
                        continue;
                    };
                    if previewed.outcome != Outcome::Held {
                        continue;
                    }
                    let words = "put away before sluice brought it up".to_string();
                    say(format!(
                        "{id}: preview of {} at {}: refused: {words}",
                        preview.branch, previewed.revision
                    ));
                    previewed.outcome = Outcome::Refused;
                    previewed.words = Some(words);
                    previewed.at = At::now();
                }
            }
            Ok(sluice::Reply::Refused(words)) => {
                say(format!("{what}: refused by sluice: {words}"));
                self.previewed(preview, Outcome::Refused, None, Some(words));
            }
            Err(sluice::Unrun(words)) => say(format!("{what}: not carried out: {words}")),
        }
    }

    /// Whether the pull gives, under a live lease, a done of `preview`'s
    /// repository and revision the report has not answered.
    fn done_given(&self, preview: &Preview) -> bool {
        self.wants.iter().any(|want| match want {
            Want::Preview(done) => {
                done.done
                    && done.revision == preview.revision
                    && same_repository(&done.repository, &preview.repository)
                    && !lapsed(done.lease, self.now)
                    && !self.report.previews.contains_key(&done.id)
            }
            _ => false,
        })
    }

    /// Answers `preview` refused by the runner, with `words`, running
    /// nothing, and says so.
    fn preview_refused(&mut self, preview: &Preview, words: String, say: &mut dyn FnMut(String)) {
        say(format!("{}: refused: {words}", what_preview(preview)));
        self.previewed(preview, Outcome::Refused, None, Some(words));
    }

    /// Gives `preview` the answer `outcome`, with `text` and `words`,
    /// under the lease the control plane gives now. Its `at` moves only
    /// where the outcome, text or words do, and the status carried stands.
    /// Says whether the report changed.
    fn previewed(
        &mut self,
        preview: &Preview,
        outcome: Outcome,
        text: Option<String>,
        words: Option<String>,
    ) -> bool {
        if let Some(held) = self.report.previews.get_mut(&preview.id) {
            let renewed = held.lease != preview.lease;
            held.lease = preview.lease;
            if held.outcome == outcome && held.text == text && held.words == words {
                return renewed;
            }
            held.outcome = outcome;
            held.text = text;
            held.words = words;
            held.at = At::now();
            return true;
        }
        let previewed = Previewed {
            lease: preview.lease,
            repository: preview.repository.clone(),
            revision: preview.revision.clone(),
            done: preview.done,
            outcome,
            text,
            words,
            status: None,
            at: At::now(),
        };
        self.report.previews.insert(preview.id.clone(), previewed);
        true
    }

    /// Carries Flume's status of each launch's place: the place's own
    /// status of `flume --json status --repository <container> <place>`'s
    /// answer, on one line, `{"status":{"places":<places>}}`, `<places>`
    /// its `status.places` as Flume printed them and no part of the host's,
    /// or the line Flume printed where it holds no `status.places`
    /// (the-runners-report-holds-each-places-own-status). A place is
    /// followed only through its repository's clone, named or dropped,
    /// which the keeper drains while the place has not ended; where no
    /// clone stands, Flume is asked nothing, and the status last carried
    /// stands. No old name of a repository is matched to a new one. Flume's
    /// listing as it stands once the wants are answered decides when it is
    /// read again: only where the place's entry there, the place standing
    /// or else its tidied record `<location>@<at>`, differs, as JSON, from
    /// its entry in the answer carried. A place the listing no longer holds
    /// is asked for once a pass, and where Flume refuses, the last status
    /// carried stands, not listed. The first status carried that reads the
    /// place landed tells the keeper, where the configuration names the
    /// repository, so it is fetched at once; a dropped repository is
    /// fetched no more. Only the places the report holds are read, and
    /// only for launches the pull gives, whose repositories it names.
    fn carry_statuses(&mut self, say: &mut dyn FnMut(String)) {
        let Some(listing) = self.listing.take() else {
            return;
        };
        for offer in offers(self.wants) {
            let id = &offer.id;
            let Some(launched) = self.report.launches.get(id) else {
                continue;
            };
            let (Outcome::Launched, Some(place)) =
                (launched.answer.outcome, launched.answer.place_dir.clone())
            else {
                continue;
            };
            let (container, named) = match self.carrier.clones.keeping(&offer.launch.repository) {
                Keeping::Ready(container) => (container, true),
                Keeping::Dropped(container) => (container, false),
                Keeping::NotYet | Keeping::NotNamed => continue,
            };
            let was = carried_entry(launched, &place);
            let listed = facts::entry(&listing, &place);
            if listed.is_some() && listed == was.as_ref() {
                self.relist(id, Carrying::Status, true);
                continue;
            }
            match self.carrier.flume.status_of(Some(&container), &place) {
                Ok(Reply::Given(text)) => {
                    let line = text.strip_suffix('\n').unwrap_or(&text);
                    let own = facts::own_status(line);
                    let carried = own.as_deref().unwrap_or(line);
                    self.report
                        .carry(id, Carrying::Status, carried, listed.is_some(), At::now());
                }
                Ok(Reply::Refused(_)) => {
                    self.relist(id, Carrying::Status, listed.is_some());
                }
                Err(Unrun(words)) => {
                    say(format!(
                        "{id}: Flume's status of {place} could not be read: {words}"
                    ));
                }
            }
            let now = carried_entry(&self.report.launches[id], &place);
            if named && !reads_landed(was.as_ref()) && reads_landed(now.as_ref()) {
                if let Ok(address) = Address::parse(&offer.launch.repository) {
                    self.carrier.notices.landed(address);
                }
            }
        }
        self.listing = Some(listing);
    }

    /// Carries sluice's entry of each launch's submission: of
    /// `sluice status <id> --branch <branch> --json`, run in the clone of
    /// the launch's repository, named or dropped, the fields the cloud's
    /// copy of an entry holds, each as sluice printed it, and no log
    /// (a-tools-store-carries-only-the-fields-its-schema-names). The entry
    /// is the one the status carried for the launch names, by its number
    /// and the branch whose queue holds it, since sluice numbers each
    /// branch's queue on its own; a launch whose status names none runs no
    /// sluice. An entry is read again at each pass until its state is
    /// final, and carried anew only when what is carried of it changes.
    /// Where sluice refuses, the entry last carried stands, not listed, and
    /// the refusal is kept and said once: sluice is asked for that entry no
    /// more, and is asked again only for another entry the status names.
    /// Where sluice could not be run, nothing is kept, and the next pass
    /// asks again. Only the launches the pull gives are read, whose
    /// repositories it names.
    fn carry_entries(&mut self, say: &mut dyn FnMut(String)) {
        for offer in offers(self.wants) {
            let id = &offer.id;
            let Some(launched) = self.report.launches.get(id) else {
                continue;
            };
            let (Outcome::Launched, Some(place)) = (
                launched.answer.outcome,
                launched.answer.place_dir.as_deref(),
            ) else {
                continue;
            };
            let entry = carried_entry(launched, place);
            let Some(facts::Submission { id: number, branch }) =
                entry.as_ref().and_then(facts::submission)
            else {
                continue;
            };
            let held = launched.entry.as_ref().map(|carried| carried.text.as_str());
            if held.is_some_and(|text| {
                sluice::id_of(text).as_deref() == Some(number)
                    && sluice::branch_of(text).as_deref() == Some(branch)
                    && sluice::is_final(text)
            }) {
                continue;
            }
            if launched
                .entry_refused
                .as_ref()
                .is_some_and(|refused| refused.id == number && refused.branch == branch)
            {
                continue;
            }
            let (number, branch) = (number.to_string(), branch.to_string());
            let container = match self.carrier.clones.keeping(&offer.launch.repository) {
                Keeping::Ready(container) | Keeping::Dropped(container) => container,
                Keeping::NotYet | Keeping::NotNamed => continue,
            };
            let words = match self.carrier.sluice.entry(&container, &number, &branch) {
                Ok(sluice::Reply::Given(answer)) => match sluice::carried(&answer) {
                    Some(text) => {
                        self.report
                            .carry(id, Carrying::Entry, &text, true, At::now());
                        if let Some(launched) = self.report.launches.get_mut(id) {
                            launched.entry_refused = None;
                        }
                        continue;
                    }
                    None => "sluice's answer is no submission".to_string(),
                },
                Ok(sluice::Reply::Refused(words)) => words,
                Err(sluice::Unrun(words)) => {
                    say(format!(
                        "{id}: sluice's entry {number} on {branch} could not be read: {words}"
                    ));
                    continue;
                }
            };
            self.relist(id, Carrying::Entry, false);
            if let Some(launched) = self.report.launches.get_mut(id) {
                launched.entry_refused = Some(EntryRefused {
                    id: number.clone(),
                    branch: branch.clone(),
                    words: words.clone(),
                    at: At::now(),
                });
            }
            say(format!(
                "{id}: sluice's entry {number} on {branch} is refused, and is asked for no more: {words}"
            ));
        }
    }

    /// Confirms to Flume, as the runner, the ends Flume owes it, in the
    /// order of the host's feed only, up to the first end the pass may not
    /// confirm, and none past it: Flume moves the runner's position to the
    /// number of each key it confirms, delivering every earlier end owed
    /// to it, so a confirm out of that order would let Flume drop an end
    /// its control plane has not taken
    /// (the-runner-confirms-as-boomdrive-in-feed-order-only).
    ///
    /// The pass may confirm two sorts of end. One is an end of a launch
    /// the pull gives, in its order, that the report, after the answer,
    /// holds answered `launched` at a place in a repository whose clone
    /// stands, named or dropped, whose carried status is listed and named
    /// taken in the control plane's `answer`: each end that status gives
    /// pending for [`flume::RECIPIENT`]. The other, with or without a
    /// report taken, is an end owed to the runner on a place no launch it
    /// carries holds, which no control plane takes ([`Work::uncarried`]):
    /// Flume's fixes of a base place it launched, which take the base
    /// place's recipients, and the places of launches its control plane
    /// let go. A launch the report no longer holds, let go or its lease
    /// refused, has its place among those.
    ///
    /// Where the pass may confirm any end, Flume's listing is read once
    /// more after the send: the send may take long, and Flume may confirm
    /// or forget an end meanwhile. Each end that listing gives pending for
    /// the runner is taken in the order of its number in the host's feed,
    /// and the pass confirms each in turn while it is one the pass may
    /// confirm. It stops at the first that is not: an end of a launch
    /// whose status its control plane has not taken, one of another
    /// part's launch, whose own pass confirms it, or one of a launch the
    /// pull offers or holds in flight. An end that names no number in the
    /// feed stops it too, said in one line. Where the listing cannot be
    /// read nothing is confirmed that pass.
    ///
    /// The keys go to Flume in feed order, one `flume confirm` for each
    /// run of keys of one launch or of one place. Nothing of Flume's
    /// answer is carried or kept. A confirmation Flume refuses, or could
    /// not be run for, is said in one line, prefixed with the launch's id,
    /// or naming the part for a place no launch holds, and ends the pass's
    /// confirms; a later pass makes it again.
    fn confirm(&self, answer: Option<&Reported>, say: &mut dyn FnMut(String)) {
        let mut may: BTreeMap<String, Confirmer> = BTreeMap::new();
        for offer in offers(self.wants) {
            let id = &offer.id;
            if !answer.is_some_and(|answer| answer.statuses_taken.contains(id)) {
                continue;
            }
            let Some(launched) = self.report.launches.get(id) else {
                continue;
            };
            let (Outcome::Launched, Some(place)) = (
                launched.answer.outcome,
                launched.answer.place_dir.as_deref(),
            ) else {
                continue;
            };
            if matches!(
                self.carrier.clones.keeping(&offer.launch.repository),
                Keeping::NotYet | Keeping::NotNamed
            ) {
                continue;
            }
            if !launched
                .status
                .as_ref()
                .is_some_and(|carried| carried.listed)
            {
                continue;
            }
            let Some(entry) = carried_entry(launched, place) else {
                continue;
            };
            let named = facts::location(&entry).unwrap_or(place).to_string();
            for key in facts::owed(&entry, flume::RECIPIENT) {
                may.entry(key).or_insert_with(|| Confirmer::Launch {
                    id: id.clone(),
                    named: named.clone(),
                });
            }
        }
        for (place, keys) in self.uncarried(say) {
            for key in keys {
                may.entry(key)
                    .or_insert_with(|| Confirmer::Place(place.clone()));
            }
        }
        if may.is_empty() {
            return;
        }
        let folders = hello::folders(&self.carrier.clones.drives());
        let Some(listing) = listing_of(
            &self.carrier.flume.status(&folders),
            self.carrier.label,
            say,
        ) else {
            return;
        };
        let recipient = flume::RECIPIENT;
        let mut runs: Vec<(&Confirmer, Vec<String>)> = Vec::new();
        for owed in facts::feed(&listing, recipient) {
            if owed.number.is_none() {
                say(self.carrier.line(&format!(
                    "Flume gives the end {} of {} pending for {recipient} with no number \
                     in the host's feed: no end after it is confirmed this pass",
                    owed.key, owed.place
                )));
                break;
            }
            let Some(confirmer) = may.get(owed.key) else {
                break;
            };
            match runs.last_mut() {
                Some((last, keys)) if *last == confirmer => keys.push(owed.key.to_string()),
                _ => runs.push((confirmer, vec![owed.key.to_string()])),
            }
        }
        for (confirmer, keys) in runs {
            let (named, line) = match confirmer {
                Confirmer::Launch { id, named } => (named, format!("{id}: ")),
                Confirmer::Place(place) => (place, self.carrier.line("")),
            };
            let words = match self.carrier.flume.confirm(recipient, &keys) {
                Ok(Reply::Given(_)) => continue,
                Ok(Reply::Refused(words)) => {
                    format!("Flume refused to confirm the ends of {named} as {recipient}: {words}")
                }
                Err(Unrun(why)) => format!("the ends of {named} could not be confirmed: {why}"),
            };
            say(format!("{line}{words}"));
            return;
        }
    }

    /// Each place the pass's listing gives with an end pending for the
    /// runner that no launch it carries holds, by its location as Flume
    /// printed it, with the delivery key of each such end, in the
    /// listing's order: as [`Work::confirm`] reads it. Where the report
    /// file cannot be read, none, said in one line.
    fn uncarried(&self, say: &mut dyn FnMut(String)) -> Vec<(String, Vec<String>)> {
        let Some(listing) = &self.listing else {
            return Vec::new();
        };
        let owing: Vec<(&Value, Vec<String>)> = facts::places(listing)
            .iter()
            .map(|entry| (entry, facts::owed(entry, flume::RECIPIENT)))
            .filter(|(_, keys)| !keys.is_empty())
            .collect();
        if owing.is_empty() {
            return Vec::new();
        }
        let file = match report::read(self.carrier.report.path()) {
            Ok(file) => file.unwrap_or_default(),
            Err(why) => {
                say(self.carrier.line(&format!(
                    "{why}: no end of a place no launch holds is confirmed this pass"
                )));
                return Vec::new();
            }
        };
        let held: Vec<&str> = self
            .report
            .launches
            .values()
            .chain(file.launches.values())
            .filter_map(|launched| launched.answer.place_dir.as_deref())
            .collect();
        owing
            .into_iter()
            .filter(|(entry, _)| !held.iter().any(|place| facts::of_place(entry, place)))
            .filter(|(entry, _)| match facts::mark(entry).and_then(marked) {
                Some(id) => {
                    self.plane.owns(&id) && !self.offered(&id) && !self.carrying.flying(&id)
                }
                None => true,
            })
            .filter_map(|(entry, keys)| Some((facts::location(entry)?.to_string(), keys)))
            .collect()
    }

    /// Carries sluice's listing of each preview the runner holds up: of
    /// `sluice previews --json`, read once a pass in the clone, named or
    /// dropped, of each repository of a preview the pull gives, not marked
    /// done, that the report holds held or brought up, and whose status is
    /// not carried as unlisted, the row whose `name` is the one sluice's
    /// answer gave, or, for a preview held, the row whose `revision` begins
    /// with the revision it names, with no output of its command. A preview
    /// the listing holds no more keeps its status, not listed, and is read
    /// no more. A listing that cannot be read leaves each status as it was,
    /// said in one line. sluice's listing releases each preview nobody can
    /// use before it lists them, which is sluice's own doing. None of it is
    /// Flume's, so it sets no `ran`.
    fn carry_previews(&mut self, say: &mut dyn FnMut(String)) {
        let mut repositories: Vec<(&str, Vec<&Id>)> = Vec::new();
        for want in self.wants {
            let Want::Preview(preview) = want else {
                continue;
            };
            let Some(previewed) = self.report.previews.get(&preview.id) else {
                continue;
            };
            let up = matches!(previewed.outcome, Outcome::Done | Outcome::Held);
            let unlisted = previewed
                .status
                .as_ref()
                .is_some_and(|status| !status.listed);
            if preview.done || !up || unlisted {
                continue;
            }
            let repository = preview.repository.as_str();
            match repositories
                .iter_mut()
                .find(|(named, _)| same_repository(named, repository))
            {
                Some((_, ids)) => ids.push(&preview.id),
                None => repositories.push((repository, vec![&preview.id])),
            }
        }
        for (repository, ids) in repositories {
            let container = match self.carrier.clones.keeping(repository) {
                Keeping::Ready(container) | Keeping::Dropped(container) => container,
                Keeping::NotYet | Keeping::NotNamed => continue,
            };
            let listing = match self.carrier.sluice.previews(&container) {
                Ok(sluice::Reply::Given(answer)) => {
                    sluice::listed(&answer).ok_or("sluice's answer is no listing".to_string())
                }
                Ok(sluice::Reply::Refused(words)) | Err(sluice::Unrun(words)) => Err(words),
            };
            let listing = match listing {
                Ok(listing) => listing,
                Err(words) => {
                    say(format!(
                        "boomdrive: sluice's previews of {repository} could not be read: {words}"
                    ));
                    continue;
                }
            };
            for id in ids {
                let previewed = &self.report.previews[id];
                let name = previewed
                    .text
                    .as_deref()
                    .and_then(|text| sluice::text_of(text, "name"));
                let row = listing.iter().find(|row| match &name {
                    Some(name) => row.name.as_ref() == Some(name),
                    None => row
                        .revision
                        .as_deref()
                        .is_some_and(|revision| revision.starts_with(&previewed.revision)),
                });
                let row = row.map(|row| row.carried.clone());
                let Some(previewed) = self.report.previews.get_mut(id) else {
                    continue;
                };
                match (row, &mut previewed.status) {
                    (Some(text), Some(status)) if status.text == text => status.listed = true,
                    (Some(text), status) => {
                        *status = Some(boomdrive_control::Carried {
                            text,
                            at: At::now(),
                            listed: true,
                        });
                    }
                    (None, Some(status)) => status.listed = false,
                    (None, None) => {}
                }
            }
        }
    }

    /// Carries the inbox `inbox` names. An inbox in a repository the
    /// configuration does not keep, one the runner drains among them, is
    /// answered with words naming it, and nothing of it read; one whose
    /// clone is not yet made waits; one on a branch origin does not hold
    /// is answered with words naming the branch. Otherwise its branch's
    /// tip in the clone is read, and, where it moved since the tip last
    /// carried, its files: where weir takes them they are carried, each
    /// brief by its digest, and where weir refuses them the tip is carried
    /// with weir's words, and the files carried before stand.
    fn inbox(&mut self, inbox: &Inbox, say: &mut dyn FnMut(String)) {
        let (id, repository, branch) = (&inbox.id, &inbox.repository, &inbox.branch);
        let container = match self.carrier.clones.keeping(repository) {
            Keeping::Ready(container) => container,
            Keeping::NotYet => return,
            Keeping::NotNamed | Keeping::Dropped(_) => {
                let words = format!("this host's configuration does not keep {repository}");
                if self.carry_inbox(id, None, BTreeMap::new(), Some(words.clone())) {
                    say(format!("{id}: not carried: {words}"));
                }
                return;
            }
        };
        let held = self.report.inboxes.get(id);
        let tip = held.and_then(|carried| carried.tip.clone());
        let files = held
            .map(|carried| carried.files.clone())
            .unwrap_or_default();
        let bare = clone::bare(&container);
        match inbox::read(self.carrier.git, &bare, branch, tip.as_deref()) {
            Ok(inbox::Read::Unmoved) => {}
            Ok(inbox::Read::NoBranch) => {
                let words = format!("origin holds no branch {branch} of {repository}");
                if self.carry_inbox(id, None, BTreeMap::new(), Some(words.clone())) {
                    say(format!("{id}: not carried: {words}"));
                }
            }
            Ok(inbox::Read::Taken { tip, files }) => {
                let line = format!("{id}: the inbox on {branch} of {repository} carried at {tip}");
                if self.carry_inbox(id, Some(tip), files, None) {
                    say(line);
                }
            }
            Ok(inbox::Read::Refused { tip, words }) => {
                let line = format!(
                    "{id}: the inbox on {branch} of {repository} at {tip} is refused by weir: {words}"
                );
                if self.carry_inbox(id, Some(tip), files, Some(words)) {
                    say(line);
                }
            }
            Err(words) => {
                say(format!(
                    "{id}: the inbox on {branch} of {repository} could not be read: {words}"
                ));
            }
        }
    }

    /// Carries inbox `id` as read at `tip`, holding `files`, with `words`,
    /// its `at` moving only where one of them changes, and says whether
    /// the report changed.
    fn carry_inbox(
        &mut self,
        id: &Id,
        tip: Option<String>,
        files: BTreeMap<String, InboxFile>,
        words: Option<String>,
    ) -> bool {
        let held = self.report.inboxes.get(id);
        if held.is_some_and(|held| held.tip == tip && held.files == files && held.words == words) {
            return false;
        }
        let carried = InboxCarried {
            tip,
            files,
            words,
            at: At::now(),
        };
        self.report.inboxes.insert(id.clone(), carried);
        true
    }

    /// Marks the status or entry carried for launch `id` as its tool's
    /// last listing holds it or not, its text and time as they stand, and
    /// says whether the report changed.
    fn relist(&mut self, id: &Id, what: Carrying, listed: bool) -> bool {
        let launched = self.report.launches.get(id);
        let carried = launched.and_then(|launched| match what {
            Carrying::Status => launched.status.as_ref(),
            Carrying::Entry => launched.entry.as_ref(),
        });
        match carried.map(|carried| carried.text.clone()) {
            Some(text) => self.report.carry(id, what, &text, listed, At::now()),
            None => false,
        }
    }

    /// Saves the part's share, whose entries its control plane owns, where
    /// it changed since the file was last written, every other part's
    /// share kept as it stands, and says whether the file holds it.
    fn save(&mut self, say: &mut dyn FnMut(String)) -> bool {
        if self.report == self.saved {
            return true;
        }
        let (report, label) = (self.carrier.report, self.carrier.label);
        let plane = &*self.plane;
        match report.save_share(label, &|id| plane.owns(id), &self.report) {
            Ok(()) => {
                self.saved = self.report.clone();
                self.unsent = true;
                true
            }
            Err(why) => {
                say(self.carrier.line(&why));
                false
            }
        }
    }

    /// Sends the part's share, which renews every lease it names, and
    /// gives the control plane's answer where it took it, with whether the
    /// file holds the share once the answer is taken; one not sent gives
    /// none, and is kept in the file, to be sent at the next pass.
    fn send(&mut self, say: &mut dyn FnMut(String)) -> Option<(Reported, bool)> {
        self.save(say);
        match self.plane.report(&self.report) {
            Ok(reported) => {
                self.unsent = false;
                self.reported(&reported, say);
                let saved = self.save(say);
                Some((reported, saved))
            }
            Err(Unsent(words)) => {
                say(self.carrier.line(&format!(
                    "the report could not be sent: {words}: it is sent at the next pass"
                )));
                None
            }
        }
    }

    /// Takes the control plane's answer to a report. What it carries no
    /// more leaves the report. What it refused, its lease no longer the
    /// runner's, leaves the report too, so the runner neither acts on it
    /// nor reports it again; its place is left on the host as Flume holds
    /// it, and named, and nothing of it is removed.
    fn reported(&mut self, reported: &Reported, say: &mut dyn FnMut(String)) {
        for id in reported.let_go.iter().chain(reported.refused.keys()) {
            self.carrying.let_go(id);
        }
        for id in &reported.let_go {
            if self.forget(id) {
                say(format!("{id}: let go by the control plane"));
            }
        }
        for (id, words) in &reported.refused {
            let place = self
                .report
                .launches
                .get(id)
                .and_then(|launched| launched.answer.place_dir.clone());
            let preview = self.report.previews.get(id).is_some_and(|p| !p.done);
            if !self.forget(id) {
                continue;
            }
            match place {
                Some(place) => say(format!(
                    "{id}: let go, its lease no longer this runner's: {words}: \
                     its place {place} is left on this host as Flume holds it"
                )),
                None if preview => say(format!(
                    "{id}: let go, its lease no longer this runner's: {words}: \
                     its preview is left on this host as sluice holds it"
                )),
                None => say(format!(
                    "{id}: let go, its lease no longer this runner's: {words}"
                )),
            }
        }
    }

    /// Drops `id` from the report, closing every terminal on it, and says
    /// whether the report held it.
    fn forget(&mut self, id: &Id) -> bool {
        self.carrier.relays.let_go(id);
        let report = &mut self.report;
        let launch = report.launches.remove(id).is_some();
        let act = report.acts.remove(id).is_some();
        let command = report.commands.remove(id).is_some();
        let inbox = report.inboxes.remove(id).is_some();
        let preview = report.previews.remove(id).is_some();
        launch || act || command || inbox || preview
    }
}

/// Flume's listing in its answer to `flume --json status`, where it gave
/// one, else none, its words said on a line naming the part `label`.
fn listing_of(
    status: &Result<Reply, Unrun>,
    label: &str,
    say: &mut dyn FnMut(String),
) -> Option<Value> {
    match status {
        Ok(Reply::Given(text)) => serde_json::from_str::<Value>(text).ok(),
        Ok(Reply::Refused(words)) | Err(Unrun(words)) => {
            say(format!(
                "boomdrive: {label}: Flume's status could not be read: {words}"
            ));
            None
        }
    }
}

/// The offers among `wants`, in the control plane's order.
fn offers(wants: &[Want]) -> impl Iterator<Item = &Offer> {
    wants.iter().filter_map(|want| match want {
        Want::Offer(offer) => Some(offer),
        _ => None,
    })
}

/// `preview` as its lines name it: `<id>: preview of <branch> at
/// <revision>`, or, for a done, `<id>: done of the preview of <branch> at
/// <revision>`.
fn what_preview(preview: &Preview) -> String {
    let (id, branch, revision) = (&preview.id, &preview.branch, &preview.revision);
    match preview.done {
        false => format!("{id}: preview of {branch} at {revision}"),
        true => format!("{id}: done of the preview of {branch} at {revision}"),
    }
}

/// Whether `one` and `other` address one repository: as addresses, which
/// compare without case, where both are, else as written.
fn same_repository(one: &str, other: &str) -> bool {
    match (Address::parse(one), Address::parse(other)) {
        (Ok(one), Ok(other)) => one == other,
        _ => one == other,
    }
}

/// Whose end a pass may confirm as the runner: a launch's, by its id and
/// its place as its carried status names it, or that of a place no launch
/// the runner carries holds, as Flume's listing names it.
#[derive(Debug, PartialEq, Eq)]
enum Confirmer {
    Launch { id: Id, named: String },
    Place(String),
}

/// The entry of the place at `place` in the status `launched` carries.
fn carried_entry(launched: &Launched, place: &str) -> Option<Value> {
    let text = &launched.status.as_ref()?.text;
    let answer = serde_json::from_str::<Value>(text).ok()?;
    facts::entry(&answer, place).cloned()
}

/// Why a drop Flume refused as its agent not quiet was not asked again
/// forced: the runner stopped first.
const STOPPED_BEFORE_FORCE: &str = "the runner stopped before it asked again forced";

/// Whether a place's entry, where there is one, reads landed.
fn reads_landed(entry: Option<&Value>) -> bool {
    matches!(entry.and_then(facts::over), Some(facts::Over::Landed(_)))
}

/// Where a launch stands, for what waits on it.
enum Standing {
    /// Not answered, or held: not yet launched.
    Unlaunched,
    /// Launched, at the place Flume named where it named one, and not
    /// landed.
    Launched(Option<String>),
    Landed,
    Refused(Option<String>),
    /// Dropped before it was launched.
    Dropped,
}

impl Standing {
    /// Where it stands, in the runner's own words.
    fn words(&self) -> String {
        match self {
            Standing::Unlaunched => "not yet launched".to_string(),
            Standing::Launched(Some(place)) => format!("launched at {place}, not landed"),
            Standing::Launched(None) => "launched, not landed".to_string(),
            Standing::Landed => "landed".to_string(),
            Standing::Refused(Some(words)) => format!("refused: {words}"),
            Standing::Refused(None) => "refused".to_string(),
            Standing::Dropped => "dropped, so its place will never land".to_string(),
        }
    }
}

/// The runner's words refusing `what`, where it is a confirm the runner
/// carries out for no control plane: one made as the runner's own name,
/// whose ends the runner carries and confirms itself
/// (each-recipient-confirms-its-own-ends), or one naming no key, which
/// confirms nothing.
fn refused_confirm(what: &ActSort) -> Option<String> {
    let ActSort::Confirm {
        recipient,
        deliveries,
    } = what
    else {
        return None;
    };
    if recipient == flume::RECIPIENT {
        Some(format!(
            "{} is the runner's own name, whose ends the runner confirms itself",
            flume::RECIPIENT
        ))
    } else if deliveries.is_empty() {
        Some("a confirm naming no delivery key confirms nothing".to_string())
    } else {
        None
    }
}

/// The runner's words refusing `what`, where it is a hold with no words,
/// which would take the place out of stalling with nothing said of who
/// makes the move. The runner judges no words but their absence.
fn refused_hold(what: &ActSort) -> Option<String> {
    match what {
        ActSort::Hold { words, .. } if words.is_empty() => {
            Some("a hold with no words says nothing of who makes the move".to_string())
        }
        _ => None,
    }
}

/// An act's sort, as its lines name it.
fn sort(what: &ActSort) -> String {
    match what {
        ActSort::Retry { .. } => "retry".to_string(),
        ActSort::Land => "land".to_string(),
        ActSort::Confirm { recipient, .. } => format!("confirm as {recipient}"),
        // A hold's words stay out of its line, as a retry's do.
        ActSort::Hold { bound_interval, .. } => format!("hold for {bound_interval}s"),
        ActSort::Drop => "drop".to_string(),
        ActSort::Priority(priority) => format!("priority {priority}"),
        ActSort::Done => "done".to_string(),
    }
}

/// The location of the place whose entry is `entry`: its `place`, or,
/// for the record Flume keeps of a place tidied while an end of it is
/// pending, `<location>@<at>`, the location it stood at.
fn place_of(entry: &Value) -> Option<String> {
    let named = facts::location(entry)?;
    let tidied = entry.pointer("/phase/tidied").is_some();
    let stood = named
        .rsplit_once('@')
        .filter(|(_, at)| tidied && !at.is_empty() && at.bytes().all(|byte| byte.is_ascii_digit()));
    Some(stood.map_or(named, |(location, _)| location).to_string())
}

/// Room on the host and in each of its streams, as the pass's one
/// `flume --json status` gives it, counted down as the pass launches
/// (flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room).
/// Room is Flume's: the runner reads it and adds no bound of its own.
struct Room {
    host: Option<facts::Room>,
    streams: Vec<facts::StreamRoom>,
}

impl Room {
    fn read(listing: Option<&Value>) -> Room {
        Room {
            host: listing.and_then(facts::host_room),
            streams: listing.map(facts::streams).unwrap_or_default(),
        }
    }

    /// Why a launch running in `stream`, or naming none, has no room, or
    /// none where it has room. The host has room while its room is
    /// unbounded or above zero. A stream Flume lists has room while the
    /// host has, its own room is unbounded or above zero, and no place
    /// waits in its queue. A stream Flume does not list is no room
    /// question: Flume's refusal of it is the launch's answer. A launch
    /// naming no stream runs in the one Flume's host configuration gives
    /// it, which its status does not say, so it is judged by the host's
    /// room alone.
    fn lacks(&self, stream: Option<&str>) -> Option<String> {
        if !open(self.host) {
            return Some("waits for room on this host".to_string());
        }
        let listed = stream.and_then(|name| self.streams.iter().find(|s| s.name == name))?;
        if open(listed.room) && listed.queue_empty == Some(true) {
            return None;
        }
        Some(format!("waits for room in the stream {}", listed.name))
    }

    /// Counts one launch against the host's room and `stream`'s, where
    /// each is a number.
    fn take(&mut self, stream: Option<&str>) {
        count_down(&mut self.host);
        if let Some(listed) =
            stream.and_then(|name| self.streams.iter_mut().find(|s| s.name == name))
        {
            count_down(&mut listed.room);
        }
    }
}

/// Whether `room`, as Flume gives it, is unbounded or above zero. A room
/// Flume's status does not give as either is none.
fn open(room: Option<facts::Room>) -> bool {
    match room {
        Some(facts::Room::Unbounded) => true,
        Some(facts::Room::Count(count)) => count > 0,
        None => false,
    }
}

fn count_down(room: &mut Option<facts::Room>) {
    if let Some(facts::Room::Count(count)) = room {
        *count -= 1;
    }
}

/// The drive that a launch of the configured drive `drive` names: the
/// drive in the cloud its `cloud_id`, else the one it takes from the
/// registered layer, names, where `named`, the attachments read once, name
/// it; else `local`. It says nothing. The launch and the hello both read a
/// drive's target by it
/// (a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names).
fn target_of(drive: &ConfiguredDrive, named: &[Named]) -> Target {
    let cloud = drive.cloud_id.clone().map(|id| CloudDrive {
        drive: drive.name.clone(),
        id,
    });
    attached::target_in(named, cloud)
}

/// The branch Flume's place for a launch of `kind` named `name` works on,
/// `<kind>/<name>`, the kind's own name where it is an identity
/// `<source>/<name>@<version>`.
fn branch_of(kind: &str, name: &str) -> String {
    let kind = kind.split('@').next().unwrap_or(kind);
    let kind = kind.rsplit('/').next().unwrap_or(kind);
    format!("{kind}/{name}")
}

/// The runner's mark on the place it launches for `id`, `boomdrive:<id>`.
pub fn mark(id: &Id) -> String {
    format!("boomdrive:{id}")
}

/// The launch whose mark is `marked`, where it is the runner's,
/// `boomdrive:<id>`: the reverse of [`mark`].
fn marked(marked: &str) -> Option<Id> {
    marked.strip_prefix("boomdrive:").map(Id::new)
}

/// What `flume launch` is given for `offer` in the clone at `container`:
/// every field as the launch gives it, the drive `drive` the host's
/// attachments name, its priority `priority`, whether its control plane is
/// `read_through_the_runner`, and the runner's mark. It names no stream,
/// priority or intent of the runner's own
/// (flume-runs-a-launch-as-planning-gave-it), and no kinds file.
fn launch_args(
    offer: &Offer,
    container: &Path,
    drive: &str,
    priority: Option<i64>,
    read_through_the_runner: bool,
) -> LaunchArgs {
    let launch = &offer.launch;
    LaunchArgs {
        container_dir: container.to_path_buf(),
        kind: launch.kind.clone(),
        name: launch.name.clone(),
        drive: drive.to_string(),
        base: launch.base.clone(),
        stream: launch.stream.clone(),
        priority,
        intent: launch.intent.clone(),
        recipients: launch.recipients.clone(),
        read_through_the_runner,
        holds: launch
            .holds
            .iter()
            .map(|hold| (hold.stage.clone(), hold.words.clone()))
            .collect(),
        hold_submission: launch.hold_submission,
        brief: launch.brief.clone(),
        agent_settings: launch
            .agent_settings
            .iter()
            .map(|setting| (setting.field.clone(), setting.value.clone()))
            .collect(),
        mark: mark(&offer.id),
    }
}

/// When the control pass after one that began at `began` and ended at
/// `ended` is due: `poll_interval` after `began`, or, after a pass that
/// `reported`, sooner, by the midpoint between `ended` and the earliest
/// expiry of a lease the runner holds not yet lapsed, `left` after `ended`,
/// so the lease is renewed before it lapses; and never before `ended`. A
/// lapsed lease, or a pass that did not report, hastens none: while the
/// control plane cannot be reached, a pass sooner renews nothing.
pub fn next_due(
    began: Instant,
    ended: Instant,
    poll_interval: Duration,
    left: Option<Duration>,
    reported: bool,
) -> Instant {
    let polled = began + poll_interval;
    let due = match left {
        Some(left) if reported => polled.min(ended + left / 2),
        _ => polled,
    };
    due.max(ended)
}

/// How long after `now` a lease expiring at `expires` has left, or none
/// where it has lapsed by `now`.
pub fn left(expires: At, now: At) -> Option<Duration> {
    Duration::try_from(expires.time() - now.time())
        .ok()
        .filter(|left| !left.is_zero())
}

/// Whether `lease` has lapsed by `now`: it has an expiry, and `now` is
/// not before it. `At` drops a second's fraction, so an expiry `now`
/// equals has passed.
fn lapsed(lease: Lease, now: At) -> bool {
    lease.expires.is_some_and(|expires| expires <= now)
}

/// The earliest expiry of a lease `report` holds not yet lapsed at `now`.
fn expires(report: &Report, now: At) -> Option<At> {
    let launches = report.launches.values().map(|launched| launched.lease);
    let commands = report.commands.values().map(|commanded| commanded.lease);
    let previews = report.previews.values().map(|previewed| previewed.lease);
    launches
        .chain(commands)
        .chain(previews)
        .filter(|lease| !lapsed(*lease, now))
        .filter_map(|lease| lease.expires)
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Account, Drive};
    use std::path::Path;

    fn at(text: &str) -> At {
        At::parse(text).unwrap()
    }

    /// Renewed before it lapses: a lease expiring 40 seconds after the end
    /// of the pass that took it, with `poll_interval` one minute, has the
    /// next pass due no later than 20 seconds after that pass ended.
    #[test]
    fn renewed_before_it_lapses() {
        let began = Instant::now();
        let ended = began + Duration::from_secs(5);
        let minute = Duration::from_secs(60);
        let due = next_due(began, ended, minute, Some(Duration::from_secs(40)), true);
        assert_eq!(due, ended + Duration::from_secs(20));
        assert_eq!(next_due(began, ended, minute, None, true), began + minute);
        let far = Some(Duration::from_secs(600));
        assert_eq!(next_due(began, ended, minute, far, true), began + minute);
        let slow = began + Duration::from_secs(90);
        assert_eq!(next_due(began, slow, minute, None, true), slow);
    }

    /// A lapsed lease: with `poll_interval` one minute, a lease that lapsed
    /// before a pass that began at 10:00:00, and the control plane
    /// unreachable, the next pass begins at 10:01:00, and none between. A
    /// lapsed lease has no time left, so it hastens no pass, whether the
    /// pass reported or not.
    #[test]
    fn a_lapsed_lease() {
        let ten = at("2026-11-01T10:00:00Z");
        let lapsed = left(at("2026-11-01T09:59:00Z"), ten);
        assert_eq!(lapsed, None);
        assert_eq!(left(ten, ten), None, "an expiry of now has passed");
        let began = Instant::now();
        let ended = began + Duration::from_secs(5);
        let minute = Duration::from_secs(60);
        assert_eq!(
            next_due(began, ended, minute, lapsed, false),
            began + minute
        );
        assert_eq!(next_due(began, ended, minute, lapsed, true), began + minute);
    }

    /// A pass that did not report: with `poll_interval` one minute, a lease
    /// expiring 40 seconds after a pass that began at 10:00:00, and that
    /// pass's report not sent, the next pass begins at 10:01:00.
    #[test]
    fn a_pass_that_did_not_report() {
        let ten = at("2026-11-01T10:00:00Z");
        let left = left(at("2026-11-01T10:00:40Z"), ten);
        assert_eq!(left, Some(Duration::from_secs(40)));
        let began = Instant::now();
        let ended = began + Duration::from_secs(5);
        let minute = Duration::from_secs(60);
        assert_eq!(next_due(began, ended, minute, left, false), began + minute);
    }

    /// A lease has lapsed once the clock reads its expiry, and a lease
    /// with no expiry never lapses; only leases not yet lapsed give the
    /// earliest expiry.
    #[test]
    fn a_lease_lapsed_by_the_clock() {
        let ten = at("2026-11-01T10:00:00Z");
        let lease = |expires: Option<&str>| Lease {
            number: 1,
            expires: expires.map(at),
        };
        assert!(lapsed(lease(Some("2026-11-01T09:59:00Z")), ten));
        assert!(lapsed(lease(Some("2026-11-01T10:00:00Z")), ten));
        assert!(!lapsed(lease(Some("2026-11-01T10:00:01Z")), ten));
        assert!(!lapsed(lease(None), ten));
        let mut report = Report::default();
        let answer = Answer {
            outcome: Outcome::Launched,
            place_dir: None,
            words: None,
            at: ten,
        };
        for (id, expires) in [
            ("a", Some("2026-11-01T09:59:00Z")),
            ("b", Some("2026-11-01T10:05:00Z")),
            ("c", None),
        ] {
            report.answer(&Id::new(id), lease(expires), answer.clone());
        }
        assert_eq!(expires(&report, ten), Some(at("2026-11-01T10:05:00Z")));
    }

    fn config(repositories: &[&str]) -> Config {
        Config {
            repository_root: PathBuf::from("/code"),
            fetch_interval: std::time::Duration::from_secs(120),
            code_workspaces: false,
            accounts: vec![Account {
                name: "own".to_string(),
                control_plane: None,
                drives: vec![Drive {
                    name: "home".to_string(),
                    repositories: repositories
                        .iter()
                        .map(|address| Address::parse(address).unwrap())
                        .collect(),
                    cloud_id: None,
                    registered: Vec::new(),
                    registered_cloud_id: None,
                    tied: Vec::new(),
                }],
            }],
            control_plane: None,
            forge: None,
            inboxes: Vec::new(),
            local: crate::config::LocalLayer::NoFile,
            attached_drives: Vec::new(),
            registered: crate::config::RegisteredLayer::Unread,
        }
    }

    /// The clone of `address` in `container`, as `clone::find` finds one
    /// that records no drive.
    fn found(address: Address, container: &str) -> clone::Found {
        clone::Found {
            address,
            container: PathBuf::from(container),
            drive: None,
        }
    }

    #[test]
    fn a_repository_is_kept_as_the_configuration_and_the_clones_have_it() {
        let flume = Address::parse("agentplot/flume").unwrap();
        let clones = Configured::new(
            &config(&["example/crew", "agentplot/flume"]),
            vec![found(flume, "/d/repositories/agentplot/flume")],
        );
        assert_eq!(
            clones.keeping("Agentplot/Flume"),
            Keeping::Ready(Path::new("/d/repositories/agentplot/flume").into())
        );
        assert_eq!(clones.keeping("example/crew"), Keeping::NotYet);
        assert_eq!(clones.keeping("agentplot/sluice"), Keeping::NotNamed);
        assert_eq!(clones.keeping("not an address"), Keeping::NotNamed);
        assert_eq!(clones.made(), ["agentplot/flume"]);
    }

    /// Each drive's repositories with their folders: each drive is given
    /// with each address it names whose clone is made, at its container, a
    /// drive with none made is given with none, and a clone no drive names
    /// is in none.
    #[test]
    fn each_drive_names_its_repositories_whose_clones_are_made() {
        let address = |text: &str| Address::parse(text).unwrap();
        let drive = |name: &str, repositories: &[&str]| Drive {
            name: name.to_string(),
            repositories: repositories.iter().copied().map(address).collect(),
            cloud_id: None,
            registered: Vec::new(),
            registered_cloud_id: None,
            tied: Vec::new(),
        };
        let config = Config {
            accounts: vec![Account {
                name: "own".to_string(),
                control_plane: None,
                drives: vec![
                    drive("home", &["agentplot/flume", "example/crew"]),
                    drive("work", &["example/app"]),
                    drive("idle", &["example/later"]),
                ],
            }],
            ..config(&[])
        };
        let clones = Configured::new(
            &config,
            vec![
                found(
                    address("agentplot/flume"),
                    "/d/repositories/agentplot/flume",
                ),
                found(address("example/app"), "/d/repositories/example/app"),
                found(address("example/kit"), "/d/repositories/example/kit"),
            ],
        );
        let kept = |address: &str, container: &str| KeptRepository {
            address: address.to_string(),
            container_dir: container.to_string(),
        };
        let drives = clones.drives();
        assert_eq!(
            drives,
            BTreeMap::from([
                (
                    "home".to_string(),
                    vec![kept("agentplot/flume", "/d/repositories/agentplot/flume")],
                ),
                (
                    "work".to_string(),
                    vec![kept("example/app", "/d/repositories/example/app")],
                ),
                ("idle".to_string(), vec![]),
            ])
        );
        assert!(drives
            .values()
            .flatten()
            .all(|kept| kept.address != "example/kit"));
    }

    /// A cloud id written while the runner runs, as the clones of two
    /// passes read it: a drive that names no `cloud_id` is given with none,
    /// and the same drive once the local layer names one with it, read from
    /// the pass's configuration.
    #[test]
    fn a_cloud_id_written_while_the_runner_runs() {
        let managed = "[accounts.own.drives.home]\nrepositories = [\"agentplot/flume\"]\n";
        let pass = |local: Option<&str>| {
            let config = crate::config::parse_layers(
                managed,
                Path::new("/c/config.toml"),
                local,
                Path::new("/c/config.local.toml"),
                Path::new("/h"),
            )
            .unwrap();
            Configured::new(&config, vec![])
        };
        assert_eq!(
            pass(None).drive_of("agentplot/flume"),
            Some(ConfiguredDrive {
                name: "home".to_string(),
                cloud_id: None,
            })
        );
        assert_eq!(
            pass(Some("[accounts.own.drives.home]\ncloud_id = \"drv-a\"\n"))
                .drive_of("agentplot/flume"),
            Some(ConfiguredDrive {
                name: "home".to_string(),
                cloud_id: Some("drv-a".to_string()),
            })
        );
        assert_eq!(
            pass(Some("[accounts.own.drives.home]\ncloud_id = \"drv-a\"\n"))
                .drive_of("example/crew"),
            None,
            "an address no drive keeps"
        );
    }

    /// A registered repository's launch names its cloud drive:
    /// `example/openmob`, registered to `drv-b`, which an attachment names
    /// as `Fubar` and no configured drive names, is kept in the drive
    /// `fubar` for `drv-b`, and a launch in it names `drv-b`.
    #[test]
    fn a_registered_repositorys_launch_names_its_cloud_drive() {
        let accounts = tempfile::tempdir().unwrap();
        crate::attached::attach_registered(
            accounts.path(),
            "acct-1",
            &[("drv-b", Some("Fubar"))],
            &[("drv-b", &["example/openmob"])],
        );
        let config = crate::registered::over(
            config(&["example/crew"]),
            &crate::registered::read(accounts.path()),
        );
        let openmob = Address::parse("example/openmob").unwrap();
        let clones = Configured::new(
            &config,
            vec![found(openmob, "/d/repositories/example/openmob")],
        );
        let drive = clones.drive_of("example/openmob");
        assert_eq!(
            drive,
            Some(ConfiguredDrive {
                name: "fubar".to_string(),
                cloud_id: Some("drv-b".to_string()),
            })
        );
        assert_eq!(
            clones.keeping("example/openmob"),
            Keeping::Ready(Path::new("/d/repositories/example/openmob").into())
        );
        assert_eq!(
            clones.drives().get("fubar").map(Vec::len),
            Some(1),
            "the drive of its own names its clone"
        );
        let named = Attachments::At(accounts.path().to_path_buf()).named();
        let drive = drive.unwrap();
        let target = attached::target_in(
            &named,
            Some(CloudDrive {
                drive: drive.name,
                id: drive.cloud_id.unwrap(),
            }),
        );
        assert_eq!(target.id(), "drv-b");
    }

    /// A launch into the cloud drive its drive takes: `afterthought`, which
    /// names no `cloud_id`, takes `drv-b`, which an attachment names as
    /// `Afterthought` and which registers its `afterthought/swancloud`, and
    /// a launch in it names `drv-b`.
    #[test]
    fn a_launch_into_the_cloud_drive_its_drive_takes() {
        let accounts = tempfile::tempdir().unwrap();
        crate::attached::attach_registered(
            accounts.path(),
            "acct-1",
            &[("drv-b", Some("Afterthought"))],
            &[("drv-b", &["afterthought/swancloud"])],
        );
        let config = crate::registered::over(
            crate::config::parse(
                "[accounts.own.drives.afterthought]\n\
                 repositories = [\"afterthought/swancloud\"]\n",
                Path::new("/c/config.toml"),
                Path::new("/h"),
            )
            .unwrap(),
            &crate::registered::read(accounts.path()),
        );
        let swancloud = Address::parse("afterthought/swancloud").unwrap();
        let clones = Configured::new(
            &config,
            vec![found(swancloud, "/d/repositories/afterthought/swancloud")],
        );
        let drive = clones.drive_of("afterthought/swancloud");
        assert_eq!(
            drive,
            Some(ConfiguredDrive {
                name: "afterthought".to_string(),
                cloud_id: Some("drv-b".to_string()),
            })
        );
        let named = Attachments::At(accounts.path().to_path_buf()).named();
        let drive = drive.unwrap();
        let target = attached::target_in(
            &named,
            Some(CloudDrive {
                drive: drive.name,
                id: drive.cloud_id.unwrap(),
            }),
        );
        assert_eq!(target.id(), "drv-b");
    }

    /// Each configured drive with its `cloud_id`, in the configuration's
    /// order: `home`, which names `drv-a`, then `work`, which names none
    /// and has no clone made.
    #[test]
    fn each_configured_drive_with_its_cloud_id() {
        let address = |text: &str| Address::parse(text).unwrap();
        let config = Config {
            accounts: vec![Account {
                name: "own".to_string(),
                control_plane: None,
                drives: vec![
                    Drive {
                        name: "home".to_string(),
                        repositories: vec![address("agentplot/flume")],
                        cloud_id: Some("drv-a".to_string()),
                        registered: Vec::new(),
                        registered_cloud_id: None,
                        tied: Vec::new(),
                    },
                    Drive {
                        name: "work".to_string(),
                        repositories: vec![address("example/app")],
                        cloud_id: None,
                        registered: Vec::new(),
                        registered_cloud_id: None,
                        tied: Vec::new(),
                    },
                ],
            }],
            ..config(&[])
        };
        let clones = Configured::new(
            &config,
            vec![found(
                address("agentplot/flume"),
                "/d/repositories/agentplot/flume",
            )],
        );
        assert_eq!(
            clones.configured(),
            [
                ConfiguredDrive {
                    name: "home".to_string(),
                    cloud_id: Some("drv-a".to_string()),
                },
                ConfiguredDrive {
                    name: "work".to_string(),
                    cloud_id: None,
                },
            ]
        );
    }

    /// A configured drive with the cloud drive it takes: `afterthought`,
    /// which names no `cloud_id`, takes `drv-b`, which registers its
    /// `afterthought/swancloud`, and `configured()` gives it with `drv-b`,
    /// as `drive_of` does.
    #[test]
    fn a_configured_drive_with_the_cloud_drive_it_takes() {
        let accounts = tempfile::tempdir().unwrap();
        crate::attached::attach_registered(
            accounts.path(),
            "acct-1",
            &[("drv-b", Some("Afterthought"))],
            &[("drv-b", &["afterthought/swancloud"])],
        );
        let config = crate::registered::over(
            crate::config::parse(
                "[accounts.own.drives.afterthought]\n\
                 repositories = [\"afterthought/swancloud\"]\n",
                Path::new("/c/config.toml"),
                Path::new("/h"),
            )
            .unwrap(),
            &crate::registered::read(accounts.path()),
        );
        let clones = Configured::new(&config, Vec::new());
        let taken = ConfiguredDrive {
            name: "afterthought".to_string(),
            cloud_id: Some("drv-b".to_string()),
        };
        assert_eq!(clones.configured(), std::slice::from_ref(&taken));
        assert_eq!(clones.drive_of("afterthought/swancloud"), Some(taken));
    }

    #[test]
    fn a_clone_the_configuration_drops_is_dropped() {
        let flume = Address::parse("agentplot/flume").unwrap();
        let crew = Address::parse("example/crew").unwrap();
        let clones = Configured::new(
            &config(&["example/crew"]),
            vec![
                found(flume, "/d/repositories/agentplot/flume"),
                found(crew, "/d/repositories/example/crew"),
            ],
        );
        assert_eq!(
            clones.keeping("Agentplot/Flume"),
            Keeping::Dropped(Path::new("/d/repositories/agentplot/flume").into())
        );
        assert_eq!(clones.keeping("agentplot/sluice"), Keeping::NotNamed);
        assert_eq!(clones.made(), ["example/crew"]);
        assert_eq!(clones.dropped(), ["agentplot/flume"]);
    }

    /// A configuration whose drives each name their addresses, in order.
    fn drives_config(drives: &[(&str, &[&str])]) -> Config {
        let address = |text: &str| Address::parse(text).unwrap();
        Config {
            accounts: vec![Account {
                name: "own".to_string(),
                control_plane: None,
                drives: drives
                    .iter()
                    .map(|(name, repositories)| Drive {
                        name: name.to_string(),
                        repositories: repositories.iter().copied().map(address).collect(),
                        cloud_id: None,
                        registered: Vec::new(),
                        registered_cloud_id: None,
                        tied: Vec::new(),
                    })
                    .collect(),
            }],
            ..config(&[])
        }
    }

    /// A data directory of its own whose runner's status holds `held`.
    fn data_holding(held: &str) -> tempfile::TempDir {
        let data = tempfile::tempdir().unwrap();
        std::fs::write(status::file(data.path()), held).unwrap();
        data
    }

    fn unkept(address: &str, why: &str) -> UnkeptRepository {
        UnkeptRepository {
            address: address.to_string(),
            why: why.to_string(),
        }
    }

    /// Each drive's unkept repositories: each drive is given with each
    /// address it names whose clone is not made and that the status names,
    /// its folder left or its clone not made, in the configuration's
    /// order, with the words of the status's line, and a drive that names
    /// none is given with none.
    #[test]
    fn unkept_names_each_drives_repositories() {
        let address = |text: &str| Address::parse(text).unwrap();
        let data = data_holding(
            r#"{"left":[],"not_cloned":[{"address":"example/crew","why":"w"}],"folders_left":[{"address":"example/app","folder":"/d/repositories/example/app","clone_of":"elsewhere/app"}]}"#,
        );
        let clones = Configured::new(
            &drives_config(&[
                ("home", &["agentplot/flume", "example/app", "example/crew"]),
                ("work", &["example/kit"]),
            ]),
            vec![
                found(
                    address("agentplot/flume"),
                    "/d/repositories/agentplot/flume",
                ),
                found(address("example/kit"), "/d/repositories/example/kit"),
            ],
        )
        .read_status(data.path());
        assert_eq!(
            clones.unkept(),
            BTreeMap::from([
                (
                    "home".to_string(),
                    vec![
                        unkept(
                            "example/app",
                            "left: /d/repositories/example/app is a clone the runner made of \
                             elsewhere/app, so none is made",
                        ),
                        unkept("example/crew", "not cloned: w"),
                    ],
                ),
                ("work".to_string(), vec![]),
            ])
        );
    }

    /// A clone made since the status was written: a repository whose clone
    /// is made is never given unkept, nor one no drive names, whatever the
    /// status names of it.
    #[test]
    fn unkept_names_no_clone_made_since_the_status() {
        let address = |text: &str| Address::parse(text).unwrap();
        let data = data_holding(
            r#"{"left":[],"not_cloned":[{"address":"example/kit","why":"w"}],"folders_left":[{"address":"example/app","folder":"/d/repositories/example/app"}]}"#,
        );
        let clones = Configured::new(
            &drives_config(&[("home", &["example/app"])]),
            vec![found(address("example/app"), "/d/repositories/example/app")],
        )
        .read_status(data.path());
        assert_eq!(
            clones.unkept(),
            BTreeMap::from([("home".to_string(), vec![])])
        );
    }

    /// A status that cannot be read names no repository unkept: each drive
    /// is given with none.
    #[test]
    fn unkept_from_a_status_that_cannot_be_read() {
        let data = data_holding("not json");
        let clones = Configured::new(
            &drives_config(&[("home", &["example/app"]), ("work", &["example/kit"])]),
            vec![],
        )
        .read_status(data.path());
        assert_eq!(
            clones.unkept(),
            BTreeMap::from([("home".to_string(), vec![]), ("work".to_string(), vec![])])
        );
    }
}
