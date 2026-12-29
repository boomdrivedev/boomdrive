//! flume host, Flume's resident, as the runner asks it: by its socket and
//! never by a command (residents-ask-each-other-by-socket). While
//! the runner carries a control plane's parts it holds one subscription,
//! `{"ask":"subscribe","repositories":[…]}`, naming the folder of each
//! clone the passes read, and keeps the latest document, which each pass
//! reads as Flume's status; a document that differs from the one held
//! tells every part a change was heard, which makes its next pass due at
//! its implementation's floor (one-subscription-per-plugin;
//! sluice-host-alone-fetches-and-only-when-an-act-asks). A read that names
//! other folders than the subscription asked makes it ask again, naming
//! them.
//! `boomdrive run --once` asks `{"ask":"status"}` once for each read,
//! naming the folders it reads, and holds no subscription. An ask that
//! names no folder names no `repositories`.
//!
//! The socket is where flume host keeps it: `host-<key>.sock` in the
//! user's own directory, `/tmp` resolved and `flume-<uid>`, or
//! `$FLUME_USER_SCRATCH` where set, the key the first 10 hex digits of the
//! SHA-1 of flume's state folder, `$XDG_STATE_HOME/flume` or
//! `~/.local/state/flume`, resolved. Each line is one JSON object: the
//! runner says `{"hello":"boomdrive/<tree id>"}`, takes flume host's answer
//! only where it names [`PROTOCOL`], 4, that of flume host at the least
//! Flume, 0.46.0, reads the `version` it names beside it, empty where
//! flume's package wrote none, which a status gives with its document
//! (a-tool-reads-its-version-from-the-package-that-installed-it), then
//! asks. Each `{"document":…}` holds what
//! `flume --json status` prints, and the runner keeps its bytes as flume
//! host sent them. A refusal in the document is Flume's refusal, as the
//! command's exit 1 was.
//!
//! Where no flume host answers, Flume's status is unread, and the runner
//! tries again on a bounded backoff, saying one line when flume host stops
//! answering and one when it answers again. It starts no flume host,
//! which is the host's service manager's
//! (the-service-manager-starts-each-resident).

use crate::flume::{Act, Cli, Flume, HostVersion, LaunchArgs, Reply, Unrun};
use crate::given::GivenDrive;
use crate::version::Build;
use serde::Deserialize;
use serde_json::value::RawValue;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The variable that names the user's own directory, which flume host's
/// socket is in, in place of `/tmp`'s.
pub const USER_SCRATCH: &str = "FLUME_USER_SCRATCH";

/// The protocol the runner speaks with flume host: that of flume host at
/// the least Flume, [`crate::flume::LEAST`], 0.46.0, whose `status`,
/// `subscribe` and `repositories` asks are those the runner asks; flume
/// 0.45.0 added the `repositories` ask to protocol 4, changing no answer
/// of the others, and 0.46.0 speaks protocol 4 still.
pub const PROTOCOL: u64 = 4;

/// How long the runner waits for flume host to answer its hello.
pub const HELLO_WAIT: Duration = Duration::from_secs(10);

/// How long the runner waits for flume host's answer to a status ask.
const ANSWER_WAIT: Duration = Duration::from_secs(30);

/// How long a read waits for the subscription's first document.
const FIRST_WAIT: Duration = Duration::from_secs(10);

/// How often the subscription's thread looks whether the runner stopped.
const TICK: Duration = Duration::from_millis(200);

/// The subscription's first wait before it tries again, and its longest.
const BACKOFF_FIRST: Duration = Duration::from_secs(1);
const BACKOFF_MOST: Duration = Duration::from_secs(60);

/// flume host's socket for the process whose environment `var` reads, or
/// the words saying why there is none.
pub fn socket_from(var: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf, String> {
    let state = match var("XDG_STATE_HOME").filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(var("HOME").ok_or("HOME is not set")?)
            .join(".local")
            .join("state"),
    }
    .join("flume");
    let state = state.canonicalize().map_err(|error| {
        format!(
            "flume's state folder {} is not there ({error}): flume has never run as this user",
            state.display()
        )
    })?;
    let user = match var(USER_SCRATCH).filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => {
            let tmp = Path::new("/tmp")
                .canonicalize()
                .map_err(|error| format!("resolving /tmp: {error}"))?;
            // SAFETY: geteuid reads the process's effective user and
            // cannot fail.
            tmp.join(format!("flume-{}", unsafe { libc::geteuid() }))
        }
    };
    Ok(user.join(format!("host-{}.sock", key(&state))))
}

