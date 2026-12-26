//! `boomdrive run`: the start's checks, the lock that keeps one runner to
//! a data directory, the control plane the configuration names opened as
//! its parts, and the runner's threads
//! (no-drive-delays-another-drives-work). The loop keeps the host's own
//! work: a keeping pass on its timer, each landing it is told of kept at
//! once, between passes and between two repositories of a pass, and its
//! stop. Each part of the control plane is carried on a thread of its own
//! from the end of the first keeping pass: its own control passes on its
//! own timer, at once when its implementation wakes it, its own reach and
//! its own terminals, so no part's pull, act, command or report waits on
//! another's or on a keeping pass. What they share is a clone's lock, for
//! one keep or one launch, the report file's own lock, for one save of a
//! part's share, and Flume's room. Each pass, keeping or control, ends
//! with millpond's tick of each inbox the configuration names, which no
//! two passes run at once. The runner runs no settle of Flume's:
//! `flume host`, Flume's resident, keeps watch over the host
//! (flume-host-keeps-the-watch-over-the-host; one-resident-per-tool). The
//! runner opens no listening socket: every connection it makes is
//! outgoing (no-connection-comes-in-to-a-host). Each process the runner
//! starts goes through its children, owned on the data directory once it
//! holds the data directory's lock, and each that still runs at its end
//! ends with it (the-runners-processes-go-through-weir-residents-child-call).

use crate::attached::{Attachments, Unattached};
use crate::carry::{Carrier, Configured, Elsewhere, Least, Passed, Reach};
use crate::children::{self, Calls, OnEdge, CHILDREN};
use crate::config::{self, Address, Config, ControlPlaneTable, Env, LocalLayer};
use crate::flume::Flume;
use crate::flume_host::{self, Source, Subscription, Where};
use crate::forge::Forge;
use crate::git::Git;
use crate::given::{self, Given};
use crate::locks::Locks;
use crate::millpond::{self, Ticks};
use crate::pass::{HeldLists, Keeper, Keeping, Outcome};
use crate::planes;
use crate::registered::{self, Registered};
use crate::report::{self, ReportFile};
use crate::sluice::Sluice;
use crate::terminal::Relays;
use crate::version::Build;
use crate::{clone, flume, hands, hello, sluice};
use boomdrive_control::{Cause, ControlPlane, Part, Wake};
use signal_hook::consts::{SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::futures::Notified;
use tokio::sync::Notify;
use tokio::time::Instant;
use weir_bounded::Halt;
use weir_resident::children::Run;
use weir_resident::tasks::Tasks;

/// Where the runner says its lines, from the loop and every part's
/// thread, each line whole.
pub type Say<'a> = &'a (dyn Fn(String) + Sync);

/// What the loop is told between passes.
pub enum Event {
    /// A landing on a repository, which is kept at once.
    Landed(Address),
    /// The runner is to stop.
    Stop,
}

/// Tells the loop of landings, from whatever learns of them: a part's
/// pass that reads one among them.
#[derive(Clone)]
pub struct Notices {
    events: Sender<Event>,
    /// Notified at each event sent, ending the loop's wait.
    told: Arc<Notify>,
}

impl Notices {
    /// Notices sent on `events`, to the loop that holds their receiver.
    pub fn new(events: Sender<Event>) -> Notices {
        Notices {
            events,
            told: Arc::new(Notify::new()),
        }
    }

    /// Sends `event` to the loop, and ends its wait.
    fn send(&self, event: Event) {
        let _ = self.events.send(event);
        self.told.notify_waiters();
    }

    /// Tells the runner of a landing on `address`, which it keeps at once
    /// between passes or between two repositories of a pass, leaving its
    /// timer where it was. A runner that has stopped is told nothing.
    pub fn landed(&self, address: Address) {
        self.send(Event::Landed(address));
    }
}

/// The runner's edge: the tokio runtime `main` chooses, whose clock every
/// wait of the runner's loop and of its parts reads, and whose timers and
/// notices end each wait. The passes stay synchronous on the runner's
/// threads, and only their waits are the edge's
/// (a-residents-core-stays-synchronous-behind-a-tokio-edge;
/// the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock): a
/// test runs the runner on a current-thread runtime whose clock is paused,
/// and moves it.
#[derive(Clone, Debug)]
pub struct Edge(Handle);

impl Edge {
    /// The edge of the runtime `handle` names.
    pub fn of(handle: &Handle) -> Edge {
        Edge(handle.clone())
    }

    /// The runtime the edge is of.
    pub fn handle(&self) -> &Handle {
        &self.0
    }

    /// The edge's time now.
    pub fn now(&self) -> Instant {
        let _entered = self.0.enter();
        Instant::now()
    }

    /// Waits `wait` on the edge's clock, or until `stop` is set, which
    /// `told` is notified of, whichever is first.
    pub fn pause(&self, wait: Duration, stop: &AtomicBool, told: &Notify) {
        let due = self.now() + wait;
        loop {
            let notified = told.notified();
            let mut notified = std::pin::pin!(notified);
            notified.as_mut().enable();
            if stop.load(Ordering::SeqCst) || self.now() >= due {
                return;
            }
            self.wait(due, notified);
        }
    }

    /// Waits until `due`, or until `told` is notified, whichever is first.
    fn wait(&self, due: Instant, told: Pin<&mut Notified<'_>>) {
        self.0.block_on(async {
            tokio::select! {
                () = told => {}
                () = tokio::time::sleep_until(due) => {}
            }
        });
    }
}

/// A part's own wake, a change of Flume's status heard, the answers of
/// its commands coming back, and the runner's stop as that part's thread
/// waits for them: what the part's thread waits on between its passes. A
/// change heard makes the part's next pass due once its floor has passed
/// since its last pass began, its implementation's, so every change heard
/// within the floor joins that one pass, and the last of them is read by
/// it (sluice-host-alone-fetches-and-only-when-an-act-asks).
#[derive(Debug, Default)]
pub struct Bell {
    rung: Mutex<Rung>,
    changed: Notify,
}

#[derive(Debug, Default)]
struct Rung {
    /// Woken since the part's pass under way began.
    woken: bool,
    /// A change of Flume's status heard since the part's pass under way
    /// began.
    heard: bool,
    /// When the part's last pass began, none before its first.
    began: Option<Instant>,
    /// The least time from the start of the part's last pass to a pass
    /// that a change heard makes due, its implementation's.
    floor: Duration,
    /// An answer of a command of the part's came back since the part last
    /// took them.
    answered: bool,
    stopped: bool,
}

/// What a part's thread is told once it has waited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rang {
    /// Its next pass is due, and what made it so: a change of Flume's
    /// status heard, or its timer or its own wake, which win over a change
    /// heard.
    Due(Cause),
    /// An answer of a command of the part's came back, which it takes
    /// and sends before its next pass is due.
    Answered,
    /// The runner stopped: it begins no pass.
    Stopped,
}

impl Bell {
    fn rung(&self) -> MutexGuard<'_, Rung> {
        self.rung.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Wakes the part for a pass at once, its timer then timed from that
    /// pass's start.
    pub fn wake(&self) {
        self.rung().woken = true;
        self.changed.notify_waiters();
    }

    /// Tells the part a change of Flume's status was heard: its next pass
    /// is due once its floor has passed since its last pass began, at once
    /// where it has.
    pub fn heard(&self) {
        self.rung().heard = true;
        self.changed.notify_waiters();
    }

