//! crew's own command after a report, `crew _reported <label>`, which
//! asks for the landing of each proven bolt that is not held (Boom
//! decision the-crew-control-plane-runs-crews-command-after-a-report).
//! Each partition runs it on a thread of its own, one run at a time, so
//! no report, pull, launch or act waits on it, nor another partition's
//! (no-drive-delays-another-drives-work). Each run goes through the
//! runner's halting child call, in a process group of its own with its
//! record, to its limit or the runner's halt
//! (the-runners-processes-go-through-weir-residents-child-call). A run is
//! owed at the start, after a report whose commit
//! changed a place, and after a failed run, and a report asks for a run
//! while one is owed. A run asked for before the crew is dropped still
//! runs, unless the runner's halt is set. A failure is said once for each
//! cause, until a run succeeds.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::{Command, ExitStatus};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use weir_bounded::{Halt, Stopped};
use weir_resident::children::{Call, Run};

/// The most a run of crew's command may take: ten tries of a call to a
/// remote at the family's thirty seconds, which crew's command makes
/// several of.
pub const RUN_FOR: Duration = Duration::from_secs(5 * 60);

/// crew's program, as the runner finds it: `crew` on its `PATH`, as Flume
/// and sluice are.
pub const CREW: &str = "crew";

/// crew's command line: its program, and the most a run may take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub path: PathBuf,
    pub limit: Duration,
}

impl Program {
    /// `crew` on the runner's `PATH`, each run to [`RUN_FOR`].
    pub fn on_path() -> Program {
        Program {
            path: PathBuf::from(CREW),
            limit: RUN_FOR,
        }
    }
}

/// Where a crew says its lines, shared by its pulls and reports and the
/// thread of each partition's runs.
#[derive(Clone)]
pub struct Saying(Arc<Mutex<crate::Say>>);

impl Saying {
    pub fn new(say: crate::Say) -> Saying {
        Saying(Arc::new(Mutex::new(say)))
    }

    /// Says `line`.
    pub fn say(&self, line: String) {
        let mut say = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        say(line)
    }
}

/// What a partition's runs share with its crew.
#[derive(Default)]
struct State {
    /// A run is owed: none has succeeded since the start, since a commit
    /// that changed a place, or since a failed run.
    owed: bool,
    /// A report asked for a run that has not begun.
    asked: bool,
    /// A run is going.
    running: bool,
    /// The partition's crew is dropped: no run begins.
    ending: bool,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'a>(&self, state: MutexGuard<'a, State>) -> MutexGuard<'a, State> {
        self.changed
            .wait(state)
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// One partition's runs of crew's command, on a thread of its own.
pub struct Runs {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Runs {
    /// The runs of `crew _reported <label>` by `program`, each through
    /// `run`, the runner's halting call, which ends it at the runner's
    /// halt, none begun once `halt` is set, each failure said through
    /// `say`. A run is owed from the start, so the first report asks for
    /// one.
    pub fn new(
        label: &str,
        program: &Program,
        (halt, run): (&Halt, &Arc<dyn Run>),
        say: &Saying,
    ) -> Runs {
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                owed: true,
                ..State::default()
            }),
            changed: Condvar::new(),
        });
        let thread = {
            let (shared, label, program, halt, run, say) = (
                shared.clone(),
                label.to_string(),
                program.clone(),
                halt.clone(),
                run.clone(),
                say.clone(),
            );
            thread::Builder::new()
                .name(format!("crew-reported-{label}"))
                .spawn(move || work(&shared, &label, &program, (&halt, &*run), &say))
                .expect("a thread for crew's command")
        };
        Runs {
            shared,
            thread: Some(thread),
        }
    }

    /// Takes a report whose write succeeded, its commit changing a place
    /// or not: a run is asked for where one is owed, to begin once the
    /// run in hand, if any, has ended.
    pub fn reported(&self, places_changed: bool) {
        let mut state = self.shared.lock();
        state.owed |= places_changed;
        if state.owed {
            state.asked = true;
            self.shared.changed.notify_all();
        }
    }

    /// Waits until no run is asked for or going: a test's way to read what
    /// a run did. The wait ends at the run's end, its limit or the runner's
    /// halt.
    pub fn wait(&self) {
        let mut state = self.shared.lock();
        while (state.asked || state.running) && !state.ending {
            state = self.shared.wait(state);
        }
    }
}