/// Where the runner finds flume host's socket: by the rule of
/// [`socket_from`] over the environment it started in, read again at each
/// try, since flume's state folder may be made after the runner starts;
/// or at a path a test gives.
#[derive(Clone, Debug)]
pub enum Where {
    Env(Vec<(String, OsString)>),
    At(PathBuf),
}

impl Where {
    /// The variables of `var` that [`socket_from`] reads.
    pub fn from_env(var: impl Fn(&str) -> Option<OsString>) -> Where {
        Where::Env(
            ["XDG_STATE_HOME", "HOME", USER_SCRATCH]
                .into_iter()
                .filter_map(|name| var(name).map(|value| (name.to_string(), value)))
                .collect(),
        )
    }

    /// The socket, or why there is none.
    pub fn socket(&self) -> Result<PathBuf, String> {
        match self {
            Where::At(socket) => Ok(socket.clone()),
            Where::Env(vars) => socket_from(|name| {
                vars.iter()
                    .find(|(key, _)| key == name)
                    .map(|(_, value)| value.clone())
            }),
        }
    }
}

/// flume's key of a folder: the first 10 hex digits of the SHA-1 of its
/// path's bytes.
pub fn key(folder: &Path) -> String {
    use sha1::{Digest, Sha1};
    use std::os::unix::ffi::OsStrExt as _;
    Sha1::digest(folder.as_os_str().as_bytes())
        .iter()
        .take(5)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// flume host's answer to a hello: its protocol, and the version it
/// names, empty where flume's package wrote no `flume.version`, as flume
/// host's answer has it from Flume 0.56.0.
#[derive(Deserialize)]
struct Hello {
    protocol: u64,
    #[serde(default)]
    version: String,
}

/// Flume's status as flume host gave it on one connection, with the
/// version flume host named in its answer to that connection's hello
/// (design Decision 7 of the change
/// the-set-writes-flumes-inbox-and-sources-for-each-drive).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    /// The document, as the runner reads Flume's status.
    pub reply: Reply,
    /// The version flume host named, none where it named an empty one, as
    /// a flume host whose package wrote no `flume.version` does
    /// (a-tool-reads-its-version-from-the-package-that-installed-it).
    pub version: Option<String>,
}

/// One line flume host sends after the hello.
#[derive(Deserialize)]
struct Line<'a> {
    #[serde(borrow)]
    document: Option<&'a RawValue>,
    error: Option<String>,
}

/// A document that is a refusal, as `flume --json status` prints one.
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

/// The document `raw` as the runner reads Flume's status: Flume's
/// refusal where it is one, else its text as flume host sent it.
pub fn reply(raw: &str) -> Reply {
    match serde_json::from_str::<Refused>(raw) {
        Ok(refused) => Reply::Refused(refused.refused.refusal.reason),
        Err(_) => Reply::Given(raw.to_string()),
    }
}

/// A connection to flume host whose hello was answered, read line by line.
struct Connection {
    socket: PathBuf,
    stream: UnixStream,
    reader: BufReader<UnixStream>,
    /// The bytes of a line read so far, kept across read timeouts.
    partial: Vec<u8>,
    /// The version flume host named in its answer to the hello, none where
    /// it named an empty one.
    version: Option<String>,
}

/// What reading a line gave.
enum Read {
    Line(String),
    /// No whole line within the read's timeout.
    Waiting,
    Ended(String),
}

impl Connection {
    /// Connects to `socket`, says the runner's hello, `boomdrive/` and the
    /// tree id of `build`, and takes flume host's answer, within [`HELLO_WAIT`].
    fn open(socket: &Path, build: Build) -> Result<Connection, String> {
        let stream = UnixStream::connect(socket)
            .map_err(|error| format!("no flume host answers on {}: {error}", socket.display()))?;
        let reader = BufReader::new(
            stream
                .try_clone()
                .map_err(|error| format!("{}: {error}", socket.display()))?,
        );
        let mut connection = Connection {
            socket: socket.to_path_buf(),
            stream,
            reader,
            partial: Vec::new(),
            version: None,
        };
        connection.send(&serde_json::json!({
            "hello": format!("boomdrive/{}", build.tree)
        }))?;
        let line = connection.line_within(HELLO_WAIT, "its hello")?;
        let hello: Hello = serde_json::from_str(&line).map_err(|error| {
            format!(
                "flume host on {} answered the hello with a line the runner cannot read ({error}): {line}",
                socket.display()
            )
        })?;
        if hello.protocol != PROTOCOL {
            return Err(format!(
                "flume host on {} speaks protocol {}, and the runner speaks protocol {PROTOCOL}",
                socket.display(),
                hello.protocol
            ));
        }
        connection.version = Some(hello.version).filter(|version| !version.is_empty());
        Ok(connection)
    }