    /// Keeps the part's passes that a change heard makes due `floor` from
    /// the start of the pass before.
    pub fn keep_a_floor(&self, floor: Duration) {
        self.rung().floor = floor;
    }

    /// Tells the part an answer of a command of its came back.
    pub fn answered(&self) {
        self.rung().answered = true;
        self.changed.notify_waiters();
    }

    /// Stops the part: it begins no further pass.
    pub fn stop(&self) {
        self.rung().stopped = true;
        self.changed.notify_waiters();
    }

    /// Whether the part was woken since its pass under way began, so its
    /// next is due at once.
    pub fn woken(&self) -> bool {
        self.rung().woken
    }

    /// Whether the runner stopped, so the part begins nothing further.
    pub fn stopped(&self) -> bool {
        self.rung().stopped
    }

    /// Takes the wake, the changes heard, and the answers, that a pass
    /// beginning at `began` takes.
    pub fn begin_pass(&self, began: Instant) {
        let mut rung = self.rung();
        rung.woken = false;
        rung.heard = false;
        rung.answered = false;
        rung.began = Some(began);
    }

    /// Waits until `due`, or until the part is woken, a change heard makes
    /// its pass due, an answer of its comes back, or it is stopped. A pass
    /// due is told before an answer, which the pass takes; an answer told
    /// is taken.
    pub fn wait(&self, edge: &Edge, due: Instant) -> Rang {
        loop {
            let changed = self.changed.notified();
            let mut changed = std::pin::pin!(changed);
            changed.as_mut().enable();
            let until = {
                let mut rung = self.rung();
                if rung.stopped {
                    return Rang::Stopped;
                }
                let now = edge.now();
                let until = match (rung.heard, rung.began) {
                    (true, Some(began)) => due.min(began + rung.floor),
                    (true, None) => now,
                    (false, _) => due,
                };
                if rung.woken || now >= due {
                    return Rang::Due(Cause::Other);
                }
                if now >= until {
                    return Rang::Due(Cause::Change);
                }
                if rung.answered {
                    rung.answered = false;
                    return Rang::Answered;
                }
                until
            };
            edge.wait(until, changed);
        }
    }
}

/// Each part's bell, by its label, made as its implementation is opened
/// and handed the part's wake.
#[derive(Clone, Debug, Default)]
struct Bells(Arc<Mutex<BTreeMap<String, Arc<Bell>>>>);

impl Bells {
    fn bells(&self) -> MutexGuard<'_, BTreeMap<String, Arc<Bell>>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The bell of the part `label`.
    fn of(&self, label: &str) -> Arc<Bell> {
        Arc::clone(self.bells().entry(label.to_string()).or_default())
    }

    /// What the implementation is handed for the part `label`, to wake it
    /// when its control plane pushes the part's work.
    fn waker(&self, label: &str) -> Wake {
        let bell = self.of(label);
        Box::new(move || bell.wake())
    }

    /// Tells every part a change of Flume's status was heard.
    fn heard(&self) {
        for bell in self.bells().values() {
            bell.heard();
        }
    }

    /// Stops every part.
    fn stop(&self) {
        for bell in self.bells().values() {
            bell.stop();
        }
    }
}

/// Tells every part of a change of Flume's status heard, as the runner's
/// subscription to flume host does at each document that differs from
/// the one it holds.
#[derive(Clone, Debug)]
pub struct Changes(Bells);

impl Changes {
    /// A change of Flume's status heard: each part's next pass is due
    /// once its floor has passed since its last pass began.
    pub fn heard(&self) {
        self.0.heard();
    }
}

/// Stops the runner: it ends each try of a call to a remote in flight,
/// its own git's or crew's implementation's, as the try's limit would,
/// through the runner's halt, begins no such try, keeps no further
/// repository, begins no part's pass, lets each part end the pass in
/// hand, and says it stopped
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
#[derive(Clone)]
pub struct Stopper {
    notices: Notices,
    stop: Arc<AtomicBool>,
    bells: Bells,
    /// The runner's halt, `weir-bounded`'s, which every try made for the
    /// runner reads.
    halt: Halt,
}

impl Stopper {
    /// Stops the runner: its stop flag set first, so a keeping pass whose
    /// fetch the halt ends reads the stop before it begins the next
    /// repository; then its halt, ending every try in flight and any begun
    /// after; then its wait woken, and every part's wait woken.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.halt.halt();
        self.notices.send(Event::Stop);
        self.bells.stop();
    }
}

/// When the pass after one that began at `last_start` begins:
/// `fetch_interval` after it, or `now` where that is past.
pub fn next_pass(last_start: Instant, interval: Duration, now: Instant) -> Instant {
    (last_start + interval).max(now)
}

/// The programs the runner runs for Flume, sluice and millpond: its
/// ticks, its parts' control passes' and its terminals' relays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Programs {
    pub flume: PathBuf,
    pub sluice: PathBuf,
    pub millpond: PathBuf,
}

impl Programs {
    /// Each by its name, on the host's `PATH`.
    pub fn on_path() -> Programs {
        Programs {
            flume: PathBuf::from("flume"),
            sluice: PathBuf::from("sluice"),
            millpond: PathBuf::from("millpond"),
        }
    }

    /// The tools whose versions a hello names, these programs among them,
    /// each run through `run`.
    fn tools(&self, run: Arc<dyn Run>) -> hello::Cli {
        hello::Cli::on_path(run)
            .with("flume", &self.flume)
            .with("sluice", &self.sluice)
    }
}

/// The runner's seam to the tools it runs for its parts and its ticks:
/// Flume, sluice, the tools whose versions a hello names, millpond's tick
/// and the terminals' relays. [`Clis`] runs each tool's own command line
/// at the programs [`Programs`] names; the runner's loop and `run --once`
/// reach the tools through it alone.
pub trait Toolset: Send + Sync {
    /// Flume as a part's hands run it: its launches, acts and confirms.
    fn flume(&self) -> &dyn Flume;
    /// Flume as a part's pass reads it, its status read from flume host
    /// by `source`, every other command run as [`Toolset::flume`] runs it.
    fn flume_reading<'a>(&'a self, source: Source<'a>) -> Box<dyn Flume + 'a>;
    /// sluice, as a part's pass and its hands run it.
    fn sluice(&self) -> &dyn Sluice;
    /// The tools whose versions a hello names.
    fn versions(&self) -> &dyn hello::Tools;
    /// millpond's tick of the inbox `inbox`.
    fn tick(&self, inbox: &str) -> Result<millpond::Reply, millpond::Unrun>;
    /// The terminals relayed through Flume, each of their lines said on
    /// standard error.
    fn relays(&self) -> Relays;
}

/// Each tool's own command line, at the programs a [`Programs`] names,
/// each through the runner's child call, and the relays and the previews
/// through its children on its edge.
pub struct Clis {
    flume: flume::Cli,
    sluice: sluice::Cli,
    millpond: millpond::Cli,
    versions: hello::Cli,
    edge: OnEdge,
}

impl Clis {
    /// The programs `programs` names, each run through `run`, Flume's
    /// relays and sluice's asks of a preview started through the children
    /// on `edge`.
    pub fn new(programs: &Programs, run: Arc<dyn Run>, edge: OnEdge) -> Clis {
        Clis {
            flume: flume::Cli::new(&programs.flume, run.clone()),
            sluice: sluice::Cli::new(&programs.sluice, run.clone(), edge.clone()),
            millpond: millpond::Cli::new(&programs.millpond, run.clone()),
            versions: programs.tools(run),
            edge,
        }
    }
}