impl Drop for Runs {
    /// The run a report asked for still runs, so a runner that reports and
    /// ends, as `boomdrive run --once` does, runs crew's command after its
    /// report; no run begins after it, nor any once the runner's halt is
    /// set, which the runner's stop sets before it drops its parts. Each
    /// run is waited for: it ends by itself, at its limit or at the halt.
    fn drop(&mut self) {
        self.shared.lock().ending = true;
        self.shared.changed.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The partition's thread: each run asked for, one at a time, until the
/// crew is dropped with no run asked for, or the runner's halt is set. A
/// failed run leaves a run owed, and says its cause once until a run
/// succeeds.
fn work(
    shared: &Shared,
    label: &str,
    program: &Program,
    (halt, run): (&Halt, &dyn Run),
    say: &Saying,
) {
    let mut said: BTreeSet<String> = BTreeSet::new();
    loop {
        {
            let mut state = shared.lock();
            while !state.asked && !state.ending {
                state = shared.wait(state);
            }
            if state.ending && (!state.asked || halt.halted()) {
                return;
            }
            state.asked = false;
            state.owed = false;
            state.running = true;
        }
        let ran = reported(label, program, run);
        if ran.is_err() {
            shared.lock().owed = true;
        }
        match ran {
            Ok(()) if !said.is_empty() => {
                said.clear();
                say.say(format!("crew: crew _reported {label} ran, after failing"));
            }
            Ok(()) => {}
            Err(words) => {
                if said.insert(words.clone()) {
                    say.say(format!(
                        "crew: {words}; it runs again after the next report"
                    ));
                }
            }
        }
        // The run ends once what it says is said, so a wait for the runs
        // reads it.
        shared.lock().running = false;
        shared.changed.notify_all();
    }
}

/// One run of `crew _reported <label>` by `program`, its standard input
/// closed, through `run`, the runner's halting call, to the program's
/// limit or the runner's halt; or the words of its failure, naming the
/// call.
fn reported(label: &str, program: &Program, run: &dyn Run) -> Result<(), String> {
    let call = format!("crew _reported {label}");
    let mut command = Command::new(&program.path);
    command.args(["_reported", label]);
    let ended = run
        .output(Call::new("crew", command).with_limit(program.limit))
        .map_err(|error| format!("{call} could not run: {error}"))?;
    match ended.stopped {
        Some(Stopped::AtLimit) => {
            return Err(format!(
                "{call} was still going after {} and was stopped",
                weir_bounded::span(program.limit)
            ))
        }
        Some(Stopped::Halted) => return Err(format!("{call} was stopped as the runner stopped")),
        None => {}
    }
    let Some(status) = ended.status else {
        return Err(format!("{call} could not run"));
    };
    if status.success() {
        return Ok(());
    }
    let words = last_line(&ended.stderr)
        .or_else(|| last_line(&ended.stdout))
        .map(|line| format!(": {line}"))
        .unwrap_or_default();
    Err(format!("{call} {}{words}", exit(status)))
}

/// A run's exit in words: `exited <code>`, or `ended on a signal`.
fn exit(status: ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exited {code}"),
        None => "ended on a signal".to_string(),
    }
}

/// The last line of `printed` that holds anything but blanks, trimmed.
fn last_line(printed: &[u8]) -> Option<String> {
    String::from_utf8_lossy(printed)
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_line_holding_anything() {
        assert_eq!(last_line(b"one\ntwo\n\n  \n"), Some("two".to_string()));
        assert_eq!(last_line(b"  only  "), Some("only".to_string()));
        assert_eq!(last_line(b"\n \n"), None);
        assert_eq!(last_line(b""), None);
    }
}