    fn send(&mut self, line: &serde_json::Value) -> Result<(), String> {
        let mut text = line.to_string();
        text.push('\n');
        self.stream.write_all(text.as_bytes()).map_err(|error| {
            format!(
                "writing to flume host on {}: {error}",
                self.socket.display()
            )
        })
    }

    /// One line, waiting `wait` at most; one that does not come in time
    /// names `what` it answers.
    fn line_within(&mut self, wait: Duration, what: &str) -> Result<String, String> {
        let deadline = Instant::now() + wait;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(format!(
                    "flume host on {} did not answer {what} within {}s",
                    self.socket.display(),
                    wait.as_secs()
                ));
            }
            match self.read(left.min(TICK)) {
                Read::Line(line) => return Ok(line),
                Read::Waiting => {}
                Read::Ended(words) => return Err(words),
            }
        }
    }

    /// One line, waiting `wait` at most for it. macOS refuses the read's
    /// timeout, with `EINVAL`, once flume host has closed its end; a read
    /// of such a socket never waits, so it goes on and takes what flume
    /// host wrote before it closed.
    fn read(&mut self, wait: Duration) -> Read {
        if let Err(error) = self
            .stream
            .set_read_timeout(Some(wait.max(Duration::from_millis(1))))
        {
            if error.kind() != ErrorKind::InvalidInput {
                return Read::Ended(format!("{}: {error}", self.socket.display()));
            }
        }
        match self.reader.read_until(b'\n', &mut self.partial) {
            Ok(0) => Read::Ended(format!(
                "flume host on {} closed the connection",
                self.socket.display()
            )),
            Ok(_) if self.partial.ends_with(b"\n") => {
                let line = String::from_utf8_lossy(&self.partial)
                    .trim_end()
                    .to_string();
                self.partial.clear();
                Read::Line(line)
            }
            Ok(_) => Read::Waiting,
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                Read::Waiting
            }
            Err(error) => Read::Ended(format!(
                "reading from flume host on {}: {error}",
                self.socket.display()
            )),
        }
    }

    /// The document of a line after the ask, with the version flume host
    /// named in its hello, or why the line ends what was asked.
    fn answered(&self, line: &str) -> Result<Answered, String> {
        Ok(Answered {
            reply: self.document(line)?,
            version: self.version.clone(),
        })
    }

    /// The document of a line after the ask, or why the line ends what
    /// was asked.
    fn document(&self, line: &str) -> Result<Reply, String> {
        let read: Line<'_> = serde_json::from_str(line).map_err(|error| {
            format!(
                "flume host on {} sent a line the runner cannot read ({error}): {line}",
                self.socket.display()
            )
        })?;
        match (read.document, read.error) {
            (Some(document), _) => Ok(reply(document.get())),
            (None, Some(words)) => Err(format!("flume host refused the ask: {words}")),
            (None, None) => Err(format!(
                "flume host on {} sent a line with no document: {line}",
                self.socket.display()
            )),
        }
    }
}

/// The ask `ask`, `status` or `subscribe`, naming each of `repositories`
/// by its clone's folder, and no `repositories` where it names none.
pub fn ask(ask: &str, repositories: &[String]) -> serde_json::Value {
    match repositories {
        [] => serde_json::json!({ "ask": ask }),
        named => serde_json::json!({ "ask": ask, "repositories": named }),
    }
}