impl Toolset for Clis {
    fn flume(&self) -> &dyn Flume {
        &self.flume
    }

    fn flume_reading<'a>(&'a self, source: Source<'a>) -> Box<dyn Flume + 'a> {
        Box::new(flume_host::Resident::new(&self.flume, source))
    }

    fn sluice(&self) -> &dyn Sluice {
        &self.sluice
    }

    fn versions(&self) -> &dyn hello::Tools {
        &self.versions
    }

    fn tick(&self, inbox: &str) -> Result<millpond::Reply, millpond::Unrun> {
        self.millpond.tick(inbox)
    }

    fn relays(&self) -> Relays {
        Relays::new(self.flume.clone(), self.edge.clone(), |line| {
            eprintln!("{line}")
        })
    }
}

/// The control plane whose work the runner carries, as its start opened
/// it.
struct Control {
    /// How often each part's control pass is made, as the configuration
    /// said at start.
    poll_interval: Duration,
    /// The implementation's parts, or why it could not be opened.
    parts: Result<Vec<Part>, String>,
}

impl Control {
    /// The control plane `table` names, of the configuration file `file`,
    /// keeping what it keeps under `data`, each part woken through its
    /// bell among `bells`, and given `calls`, the runner's child calls,
    /// whose halting call and halt end every call to a remote it makes for
    /// the runner at the runner's stop
    /// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds). An
    /// implementation says its lines on standard error.
    fn open(
        table: &ControlPlaneTable,
        file: &Path,
        data: &Path,
        bells: &Bells,
        calls: &Calls,
    ) -> Control {
        let parts = planes::open(
            table,
            file,
            data,
            &|_| Box::new(|line| eprintln!("{line}")),
            &|label| bells.waker(label),
            calls,
        );
        Control {
            poll_interval: table.poll_interval,
            parts,
        }
    }
}

/// What a runner's keeper is made of at its start: the configuration, its
/// file, the data directory, the runner's git and its child calls.
pub struct Making<'a> {
    pub config: &'a Config,
    pub file: &'a Path,
    pub data: &'a Path,
    pub git: &'a Git,
    pub calls: &'a Calls,
}

/// A runner whose start's checks passed, holding the lock on its data
/// directory until it is dropped.
pub struct Runner {
    /// The build of the program that runs, which each line and hello that
    /// names the runner is given.
    build: Build,
    git: Git,
    home: PathBuf,
    /// The managed layer's file.
    file: PathBuf,
    /// The local layer's file, read over it.
    local: PathBuf,
    data: PathBuf,
    config: Config,
    /// The tools the runner runs, each tool's own command line on the
    /// host's `PATH` unless a test puts its own in place.
    toolset: Box<dyn Toolset>,
    /// The control plane the configuration names, none where it names
    /// none.
    control: Option<Control>,
    /// Where flume host's socket is, by the environment the runner started
    /// in unless a test puts its own in place.
    flume_socket: Where,
    /// Where the host's attachments are, by the environment the runner
    /// started in unless a test puts its own in place.
    attachments: Attachments,
    /// The give of the drives' repositories to flume host across the
    /// run's keeping passes.
    given: Mutex<Given>,
    /// What the run's keeping passes last said of the registered layer.
    registered_lines: registered::Lines,
    /// The runner's ticks of each inbox, shared by the loop and every
    /// part's thread.
    ticker: Ticker,
    notices: Notices,
    waiting: Receiver<Event>,
    /// The edge every wait of the loop and of each part's thread is on.
    edge: Edge,
    stop: Arc<AtomicBool>,
    /// The runner's halt, `weir-bounded`'s, which its halting call reads
    /// and its stop sets, so every try of a call to a remote made for the
    /// runner ends at it
    /// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
    halt: Halt,
    /// The tasks that own the runner's children, stopped at its end.
    tasks: Tasks,
    /// The runner's child calls, given to its git, its tools and its
    /// control plane.
    calls: Calls,
    /// The runner's children on its edge, for a relay and a preview.
    on_edge: OnEdge,
    /// Each part's bell, by its label.
    bells: Bells,
    /// Each clone's lock, which the keeper takes alone and a launch into
    /// the clone shared.
    locks: Locks,
    /// What keeps the clones, the loop's passes and the keeping of a
    /// landing: the host's, by git, each fetch given its credential by a
    /// forge made at start, which keeps the App's token for each
    /// repository across passes, minted from `[forge]`'s key or asked of
    /// a control plane that holds the App.
    keeper: Box<dyn Keeper>,
    /// The one report file, each part keeping its share of it.
    report: ReportFile,
    _lock: File,
}

/// What every part's thread carries its passes over: the host's own,
/// shared by every part.
struct Host<'a> {
    build: Build,
    git: &'a Git,
    home: &'a Path,
    file: &'a Path,
    local: &'a Path,
    data: &'a Path,
    poll_interval: Duration,
    keeper: &'a dyn Keeper,
    edge: &'a Edge,
    /// The runner's stop, and what is notified when it is set, which end
    /// a forced drop's wait.
    stop: &'a AtomicBool,
    told: &'a Notify,
    toolset: &'a dyn Toolset,
    notices: &'a Notices,
    locks: &'a Locks,
    report: &'a ReportFile,
    ticker: &'a Ticker,
    /// Where flume host's socket is.
    flume_socket: &'a Where,
    /// Where the host's attachments are.
    attachments: &'a Attachments,
    /// The runner's subscription to flume host, which each pass reads
    /// Flume's status from; none for `run --once`, whose passes ask flume
    /// host once for each read.
    subscription: Option<&'a Subscription>,
}

/// The runner's ticks: millpond's tick of each inbox the configuration
/// names, `millpond tick --inbox <name> --json`, each run once and
/// awaited at the end of each pass, keeping or control. The loop and
/// every part's thread share it, so no two ticks run at once: a pass that
/// ends while another's ticks are under way shares them, as a keeping
/// pass shares the ticks of the control pass that follows it at once, and
/// waits for nothing (no-drive-delays-another-drives-work).
struct Ticker {
    /// The `inboxes` the latest reading of the configuration gave.
    read: Mutex<Vec<String>>,
    /// Whether each inbox's last tick was answered, held while the ticks
    /// run.
    ticks: Mutex<Ticks>,
}

impl Ticker {
    /// A ticker whose ticks start from `inboxes`, as the configuration the
    /// runner started with gave them.
    fn new(inboxes: Vec<String>) -> Ticker {
        Ticker {
            read: Mutex::new(inboxes),
            ticks: Mutex::default(),
        }
    }

    /// Takes the `inboxes` a reading of the configuration gave.
    fn read(&self, inboxes: &[String]) {
        *self.read.lock().unwrap_or_else(|e| e.into_inner()) = inboxes.to_vec();
    }

    /// Runs millpond's tick of each inbox the latest reading named, in
    /// its order, and says each answer only where it changes. A tick that
    /// fails stops nothing, and where the configuration names no inbox,
    /// none runs. Where another pass's ticks are under way, runs none.
    fn tick(&self, tools: &dyn Toolset, say: Say<'_>) {
        let mut ticks = match self.ticks.try_lock() {
            Ok(ticks) => ticks,
            Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => return,
        };
        let inboxes = self.read.lock().unwrap_or_else(|e| e.into_inner()).clone();
        ticks.keep(&inboxes);
        for inbox in &inboxes {
            ticks.heard(inbox, tools.tick(inbox), &mut |line| say(line));
        }
    }
}

impl Runner {
    /// Starts a runner on the configuration `file` names, else the
    /// default one, with the local layer over it, in the environment
    /// `var` gives, its git under the environment overlay `overlay`, named
    /// by `build` wherever it names itself. The start's checks run in this
    /// order, and the first that fails refuses with why: `HOME` is set and
    /// the configuration reads, having touched nothing; the data directory
    /// is there or can be made, and no other runner holds it; then the
    /// runner owns its children on the data directory, which sweeps each
    /// group a runner that ended left there and makes `children/`; then
    /// git, run through the runner's children, is 2.48 or later, a refusal
    /// leaving the data directory, its lock and `children/` and nothing
    /// more. Then the control plane the configuration names is opened as
    /// its parts; one that cannot be is named by [`Runner::unopened`], and
    /// the runner keeps its repositories all the same. The runner makes its
    /// halt, gives it to its halting call, which its git and its control
    /// plane run each call to a remote through, and keeps it for its stop,
    /// which sets it: a try of a call to a remote in flight at the stop is
    /// ended there, and none begins after it
    /// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds;
    /// the-runners-processes-go-through-weir-residents-child-call).
    pub fn start(
        file: Option<&Path>,
        var: impl Fn(&str) -> Option<OsString>,
        overlay: Vec<(OsString, OsString)>,
        edge: Edge,
        build: Build,
    ) -> Result<Runner, String> {
        Runner::start_with(file, var, overlay, edge, build, |making| {
            Box::new(Keeping {
                git: making.git.clone(),
                forge: Forge::for_runner(making.config, making.file, &making.calls.run),
                data: making.data.to_path_buf(),
                lists: HeldLists::default(),
            })
        })
    }

    /// Starts a runner as [`Runner::start`] does, its clones kept by the
    /// keeper `keeper` makes of the configuration, its file, the data
    /// directory, the runner's git and its child calls, whose readiness
    /// the start checks where it checks git's version: how a test starts
    /// the runner over a keeper of its own, which starts no git.
    pub fn start_with(
        file: Option<&Path>,
        var: impl Fn(&str) -> Option<OsString>,
        overlay: Vec<(OsString, OsString)>,
        edge: Edge,
        build: Build,
        keeper: impl FnOnce(&Making<'_>) -> Box<dyn Keeper>,
    ) -> Result<Runner, String> {
        let flume_socket = Where::from_env(&var);
        let attachments = Attachments::from_env(&var);
        let env = Env::read(var)?;
        let file = config::config_path(file, &env);
        let local = config::local_path(&env);
        let config = config::read_layers(&file, &local, &env.home)?;
        let data = config::data_dir(&env);
        fs::create_dir_all(&data).map_err(|error| {
            format!(
                "the data directory {} cannot be made: {error}",
                data.display()
            )
        })?;
        let lock = lock(&data)?;
        let tasks = Tasks::new();
        let children = edge
            .handle()
            .block_on(children::own(&data, &tasks, CHILDREN))
            .map_err(|error| {
                format!(
                    "the runner's children in {} cannot be kept: {error}",
                    data.join("children").display()
                )
            })?;
        let halt = Halt::default();
        let calls = Calls::over(&children, &tasks, edge.handle(), &halt);
        let on_edge = OnEdge::new(children, edge.handle().clone());
        let git = Git::new(calls.run.clone(), overlay).halted_by(calls.halting.clone());
        let keeper = keeper(&Making {
            config: &config,
            file: &file,
            data: &data,
            git: &git,
            calls: &calls,
        });
        keeper.ready()?;
        let (events, waiting) = mpsc::channel();
        let notices = Notices::new(events);
        let bells = Bells::default();
        let control = config
            .control_plane
            .as_ref()
            .map(|table| Control::open(table, &file, &data, &bells, &calls));
        let report = ReportFile::new(&report::control_dir(&data));
        let ticker = Ticker::new(config.inboxes.clone());
        let toolset = Box::new(Clis::new(
            &Programs::on_path(),
            calls.run.clone(),
            on_edge.clone(),
        ));
        Ok(Runner {
            build,
            git,
            home: env.home,
            file,
            local,
            data,
            config,
            toolset,
            control,
            flume_socket,
            attachments,
            given: Mutex::new(Given::default()),
            registered_lines: registered::Lines::default(),
            ticker,
            notices,
            waiting,
            edge,
            stop: Arc::new(AtomicBool::new(false)),
            halt,
            tasks,
            calls,
            on_edge,
            bells,
            locks: Locks::new(),
            report,
            keeper,
            _lock: lock,
        })
    }

    /// Why the control plane the configuration names could not be
    /// opened, where it could not: no control pass is then made.
    pub fn unopened(&self) -> Option<&str> {
        match &self.control {
            Some(Control {
                parts: Err(why), ..
            }) => Some(why),
            _ => None,
        }
    }

    /// Carries the work of the parts `open` makes, handed the wake of
    /// each part by its label as an implementation's opener is, in place
    /// of the implementation the configuration names, at the poll
    /// interval it names: how a test runs the runner over control planes
    /// of its own. Refused where the configuration names no control plane.
    pub fn carry_for(
        &mut self,
        open: impl FnOnce(&dyn Fn(&str) -> Wake) -> Vec<Part>,
    ) -> Result<(), String> {
        let bells = self.bells.clone();
        let Some(control) = &mut self.control else {
            return Err("the configuration names no control plane".to_string());
        };
        control.parts = Ok(open(&|label| bells.waker(label)));
        Ok(())
    }

    /// Runs the tools `toolset` gives in place of each tool's own command
    /// line: how a test runs the runner over tools held in memory.
    pub fn toolset(&mut self, toolset: Box<dyn Toolset>) {
        self.toolset = toolset;
    }

    /// Runs `programs` in place of those on the host's `PATH`: how a test
    /// runs the runner with tools of its own, a control plane named or
    /// not.
    pub fn tools(&mut self, programs: Programs) {
        self.toolset = Box::new(Clis::new(
            &programs,
            self.calls.run.clone(),
            self.on_edge.clone(),
        ));
    }

    /// The runner's child calls: how a test gives a tool of its own the
    /// runner's children.
    pub fn calls(&self) -> &Calls {
        &self.calls
    }

    /// The runner's children on its edge: how a test gives a relay of its
    /// own the runner's children.
    pub fn on_edge(&self) -> &OnEdge {
        &self.on_edge
    }

    /// Ends the runner, once its passes have returned: its parts are
    /// dropped, so each run of crew's command asked for runs or is halted,
    /// and then its tasks stop on the edge, ending each child that is left
    /// with its grace and waiting for each, so no child of the runner's
    /// outlives it and `children/` holds no record of it. The lock on the
    /// data directory goes last
    /// (the-runners-processes-go-through-weir-residents-child-call).
    pub fn end(mut self) {
        self.control = None;
        self.edge.handle().block_on(self.tasks.stop());
    }

    /// Puts flume host's socket at `socket`, in place of the one the
    /// runner's environment names: a test's stub flume host.
    pub fn flume_socket(&mut self, socket: PathBuf) {
        self.flume_socket = Where::At(socket);
    }

    /// Reads the host's attachments in the accounts folder `folder`, in
    /// place of the one the runner's environment names: a test's scratch
    /// attachments.
    pub fn attachments(&mut self, folder: PathBuf) {
        self.attachments = Attachments::At(folder);
    }

    /// What tells the runner of landings.
    pub fn notices(&self) -> Notices {
        self.notices.clone()
    }

    /// What tells every part of a change of Flume's status heard.
    pub fn changes(&self) -> Changes {
        Changes(self.bells.clone())
    }

    /// What stops the runner.
    pub fn stopper(&self) -> Stopper {
        Stopper {
            notices: self.notices.clone(),
            stop: Arc::clone(&self.stop),
            bells: self.bells.clone(),
            halt: self.halt.clone(),
        }
    }

    /// Stops the runner on SIGTERM or SIGINT, from a thread that waits
    /// for either.
    pub fn stop_on_signals(&self) -> Result<(), String> {
        let mut signals = Signals::new([SIGTERM, SIGINT])
            .map_err(|error| format!("SIGTERM and SIGINT cannot be caught: {error}"))?;
        let stopper = self.stopper();
        thread::spawn(move || {
            for _ in signals.forever() {
                stopper.stop();
            }
        });
        Ok(())
    }

    /// The line the runner starts with: `boomdrive --version`'s words,
    /// its root tree and its build, then the repositories both layers
    /// keep, its configuration file, data directory and repository root.
    pub fn started(&self) -> String {
        let kept = match self.config.repositories().count() {
            1 => "1 repository".to_string(),
            n => format!("{n} repositories"),
        };
        format!(
            "boomdrive {}: keeping {kept} from {}; data {}; repository root {}",
            self.build,
            self.file.display(),
            self.data.display(),
            self.config.repository_root.display()
        )
    }

    /// The parts the runner carries, taken from it while they are
    /// carried; none where the configuration names no control plane or it
    /// was not opened.
    fn take_parts(&mut self) -> Vec<Part> {
        match &mut self.control {
            Some(Control {
                parts: Ok(parts), ..
            }) => std::mem::take(parts),
            _ => Vec::new(),
        }
    }

    /// Gives the parts taken back.
    fn give_back(&mut self, parts: Vec<Part>) {
        if let Some(Control {
            parts: Ok(held), ..
        }) = &mut self.control
        {
            *held = parts;
        }
    }

    /// What each part's thread carries its passes over, none where the
    /// configuration names no control plane.
    fn host(&self) -> Option<Host<'_>> {
        let control = self.control.as_ref()?;
        Some(Host {
            build: self.build,
            git: &self.git,
            home: &self.home,
            file: &self.file,
            local: &self.local,
            data: &self.data,
            poll_interval: control.poll_interval,
            keeper: &*self.keeper,
            edge: &self.edge,
            stop: &self.stop,
            told: &self.notices.told,
            toolset: &*self.toolset,
            notices: &self.notices,
            locks: &self.locks,
            report: &self.report,
            ticker: &self.ticker,
            flume_socket: &self.flume_socket,
            attachments: &self.attachments,
            subscription: None,
        })
    }