/// Flume's status, asked once of flume host on `socket`:
/// `{"ask":"status"}`, naming each of `repositories` by its clone's
/// folder, as `boomdrive run --once` reads it, with the version flume host
/// named in its answer to the hello, the runner named by `build`.
pub fn status(socket: &Path, repositories: &[String], build: Build) -> Result<Answered, Unrun> {
    let mut connection = Connection::open(socket, build).map_err(Unrun)?;
    connection
        .send(&ask("status", repositories))
        .map_err(Unrun)?;
    let line = connection
        .line_within(ANSWER_WAIT, "the status ask")
        .map_err(Unrun)?;
    connection.answered(&line).map_err(Unrun)
}

/// The ask that gives flume host `drives`, as flume host takes it from
/// Flume 0.45.0:
/// `{"ask":"repositories","drives":{<drive id>:[<owner>/<name>, ...]}}`,
/// each drive in order, naming none where `drives` is empty.
pub fn repositories(drives: &[GivenDrive]) -> serde_json::Value {
    let drives: serde_json::Map<String, serde_json::Value> = drives
        .iter()
        .map(|drive| {
            let addresses = drive
                .repositories
                .iter()
                .map(|address| serde_json::Value::String(address.to_string()))
                .collect();
            (drive.id.clone(), serde_json::Value::Array(addresses))
        })
        .collect();
    serde_json::json!({ "ask": "repositories", "drives": drives })
}

/// flume host's answer to the repositories ask.
#[derive(Deserialize)]
struct Taken {
    taken: Option<bool>,
    error: Option<String>,
}

/// Gives flume host on `socket` the drives' repositories, whole, on a
/// connection of its own: the hello, which names `build`,
/// [`repositories`], flume host's answer, and the close, each wait
/// bounded as a status ask's. Taken where flume host answers
/// `{"taken":true}`; else why, flume host's own words where it answers
/// `{"error":…}`
/// (the-runner-gives-flume-host-each-drives-repositories-by-one-ask).
pub fn give(socket: &Path, drives: &[GivenDrive], build: Build) -> Result<(), String> {
    let mut connection = Connection::open(socket, build)?;
    connection.send(&repositories(drives))?;
    let line = connection.line_within(ANSWER_WAIT, "the repositories ask")?;
    let unread = |why: String| {
        format!(
            "flume host on {} answered the repositories ask with a line the runner cannot \
             read ({why}): {line}",
            socket.display()
        )
    };
    match serde_json::from_str::<Taken>(&line) {
        Ok(Taken {
            taken: Some(true), ..
        }) => Ok(()),
        Ok(Taken {
            error: Some(words), ..
        }) => Err(words),
        Ok(_) => Err(unread("neither taken nor an error".to_string())),
        Err(error) => Err(unread(error.to_string())),
    }
}

/// What the subscription holds.
enum Held {
    /// No document yet since the runner started.
    Starting,
    /// The latest document, with the version flume host named in its
    /// answer to the subscription's hello, and the folders its
    /// subscription named.
    Document(Answered, Vec<String>),
    /// The subscription is down, and why.
    Down(String),
}

/// What the subscription holds, and the folders the last read named, none
/// before the first read.
struct State {
    held: Held,
    named: Option<Vec<String>>,
}

/// The runner's one subscription to flume host: the latest document, held
/// for every part's reads.
pub struct Subscription {
    socket: Where,
    /// The runner's build, which each hello names.
    build: Build,
    state: Mutex<State>,
    changed: Condvar,
}

/// How a subscription ended.
enum Ended {
    /// The runner stopped.
    Stopped,
    /// A read named other folders than it asked, so it asks again at once.
    Named,
    /// flume host stopped answering, and why.
    Down(String),
}