    /// One keeping pass over the configuration the runner started with,
    /// saying how it read the local layer as a running runner's first
    /// pass does, the registered layer read over it, then the give, then, where it names a control plane, one control pass
    /// of each part, side by side: failed where a git call of the keeping
    /// pass failed, or no part both pulled and reported, its control
    /// plane unopened among it. Each part's pass carries out every act,
    /// since no pass follows it. Then the ticks that end them: a tick
    /// refused or unanswered is said, and no failure. Stopped, as
    /// `boomdrive run` is, it ends the try of a call to a remote in
    /// flight and begins none, through its halt, keeps no further
    /// repository, begins no part's pass once its keeping pass has ended
    /// and no tick, lets each part end the pass in hand, says it stopped,
    /// and fails.
    pub fn once(&mut self, say: Say<'_>) -> Outcome {
        self.say_local(&mut LocalLayer::NoFile, &self.config.local, say);
        let config = self.registered_saying(self.config.clone(), say);
        self.give(&config, say);
        let kept = self.keeper.pass(
            &config,
            &self.locks,
            &self.stop,
            &mut || false,
            &mut |line| say(line),
        );
        if self.stopped(say) {
            return Outcome::Failed;
        }
        let carried = match &self.control {
            None => Outcome::Kept,
            Some(Control { parts: Err(_), .. }) => Outcome::Failed,
            Some(_) => {
                let mut parts = self.take_parts();
                let host = self.host().expect("a control plane named");
                let reported = thread::scope(|scope| {
                    let passes: Vec<_> = parts
                        .iter_mut()
                        .map(|part| {
                            let (host, config) = (&host, config.clone());
                            scope.spawn(move || {
                                let relays = host.toolset.relays();
                                let (reach, least, unattached, elsewhere) = (
                                    Reach::default(),
                                    Least::default(),
                                    Unattached::default(),
                                    Elsewhere::default(),
                                );
                                host.carry_once(
                                    part,
                                    Ok(config),
                                    &relays,
                                    (&reach, &least, &unattached, &elsewhere),
                                    say,
                                )
                            })
                        })
                        .collect();
                    passes
                        .into_iter()
                        .map(|pass| pass.join().expect("a part's pass ends"))
                        .filter(|passed| passed.reported)
                        .count()
                });
                self.give_back(parts);
                match reported {
                    0 => Outcome::Failed,
                    _ => Outcome::Kept,
                }
            }
        };
        if self.stopped(say) {
            return Outcome::Failed;
        }
        self.ticker.tick(&*self.toolset, say);
        kept.and(carried)
    }

    /// Whether the runner was stopped, saying so where it was.
    fn stopped(&self, say: Say<'_>) -> bool {
        let stopped = self.stop.load(Ordering::SeqCst);
        if stopped {
            say("boomdrive: stopped".to_string());
        }
        stopped
    }

    /// Passes until stopped. A keeping pass is made at once, on the
    /// configuration the runner started with, then one each
    /// `fetch_interval` after the start of the one before, the
    /// configuration read again for each, its local layer over its
    /// managed one, and how it read the local layer said where that
    /// differs from the last one said; the registered layer is read over
    /// it, and its lines said once each way, then the give. A pass that
    /// cannot read it names
    /// why and keeps nothing. Between passes, and between two
    /// repositories of a keeping pass, each landing it is told of is kept
    /// at once. Where the runner carries a control plane's work, each
    /// part is carried on a thread of its own from the end of the first
    /// keeping pass: a control pass at once, then one each
    /// `poll_interval` after the start of the part's one before, sooner,
    /// after a pass that reported, before a lease of the part's not yet
    /// lapsed lapses, and at once when its implementation wakes it. Each
    /// pass, keeping or control, ends with the ticks of each inbox,
    /// before its thread waits. Stopped, it ends the try of a call to a
    /// remote in flight, its own fetch's or a part's, and begins none,
    /// through its halt, keeps no further repository, begins no part's
    /// pass and no tick, waits for each part to end the pass in hand, and
    /// says so.
    pub fn keep(&mut self, say: Say<'_>) {
        let mut parts = self.take_parts();
        let bells: Vec<Arc<Bell>> = parts
            .iter()
            .map(|part| {
                let bell = self.bells.of(&part.label);
                bell.keep_a_floor(part.plane.status_wake_floor());
                bell
            })
            .collect();
        let this = &*self;
        // One subscription to flume host for every part, held while the
        // runner carries any.
        let subscription = Subscription::new(this.flume_socket.clone(), this.build);
        let carries = !parts.is_empty();
        let host = this.host().map(|host| Host {
            subscription: Some(&subscription),
            ..host
        });
        let mut unstarted = Some(parts.iter_mut().zip(bells.iter()));
        thread::scope(|scope| {
            if carries && host.is_some() {
                let (subscription, stop, bells) = (&subscription, &*this.stop, &this.bells);
                let (edge, told) = (&this.edge, &*this.notices.told);
                scope.spawn(move || {
                    subscription.hold(
                        stop,
                        &|wait| edge.pause(wait, stop, told),
                        &|| bells.heard(),
                        &|line| say(line),
                    );
                });
            }
            let mut started = Some(this.config.clone());
            let mut fetch_interval = this.config.fetch_interval;
            let mut keep_due = this.edge.now();
            let mut said_local = LocalLayer::NoFile;
            'passes: loop {
                let mut kept = false;
                if this.edge.now() >= keep_due {
                    kept = true;
                    let began = this.edge.now();
                    let read = match started.take() {
                        Some(config) => Ok(config),
                        None => this.read(),
                    };
                    match read {
                        Ok(config) => {
                            this.say_local(&mut said_local, &config.local, say);
                            fetch_interval = config.fetch_interval;
                            this.ticker.read(&config.inboxes);
                            let config = this.registered_saying(config, say);
                            this.give(&config, say);
                            this.keeper.pass(
                                &config,
                                &this.locks,
                                &this.stop,
                                &mut || this.between(say),
                                &mut |line| say(line),
                            );
                        }
                        Err(why) => say(format!("boomdrive: {why}: nothing kept this pass")),
                    }
                    keep_due = next_pass(began, fetch_interval, this.edge.now());
                }
                if this.stop.load(Ordering::SeqCst) {
                    break 'passes;
                }
                let mut followed = false;
                if let (Some(host), Some(unstarted)) = (&host, unstarted.take()) {
                    for (part, bell) in unstarted {
                        followed = true;
                        scope.spawn(move || host.carry_on(part, bell, say));
                    }
                }
                // A keeping pass that each part's first control pass
                // follows at once shares their ticks, so no launch waits
                // behind a tick; a keeping pass on a configuration that
                // did not read ticks all the same.
                if kept && !followed {
                    this.ticker.tick(&*this.toolset, say);
                }
                loop {
                    if this.stop.load(Ordering::SeqCst) {
                        break 'passes;
                    }
                    let told = this.notices.told.notified();
                    let mut told = std::pin::pin!(told);
                    told.as_mut().enable();
                    match this.waiting.try_recv() {
                        Ok(Event::Landed(address)) => this.landed(&address, say),
                        Ok(Event::Stop) => break 'passes,
                        Err(TryRecvError::Empty) if this.edge.now() >= keep_due => break,
                        Err(TryRecvError::Empty) => this.edge.wait(keep_due, told),
                        Err(TryRecvError::Disconnected) => {
                            unreachable!("the runner holds a sender of its own")
                        }
                    }
                }
            }
            // Every part begins no further pass, and the scope waits for
            // each to end the pass in hand.
            for bell in &bells {
                bell.stop();
            }
        });
        self.give_back(parts);
        say("boomdrive: stopped".to_string());
    }

    /// Says how a keeping pass read the local layer, `read`, where it
    /// differs from `said`, the last one said, once each way.
    fn say_local(&self, said: &mut LocalLayer, read: &LocalLayer, say: Say<'_>) {
        if read != said {
            say(local_line(&self.local, read));
            *said = read.clone();
        }
    }

    /// Gives flume host, on the socket that [`Where`] finds, the
    /// repositories of each drive of `config`, the registered layer read
    /// over it, that names a cloud drive by its `cloud_id` or takes one,
    /// before the keeper's pass, saying each line of the give; a give not
    /// taken stops nothing of the pass. While [`given::holds_back`], it
    /// asks flume host nothing, so flume host keeps what it was last given.
    fn give(&self, config: &Config, say: Say<'_>) {
        if given::holds_back(config) {
            return;
        }
        let drives = given::drives(config);
        self.given.lock().unwrap_or_else(|e| e.into_inner()).pass(
            &drives,
            &mut |drives| flume_host::give(&self.flume_socket.socket()?, drives, self.build),
            &mut |line| say(line),
        );
    }

    /// `config` with the registered layer read over it, as each
    /// `host.toml` stands now, before the give, saying the layer's lines once each way across the run's keeping passes
    /// (a-connected-host-clones-each-repository-registered-to-its-drives).
    fn registered_saying(&self, config: Config, say: Say<'_>) -> Config {
        let (config, registered) = over(config, &self.attachments);
        self.registered_lines
            .pass(&config, &registered, &mut |line| say(line));
        config
    }

    /// The configuration as it stands, both its layers read again.
    fn read(&self) -> Result<Config, String> {
        config::read_layers(&self.file, &self.local, &self.home)
    }

    /// Keeps each landing told since, between two repositories of a
    /// keeping pass, waiting for nothing: a stop told is read by the pass
    /// from the stop itself. Says whether it kept a landing.
    fn between(&self, say: Say<'_>) -> bool {
        let mut kept = false;
        for event in self.waiting.try_iter() {
            match event {
                Event::Landed(address) => {
                    self.landed(&address, say);
                    kept = true;
                }
                Event::Stop => {}
            }
        }
        kept
    }

    /// Keeps `address` at once, told of a landing on it, against the
    /// configuration as it stands: read again, the registered layer over
    /// it, so a repository dropped since the last pass is never fetched
    /// and a registered one is. It is kept under its lock.
    fn landed(&self, address: &Address, say: Say<'_>) {
        match self.read() {
            Ok(config) => {
                let (config, _) = over(config, &self.attachments);
                self.keeper
                    .keep_one(&config, &self.locks, address, &mut |line| say(line));
            }
            Err(why) => say(format!(
                "boomdrive: {why}: nothing kept at the landing on {address}"
            )),
        }
    }
}

/// `config` with the registered layer of `attachments`, read now, over it,
/// and the layer as it was read; nothing is said of it.
fn over(config: Config, attachments: &Attachments) -> (Config, Registered) {
    let registered = attachments.registered();
    let config = registered::over(config, &registered);
    (config, registered)
}

/// The line saying how the local layer, the file `file`, was read: taken,
/// with each key passed over and its pin; not taken, with each key it may
/// not set or its fault; or gone.
fn local_line(file: &Path, read: &LocalLayer) -> String {
    let file = file.display();
    match read {
        LocalLayer::NoFile => format!("boomdrive: {file}: gone, the managed layer read alone"),
        LocalLayer::Taken { passed_over } => {
            let mut line = format!("boomdrive: {file}: taken");
            for pinned in passed_over {
                line += &format!("; `{}` passed over, pinned by `{}`", pinned.key, pinned.pin);
            }
            line
        }
        LocalLayer::NotTaken { keys, fault } => {
            let why = match fault {
                Some(fault) => fault.clone(),
                None => {
                    let named: Vec<String> = keys.iter().map(|key| format!("`{key}`")).collect();
                    match named.as_slice() {
                        [one] => format!("{one} is a key the local layer does not set"),
                        _ => format!("{} are keys the local layer does not set", named.join(", ")),
                    }
                }
            };
            format!(
                "boomdrive: {file}: not taken, the managed layer read alone and nothing let go: \
                 {why}"
            )
        }
    }
}