impl Subscription {
    /// A subscription to flume host on `socket`, its hellos naming
    /// `build`, holding nothing yet.
    pub fn new(socket: Where, build: Build) -> Subscription {
        Subscription {
            socket,
            build,
            state: Mutex::new(State {
                held: Held::Starting,
                named: None,
            }),
            changed: Condvar::new(),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Flume's status, the latest document, with Flume's status of each of
    /// `repositories`, by its clone's folder, and the version flume host
    /// named in its answer to the subscription's hello: waiting up to ten
    /// seconds for the first document, or for one that names
    /// `repositories` where the subscription named others, and unread
    /// while the subscription is down. A document that names other folders
    /// is read as it stands.
    pub fn latest(&self, repositories: &[String]) -> Result<Answered, Unrun> {
        let mut state = self.state();
        if state.named.as_deref() != Some(repositories) {
            state.named = Some(repositories.to_vec());
        }
        let (state, _) = self
            .changed
            .wait_timeout_while(state, FIRST_WAIT, |state| match &state.held {
                Held::Starting => true,
                Held::Document(_, asked) => state.named.as_ref() != Some(asked),
                Held::Down(_) => false,
            })
            .unwrap_or_else(|e| e.into_inner());
        match &state.held {
            Held::Document(answered, _) => Ok(answered.clone()),
            Held::Down(words) => Err(Unrun(words.clone())),
            Held::Starting => Err(Unrun(
                "flume host has sent no status since the runner started".to_string(),
            )),
        }
    }

    /// The folders the last read named, none before the first read.
    fn named(&self) -> Option<Vec<String>> {
        self.state().named.clone()
    }

    /// Takes `answered`, the latest document of the subscription that
    /// named `asked`, and whether it wakes the parts: where its document
    /// differs from the one held of the same ask, or comes after flume host
    /// stopped answering. The first document, and the first of an ask that
    /// names other folders, wake none, since the read that named them waits
    /// for it.
    fn heard(&self, answered: Answered, asked: &[String]) -> bool {
        let mut state = self.state();
        let changed = match &state.held {
            Held::Starting => false,
            Held::Document(was, was_asked) => was_asked == asked && was.reply != answered.reply,
            Held::Down(_) => true,
        };
        state.held = Held::Document(answered, asked.to_vec());
        self.changed.notify_all();
        changed
    }

    fn down(&self, words: &str) {
        self.state().held = Held::Down(words.to_string());
        self.changed.notify_all();
    }

    /// Holds the subscription until `stop` is set, from the first read,
    /// which names the folders it asks: each document that differs from
    /// the one held is kept and calls `wake`; a read that names other
    /// folders makes it ask again at once, naming them; a subscription
    /// that ends, or cannot be made, is tried again on a bounded backoff.
    /// It says one line when flume host stops answering and one when it
    /// answers again. Each wait between its tries, and its wait for a
    /// first read to name folders, is `pause`'s, which the runner gives on
    /// its edge and ends at its stop
    /// (a-residents-core-stays-synchronous-behind-a-tokio-edge).
    pub fn hold(
        &self,
        stop: &AtomicBool,
        pause: &dyn Fn(Duration),
        wake: &dyn Fn(),
        say: &dyn Fn(String),
    ) {
        let mut backoff = BACKOFF_FIRST;
        let mut said_down = false;
        while !stop.load(Ordering::SeqCst) {
            let Some(named) = self.named() else {
                pause(TICK);
                continue;
            };
            let ended = self.follow(&named, stop, wake, &mut |answered| {
                backoff = BACKOFF_FIRST;
                if answered && std::mem::replace(&mut said_down, false) {
                    say("boomdrive: flume host answers again".to_string());
                }
            });
            let why = match ended {
                Ended::Stopped => break,
                Ended::Named => continue,
                Ended::Down(why) => why,
            };
            self.down(&why);
            if !std::mem::replace(&mut said_down, true) {
                say(format!("boomdrive: flume host does not answer: {why}"));
            }
            pause(jittered(backoff));
            backoff = (backoff * 2).min(BACKOFF_MOST);
        }
    }

    /// One subscription naming `named`, followed until it ends, giving
    /// why, a read names other folders, or `stop` is set. `answered` is
    /// called at each document.
    fn follow(
        &self,
        named: &[String],
        stop: &AtomicBool,
        wake: &dyn Fn(),
        answered: &mut dyn FnMut(bool),
    ) -> Ended {
        let socket = match self.socket.socket() {
            Ok(socket) => socket,
            Err(words) => return Ended::Down(words),
        };
        let mut connection = match Connection::open(&socket, self.build) {
            Ok(connection) => connection,
            Err(words) => return Ended::Down(words),
        };
        if let Err(words) = connection.send(&ask("subscribe", named)) {
            return Ended::Down(words);
        }
        while !stop.load(Ordering::SeqCst) {
            if self.named().as_deref() != Some(named) {
                return Ended::Named;
            }
            match connection.read(TICK) {
                Read::Waiting => {}
                Read::Ended(words) => return Ended::Down(words),
                Read::Line(line) => match connection.answered(&line) {
                    Ok(reply) => {
                        answered(true);
                        if self.heard(reply, named) {
                            wake();
                        }
                    }
                    Err(words) => return Ended::Down(words),
                },
            }
        }
        Ended::Stopped
    }
}

/// `wait`, give or take a quarter, so runners started together do not try
/// again together.
fn jittered(wait: Duration) -> Duration {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|now| now.subsec_nanos())
        .unwrap_or_default();
    let quarter = wait / 4;
    let span = quarter.as_nanos().max(1) * 2;
    wait - quarter + Duration::from_nanos((u128::from(nanos) % span) as u64)
}

/// Where a pass reads Flume's status: the runner's subscription, or one
/// status ask of flume host's socket, its hello naming the runner's build.
pub enum Source<'a> {
    Subscription(&'a Subscription),
    Ask(&'a Where, Build),
}

/// Flume as the running runner reaches it: its status from flume host's
/// socket, with the version flume host named in its answer to the hello,
/// and every command of Flume's by its command line.
pub struct Resident<'a> {
    cli: &'a Cli,
    source: Source<'a>,
    /// What flume host named of its version at the last status read.
    heard: Mutex<HostVersion>,
}

impl<'a> Resident<'a> {
    /// Flume by `cli`, its status read from `source`, no status read yet.
    pub fn new(cli: &'a Cli, source: Source<'a>) -> Resident<'a> {
        Resident {
            cli,
            source,
            heard: Mutex::new(HostVersion::Unanswered),
        }
    }
}