impl Host<'_> {
    /// The configuration as it stands, both its layers read again, with
    /// the registered layer read over it as each `host.toml` stands now,
    /// so a control pass finds a registered repository's clone and drive.
    fn read(&self) -> Result<Config, String> {
        config::read_layers(self.file, self.local, self.home)
            .map(|config| over(config, self.attachments).0)
    }

    /// The runner's pause: waits `wait` on the edge's clock, or until the
    /// runner stops, and says whether it is still running.
    fn pause(&self, wait: Duration) -> bool {
        self.edge.pause(wait, self.stop, self.told);
        !self.stop.load(Ordering::SeqCst)
    }

    /// Carries `part` on the thread this runs on until the runner stops:
    /// a pass at once, then each when its timer, its wake or a change
    /// heard, through `bell`, says. A pass that a change alone made due
    /// leaves the timer as it stands, and the timer's pass waits out the
    /// part's floor after it, so no two of these begin within the floor
    /// (a-host-fetches-only-for-an-act-even-under-load). It carries its
    /// own reach, terminals, word of Flume's version
    /// and the places it did not launch kept across its passes, each pass
    /// followed by the ticks of each inbox. Each want's command runs on a
    /// thread of its own, kept across the part's passes, and each answer
    /// that comes back rings `bell`, so the part takes it, starts what
    /// waited on it and sends it at once, between its passes. Stopped, it
    /// begins no further pass and no tick, and waits for every command in
    /// flight to end, taking and sending their answers.
    fn carry_on(&self, part: &mut Part, bell: &Bell, say: Say<'_>) {
        let relays = self.toolset.relays();
        let floor = part.plane.status_wake_floor();
        let (reach, least, unattached, elsewhere) = (
            Reach::default(),
            Least::default(),
            Unattached::default(),
            Elsewhere::default(),
        );
        hands::carried(
            self.toolset.flume(),
            self.toolset.sluice(),
            self.locks,
            &|| bell.answered(),
            &|wait| self.pause(wait),
            |underway| {
                let mut due = self.edge.now();
                // The start of the last pass that no change heard made
                // due, which the part's timer is timed from.
                let mut timed_from = due;
                loop {
                    match bell.wait(self.edge, due) {
                        Rang::Stopped => break,
                        Rang::Answered => {
                            let read = self.read();
                            self.carry(
                                part,
                                read,
                                &relays,
                                (&reach, &least, &unattached, &elsewhere),
                                say,
                                |carrier, plane| {
                                    carrier.collect(plane, underway, &mut |line| say(line));
                                    None
                                },
                            );
                        }
                        Rang::Due(cause) => {
                            let began = self.edge.now();
                            bell.begin_pass(began);
                            let read = self.read();
                            let passed = self.carry(
                                part,
                                read,
                                &relays,
                                (&reach, &least, &unattached, &elsewhere),
                                say,
                                |carrier, plane| {
                                    let say = &mut |line| say(line);
                                    Some(carrier.carry_pass(plane, underway, cause, say))
                                },
                            );
                            if cause == Cause::Other {
                                timed_from = began;
                            }
                            let timer = timed_from + self.poll_interval;
                            // A pass a change made leaves the timer as it
                            // stands, but for the floor from its start.
                            let timer = match cause {
                                Cause::Change => timer.max(began + floor),
                                Cause::Other => timer,
                            };
                            due = passed.next_due(timer, self.edge.now());
                            // The control pass ends with the ticks of
                            // each inbox, no part of it, before the part
                            // waits.
                            if !bell.stopped() {
                                self.ticker.tick(self.toolset, say);
                            }
                        }
                    }
                }
                if !underway.idle() {
                    let read = self.read();
                    self.carry(
                        part,
                        read,
                        &relays,
                        (&reach, &least, &unattached, &elsewhere),
                        say,
                        |carrier, plane| {
                            carrier.finish(plane, underway, &mut |line| say(line));
                            None
                        },
                    );
                }
            },
        );
    }

    /// One control pass of `part`, as `run --once` makes it, against the
    /// configuration as `read` gives it, waiting for every command it
    /// starts, its lines naming the part's label. A configuration that
    /// did not read is named, and nothing is carried until it reads
    /// again.
    fn carry_once(
        &self,
        part: &mut Part,
        read: Result<Config, String>,
        relays: &Relays,
        (reach, least, unattached, elsewhere): (&Reach, &Least, &Unattached, &Elsewhere),
        say: Say<'_>,
    ) -> Passed {
        self.carry(
            part,
            read,
            relays,
            (reach, least, unattached, elsewhere),
            say,
            |carrier, plane| Some(carrier.pass(plane, &mut |line| say(line))),
        )
    }

    /// `body` with the carrier of `part` against the configuration as
    /// `read` gives it, its lines naming the part's label, and the part's
    /// control plane. A configuration that did not read is named, and
    /// nothing is carried until it reads again.
    #[allow(clippy::too_many_arguments)]
    fn carry(
        &self,
        part: &mut Part,
        read: Result<Config, String>,
        relays: &Relays,
        (reach, least, unattached, elsewhere): (&Reach, &Least, &Unattached, &Elsewhere),
        say: Say<'_>,
        body: impl FnOnce(&Carrier, &mut dyn ControlPlane) -> Option<Passed>,
    ) -> Passed {
        let label = &part.label;
        let unread = |why: String| {
            say(format!(
                "boomdrive: {label}: {why}: nothing carried this pass"
            ));
            Passed {
                expires: None,
                reported: false,
            }
        };
        let config = match read {
            Ok(config) => config,
            Err(why) => return unread(why),
        };
        let clones = match self.keeper.found() {
            Ok(clones) => Configured::new(&config, clones),
            Err(error) => {
                let repositories = clone::repositories(self.data);
                return unread(format!(
                    "{} cannot be read: {error}",
                    repositories.display()
                ));
            }
        };
        let flume = self.toolset.flume_reading(match self.subscription {
            Some(subscription) => Source::Subscription(subscription),
            None => Source::Ask(self.flume_socket, self.build),
        });
        let control_dir = report::control_dir(self.data);
        let pause = |wait| self.pause(wait);
        let carrier = Carrier {
            build: self.build,
            label,
            flume: &*flume,
            sluice: self.toolset.sluice(),
            git: self.git,
            clones: &clones,
            tools: self.toolset.versions(),
            notices: self.notices,
            control_dir: &control_dir,
            report: self.report,
            locks: self.locks,
            relays,
            reach,
            least,
            attachments: self.attachments,
            unattached,
            elsewhere,
            pause: &pause,
        };
        body(&carrier, part.plane.as_mut()).unwrap_or(Passed {
            expires: None,
            reported: false,
        })
    }
}

/// Holds `<data>/lock`, refused where another runner holds it.
fn lock(data: &Path) -> Result<File, String> {
    let path = data.join("lock");
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(format!(
            "the data directory {} is held by a running runner",
            data.display()
        )),
        Err(TryLockError::Error(error)) => {
            Err(format!("{} cannot be locked: {error}", path.display()))
        }
    }
}

/// `boomdrive run`, on the configuration `file` names, else the default
/// one: starts the runner and says so on standard error, with why its
/// control plane could not be opened where it could not, then makes one
/// keeping pass and one control pass of each part where `once`, else
/// passes until SIGTERM or SIGINT stops it. Either way SIGTERM and SIGINT
/// stop it, ending each try of a call to a remote in flight. Exits 2
/// where the runner does not start, 1 where `once`'s passes failed or
/// were stopped, and 0 otherwise. The runner names itself by `build`.
pub fn main(file: Option<&Path>, once: bool, build: Build) -> ExitCode {
    // The edge's runtime: multi-thread, as `main` chooses it for a host,
    // its one worker driving the waits' timers and the children's owner
    // tasks, which tokio's child processes need its IO driver for (the
    // decision
    // the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock).
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("boomdrive: the runner's runtime cannot be made: {error}");
            return ExitCode::from(2);
        }
    };
    let edge = Edge::of(runtime.handle());
    let started = Runner::start(file, |name| std::env::var_os(name), Vec::new(), edge, build)
        .and_then(|runner| {
            runner.stop_on_signals()?;
            Ok(runner)
        });
    let mut runner = match started {
        Ok(runner) => runner,
        Err(why) => {
            eprintln!("boomdrive: {why}");
            return ExitCode::from(2);
        }
    };
    eprintln!("{}", runner.started());
    if let Some(why) = runner.unopened() {
        eprintln!("boomdrive: {why}: no control pass runs");
    }
    let say = |line: String| eprintln!("{line}");
    let code = if once {
        match runner.once(&say) {
            Outcome::Kept => ExitCode::SUCCESS,
            Outcome::Failed => ExitCode::from(1),
        }
    } else {
        runner.keep(&say);
        ExitCode::SUCCESS
    };
    runner.end();
    code
}

#[cfg(test)]
mod tests {
    use super::{next_pass, Bell, Bells, Edge, Event, Notices, Rang, Stopper, Ticker};
    use crate::carry::next_due;
    use boomdrive_control::Cause;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::time::Duration;
    use tokio::time::Instant;

    /// A current-thread runtime whose clock is paused, and its edge.
    fn paused() -> (tokio::runtime::Runtime, Edge) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .unwrap();
        let edge = Edge::of(runtime.handle());
        (runtime, edge)
    }

    /// A pass ends while a tick is under way: a pass that ends while
    /// another's ticks run runs none, and returns without waiting for
    /// them, which it could not do here, the first tick running until the
    /// test lets it go; a pass after the first ticks ended runs its own.
    #[test]
    fn a_tick_under_way_is_shared() {
        let dir = tempfile::tempdir().unwrap();
        let (millpond, calls, go) = (
            dir.path().join("millpond"),
            dir.path().join("calls"),
            dir.path().join("go"),
        );
        let program = format!(
            "#!/bin/sh\necho \"$3\" >> '{}'\nwhile [ ! -e '{}' ]; do sleep 0.02; done\n\
             echo '{{}}'\n",
            calls.display(),
            go.display()
        );
        fs::write(&millpond, program).unwrap();
        fs::set_permissions(&millpond, fs::Permissions::from_mode(0o755)).unwrap();
        let ticker = Ticker::new(vec!["home".to_string()]);
        // The runner's children on an edge of the test's own, which the
        // ticks run through.
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let tasks = weir_resident::tasks::Tasks::new();
        let children = runtime
            .block_on(crate::children::own(
                dir.path(),
                &tasks,
                crate::children::CHILDREN,
            ))
            .unwrap();
        let programs = super::Clis::new(
            &super::Programs {
                flume: dir.path().join("flume"),
                sluice: dir.path().join("sluice"),
                millpond,
            },
            std::sync::Arc::new(children.clone()),
            crate::children::OnEdge::new(children, runtime.handle().clone()),
        );
        let said = std::sync::Mutex::new(Vec::new());
        let say = |line: String| said.lock().unwrap().push(line);
        std::thread::scope(|scope| {
            let first = scope.spawn(|| ticker.tick(&programs, &say));
            while !calls.exists() {
                std::thread::sleep(Duration::from_millis(10));
            }
            ticker.tick(&programs, &say);
            fs::write(&go, "").unwrap();
            first.join().unwrap();
        });
        assert_eq!(fs::read_to_string(&calls).unwrap(), "home\n");
        ticker.tick(&programs, &say);
        assert_eq!(fs::read_to_string(&calls).unwrap(), "home\nhome\n");
        assert_eq!(*said.lock().unwrap(), [] as [String; 0]);
    }

    /// A part's wake is read by its pass under way until its next pass
    /// begins, and ends its wait at once; the wake of one part wakes no
    /// other.
    #[test]
    fn a_wake_is_read_by_its_parts_pass_under_way() {
        let (_runtime, edge) = paused();
        let bells = Bells::default();
        let (home, work) = (bells.of("home"), bells.of("work"));
        let wake = bells.waker("home");
        assert!(!home.woken());
        wake();
        assert!(home.woken());
        assert!(!work.woken());
        let later = edge.now() + Duration::from_secs(3600);
        assert_eq!(home.wait(&edge, later), Rang::Due(Cause::Other));
        home.begin_pass(edge.now());
        assert!(!home.woken());
    }

    /// A stop ends every part's wait, and a stopped part begins no pass,
    /// however due.
    #[test]
    fn a_stop_ends_every_wait() {
        let (_runtime, edge) = paused();
        let bells = Bells::default();
        let bell = bells.of("home");
        let on = edge.clone();
        let waiting =
            std::thread::spawn(move || bell.wait(&on, on.now() + Duration::from_secs(3600)));
        std::thread::sleep(Duration::from_millis(50));
        bells.stop();
        assert_eq!(waiting.join().unwrap(), Rang::Stopped);
        let stopped = Bell::default();
        stopped.stop();
        stopped.wake();
        assert_eq!(stopped.wait(&edge, edge.now()), Rang::Stopped);
    }

    /// Stopped with a fetch or a part's read in flight, at the stopper: a
    /// stop sets the stop flag and the runner's halt, tells the loop and
    /// stops every part.
    #[test]
    fn a_stop_halts_every_try() {
        let (events, waiting) = std::sync::mpsc::channel();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let bells = Bells::default();
        let bell = bells.of("home");
        let halt = weir_bounded::Halt::default();
        let stopper = Stopper {
            notices: Notices::new(events),
            stop: std::sync::Arc::clone(&stop),
            bells,
            halt: halt.clone(),
        };
        stopper.stop();
        assert!(stop.load(std::sync::atomic::Ordering::SeqCst));
        assert!(halt.halted());
        assert!(matches!(waiting.try_recv(), Ok(Event::Stop)));
        assert!(bell.stopped());
    }

    /// Passes on the timer: with `fetch_interval` two minutes and a pass
    /// begun at 10:00:00, the next begins at 10:02:00, or at once when
    /// the pass before ends later than that.
    #[test]
    fn passes_on_the_timer() {
        let ten = Instant::now();
        let interval = Duration::from_secs(120);
        let due = ten + interval;
        assert_eq!(next_pass(ten, interval, ten + Duration::from_secs(5)), due);
        assert_eq!(next_pass(ten, interval, due), due);
        let late = ten + Duration::from_secs(150);
        assert_eq!(next_pass(ten, interval, late), late);
    }

    /// On the control timer: with `poll_interval` one minute,
    /// `fetch_interval` two minutes, and a control pass of `home` and a
    /// keeping pass begun at 10:00:00, `home`'s next control pass begins
    /// at 10:01:00, and the next keeping pass at 10:02:00, each on its
    /// own timer.
    #[test]
    fn on_the_control_timer() {
        let ten = Instant::now();
        let ended = ten + Duration::from_secs(5);
        let minute = Duration::from_secs(60);
        let control = next_due(ten + minute, ended, None, true);
        let keeping = next_pass(ten, 2 * minute, ended);
        assert_eq!(control, ten + minute);
        assert_eq!(keeping, ten + 2 * minute);
        let next_control = next_due(
            control + minute,
            control + Duration::from_secs(5),
            None,
            true,
        );
        assert_eq!(
            next_control, keeping,
            "the second control pass is due with the keeping pass"
        );
    }
}