impl Flume for Resident<'_> {
    fn launch(&self, args: &LaunchArgs, brief_dir: &Path) -> Result<Reply, Unrun> {
        self.cli.launch(args, brief_dir)
    }

    fn act(&self, place: &str, act: &Act) -> Result<Reply, Unrun> {
        self.cli.act(place, act)
    }

    fn status(&self, repositories: &[String]) -> Result<Reply, Unrun> {
        let answered = match &self.source {
            Source::Subscription(subscription) => subscription.latest(repositories),
            Source::Ask(socket, build) => socket
                .socket()
                .map_err(Unrun)
                .and_then(|socket| status(&socket, repositories, *build)),
        };
        *self.heard.lock().unwrap_or_else(|e| e.into_inner()) = match &answered {
            Ok(answered) => HostVersion::named(answered.version.clone()),
            Err(_) => HostVersion::Unanswered,
        };
        answered.map(|answered| answered.reply)
    }

    fn host_version(&self) -> HostVersion {
        self.heard.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn status_of(&self, place: &str) -> Result<Reply, Unrun> {
        self.cli.status_of(place)
    }

    fn confirm(&self, recipient: &str, keys: &[String]) -> Result<Reply, Unrun> {
        self.cli.confirm(recipient, keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Edge;
    use std::collections::BTreeMap;

    /// A subscription that cannot be made waits its backoff on the
    /// runner's edge: with the edge's clock paused, it tries no second
    /// time, however long it waits in real time, and once the clock moves
    /// past the backoff it tries again; it says flume host does not
    /// answer once, and ends at the runner's stop
    /// (the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock).
    /// Its socket's path holds nothing at the first try and a file that is
    /// no socket at the second, so each try's words differ. The test
    /// orders its steps by the holder's own events, never by time: a
    /// read has named the folders before the holder starts, so the
    /// holder's first try waits on no tick of the paused clock, and the
    /// file is written only once that try is said.
    #[test]
    fn a_subscription_waits_its_backoff_on_the_edge() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .unwrap();
        let edge = Edge::of(runtime.handle());
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("host.sock");
        let subscription = Subscription::new(
            Where::At(socket.clone()),
            Build {
                tree: "unknown",
                built_by: "a test",
            },
        );
        let (stop, told) = (AtomicBool::new(false), tokio::sync::Notify::new());
        let (said, saying) = (Mutex::new(Vec::new()), Condvar::new());
        let named = ["/repositories/a".to_string()];
        subscription.state().named = Some(named.to_vec());
        let words = |subscription: &Subscription| match subscription.latest(&named) {
            Err(Unrun(words)) => words,
            Ok(reply) => panic!("a document from no flume host: {reply:?}"),
        };

        let (first, frozen, again) = std::thread::scope(|scope| {
            scope.spawn(|| {
                subscription.hold(
                    &stop,
                    &|wait| edge.pause(wait, &stop, &told),
                    &|| {},
                    &|line| {
                        said.lock().unwrap().push(line);
                        saying.notify_all();
                    },
                );
            });
            let tried =
                saying.wait_timeout_while(said.lock().unwrap(), Duration::from_secs(60), |said| {
                    said.is_empty()
                });
            drop(tried);
            let first = words(&subscription);
            std::fs::write(&socket, "").unwrap();
            // Longer than the first backoff, its jitter among it, in real
            // time: a wait that slept would have tried again.
            std::thread::sleep(BACKOFF_FIRST * 3 / 2);
            let frozen = words(&subscription);
            runtime.block_on(tokio::time::advance(BACKOFF_FIRST * 2));
            let deadline = std::time::Instant::now() + Duration::from_secs(60);
            let mut again = words(&subscription);
            while again == first && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(10));
                again = words(&subscription);
            }
            stop.store(true, Ordering::SeqCst);
            told.notify_waiters();
            (first, frozen, again)
        });

        assert_eq!(frozen, first, "a second try while the clock stood");
        assert_ne!(again, first, "no second try once the clock moved");
        assert_eq!(
            *said.lock().unwrap(),
            [format!("boomdrive: flume host does not answer: {first}")]
        );
    }

    fn env(pairs: &[(&str, &Path)]) -> impl Fn(&str) -> Option<OsString> {
        let map: BTreeMap<String, OsString> = pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.as_os_str().to_os_string()))
            .collect();
        move |name| map.get(name).cloned()
    }

    /// The socket of a scratch home: in `$FLUME_USER_SCRATCH`, named by
    /// the key of flume's state folder.
    #[test]
    fn the_socket_of_a_scratch_home() {
        let dir = tempfile::tempdir().unwrap();
        let (state, scratch) = (dir.path().join("state"), dir.path().join("scratch"));
        std::fs::create_dir_all(state.join("flume")).unwrap();
        let socket =
            socket_from(env(&[("XDG_STATE_HOME", &state), (USER_SCRATCH, &scratch)])).unwrap();
        let resolved = state.join("flume").canonicalize().unwrap();
        assert_eq!(
            socket,
            scratch.join(format!("host-{}.sock", key(&resolved)))
        );
        assert_eq!(key(&resolved).len(), 10);
    }

    #[test]
    fn a_state_folder_not_there() {
        let dir = tempfile::tempdir().unwrap();
        let words = socket_from(env(&[("XDG_STATE_HOME", dir.path())])).unwrap_err();
        assert!(
            words.contains("flume has never run as this user"),
            "{words}"
        );
    }

    #[test]
    fn the_key_is_sha1s() {
        // The first five bytes of the SHA-1 of "/a".
        assert_eq!(key(Path::new("/a")), "2256c6ac80");
    }

    /// A refusal in the document is Flume's refusal; any other document is
    /// given as flume host sent it.
    #[test]
    fn a_refusal_in_the_document() {
        assert_eq!(
            reply(r#"{"refused":{"refusal":{"reason":"no store"}}}"#),
            Reply::Refused("no store".to_string())
        );
        let given = r#"{"status":{"places":[],"host":{"room":null}}}"#;
        assert_eq!(reply(given), Reply::Given(given.to_string()));
    }

    /// A line flume host wrote before it closed its end is read, and the
    /// read after it says flume host closed the connection. The test
    /// closes flume host's end before the runner's read, the order a
    /// loaded host can run the two in (code-behaves-correctly-under-load):
    /// macOS then refuses the read's timeout.
    #[test]
    fn a_line_written_before_flume_host_closed_is_read() {
        let (stream, mut host) = UnixStream::pair().unwrap();
        host.write_all(b"{\"document\":{}}\n").unwrap();
        drop(host);
        let mut connection = Connection {
            socket: PathBuf::from("host.sock"),
            reader: BufReader::new(stream.try_clone().unwrap()),
            stream,
            partial: Vec::new(),
            version: None,
        };
        match connection.read(TICK) {
            Read::Line(line) => assert_eq!(line, r#"{"document":{}}"#),
            Read::Waiting => panic!("no line from a closed connection"),
            Read::Ended(words) => panic!("{words}"),
        }
        match connection.read(TICK) {
            Read::Ended(words) => assert!(words.contains("closed the connection"), "{words}"),
            Read::Line(line) => panic!("a line after the close: {line}"),
            Read::Waiting => panic!("a closed connection waits"),
        }
    }
}
