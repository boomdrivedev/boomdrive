//! Each tool of the set that reads an account's `host.toml` reads the one
//! that the set's Flume writes, and finds the drive that it names. The
//! file is Flume's own, written by the set's Flume's attach against a
//! stand-in for the cloud on the loopback, with its key in memory
//! (nix/flume-attach.nix): it names one drive, whose stores the cloud
//! keeps, and one repository registered to it. Each reader is the set's
//! program, by the path the devenv shell gives it, and the runner's is
//! this tree's binary
//! (the-gate-proves-the-flakes-set-with-its-own-binaries).
//!
//! A tool built on an older weir than Flume's can refuse the whole file
//! for one key it does not know. Most of them then say nothing, and take
//! the drive for one that no account holds, so each test asks for
//! something that the tool gives only for a drive it found. Nothing
//! answers at the cloud's address once the file is written, and no
//! credential store keeps a key for the scratch file, so nothing leaves
//! the host.

mod common;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use common::{Resident, Scratch};
use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};
use std::ffi::OsString;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

/// The drive that the file names.
const DRIVE: &str = "drv-0d4f";

/// A drive that no file names.
const UNNAMED: &str = "drv-none";

/// The repository registered to the drive.
const REPOSITORY: &str = "alder/site";

/// How long a tool may take to say what a test waits for.
const WITHIN: Duration = Duration::from_secs(30);

/// How long a write to a drive that syncs is watched. Headwater and
/// Rollway hold such a write for 30 seconds while the cloud has not taken
/// it, and end any other at once.
const HELD: Duration = Duration::from_secs(10);

/// A program of the set, by the variable the devenv shell gives it in.
fn set_program(variable: &str) -> PathBuf {
    match std::env::var_os(variable) {
        Some(program) if !program.is_empty() => PathBuf::from(program),
        _ => panic!(
            "{variable} is not set: the devenv shell gives the set's programs by their paths \
             (devenv.nix); run the tests in it, `devenv shell -- moon run boomdrive:test`"
        ),
    }
}

/// The stand-in for the cloud: it takes the one attach on `listener` and
/// answers it as the cloud answers that version of the call, the host
/// named by the key it sent, with the drive [`DRIVE`]. From version 3 the
/// answer gives the stores that the cloud keeps for the drive.
fn cloud(listener: &TcpListener) {
    let (mut stream, _) = listener.accept().expect("the attach's connection");
    let mut reader = BufReader::new(stream.try_clone().expect("the stream"));
    let mut line = String::new();
    reader.read_line(&mut line).expect("the request's line");
    let mut length = 0;
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).expect("a header");
        let Some((name, value)) = header.trim_end().split_once(':') else {
            break;
        };
        if name.eq_ignore_ascii_case("content-length") {
            length = value.trim().parse().expect("the body's length");
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).expect("the body");
    let request: Value = serde_json::from_slice(&body).expect("the body's JSON");
    let key = URL_SAFE_NO_PAD
        .decode(request["key"].as_str().expect("the key sent"))
        .expect("the key's base64");
    let digest: String = Sha256::digest(&key)[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let mut drive = json!({"id": DRIVE, "name": "atlas"});
    match line.split(' ').nth(1) {
        Some("/host/v1/attach") => {}
        Some("/host/v3/attach") => {
            drive["stores"] = json!([
                "boom",
                "flume",
                "headwater",
                "millpond",
                "rollway",
                "sluice",
                "timber"
            ]);
        }
        _ => panic!("the stand-in for the cloud answers no {line:?}: give it that call's answer"),
    }
    let answer = json!({"host": format!("hst-{digest}"), "account": "acct-1", "drives": [drive]})
        .to_string();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\
         connection: close\r\n\r\n{answer}",
        answer.len()
    )
    .expect("the answer");
}

/// A scratch host that the set's Flume attached.
struct Host {
    scratch: Scratch,
    /// The cloud's address, where nothing answers any more.
    address: String,
}

impl Host {
    fn attached() -> Host {
        let scratch = Scratch::new();
        std::fs::create_dir_all(scratch.root.join("tmp")).expect("the scratch TMPDIR");
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port on the loopback");
        let port = listener.local_addr().expect("the port").port();
        let host = Host {
            scratch,
            address: format!("http://127.0.0.1:{port}"),
        };
        let served = std::thread::spawn(move || cloud(&listener));
        let accounts = host.scratch.home.join(".config/flume/accounts");
        let wrote = host
            .command(&set_program("BOOMDRIVE_SET_FLUME_ATTACH"))
            .args([&host.address, "bda1.acct-1.code-1.c2VjcmV0"])
            .arg(&accounts)
            .args([DRIVE, REPOSITORY])
            .output()
            .expect("the set's Flume's attach runs");
        if !wrote.status.success() {
            // An attach that called no one leaves the stand-in waiting.
            let _ = TcpStream::connect(host.address.trim_start_matches("http://"));
            panic!("the set's flume wrote no host.toml: {}", said(&wrote));
        }
        served.join().expect("the stand-in for the cloud");
        host
    }

    /// `host.toml`, as the set's Flume wrote it.
    fn file(&self) -> String {
        let file = self
            .scratch
            .home
            .join(".config/flume/accounts/acct-1/host.toml");
        std::fs::read_to_string(file).expect("the account's host.toml")
    }

    /// `program` under the scratch environment, and nothing of the test's
    /// own but its `PATH`.
    fn command(&self, program: &Path) -> Command {
        let (root, home) = (&self.scratch.root, &self.scratch.home);
        let environment: [(&str, OsString); 5] = [
            ("PATH", std::env::var_os("PATH").unwrap_or_default()),
            ("TMPDIR", root.join("tmp").into()),
            ("XDG_STATE_HOME", home.join(".local/state").into()),
            ("XDG_CACHE_HOME", home.join(".cache").into()),
            ("SLUICE_USER_SCRATCH", self.sluice_scratch().into()),
        ];
        let mut command = Command::new(program);
        command
            .env_clear()
            .envs(self.scratch.overlay())
            .envs(environment)
            .current_dir(home)
            .stdin(Stdio::null());
        command
    }

    /// The folder where sluice's host process binds its socket.
    fn sluice_scratch(&self) -> PathBuf {
        self.scratch.root.join("u")
    }

    /// A clone of [`REPOSITORY`], whose lockfile pins one dependency.
    fn checkout(&self) -> PathBuf {
        let origin = self.scratch.origin(REPOSITORY);
        origin.commit(
            "main",
            "package.json",
            r#"{"name":"site","version":"1.0.0","dependencies":{"lodash":"4.17.20"}}"#,
        );
        origin.commit(
            "main",
            "package-lock.json",
            r#"{"name":"site","version":"1.0.0","lockfileVersion":3,"packages":{
                "":{"name":"site","version":"1.0.0","dependencies":{"lodash":"4.17.20"}},
                "node_modules/lodash":{"version":"4.17.20",
                "resolved":"https://registry.npmjs.org/lodash/-/lodash-4.17.20.tgz"}}}"#,
        );
        self.scratch
            .git(&self.scratch.home, &["clone", "--quiet", &origin.url()]);
        self.scratch.home.join("site")
    }

    /// Fails the test: `tool` does not find the drive, with its `words`.
    fn unfound(&self, tool: &str, words: &str) -> ! {
        panic!(
            "the set's {tool} does not find the drive {DRIVE} in the host.toml that the set's \
             flume writes. {tool} says:\n{}\nhost.toml:\n{}",
            words.trim_end(),
            self.file()
        )
    }

    /// Holds that `tool` finds the drive by how long its write waits:
    /// `write` gives the command that writes to a drive's store, whose
    /// write to [`DRIVE`] still waits for the cloud after [`HELD`] and
    /// after the same write to [`UNNAMED`] ended.
    fn waits_for_the_cloud(&self, tool: &str, write: impl Fn(&str) -> Command) {
        let started = Instant::now();
        let (mut named, mut unnamed) = (Run::new(write(DRIVE)), Run::new(write(UNNAMED)));
        let mut ended = false;
        while !ended || started.elapsed() < HELD {
            if named.ended() {
                self.unfound(
                    tool,
                    &format!("nothing of the cloud, and ends: {}", said(&named.output())),
                );
            }
            if !ended && unnamed.ended() {
                let output = unnamed.output();
                assert!(output.status.success(), "{tool}: {}", said(&output));
                ended = true;
            }
            assert!(
                ended || started.elapsed() < WITHIN,
                "{tool}'s write to a drive that no host.toml names did not end in {WITHIN:?}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// A child in a process group of its own, ended when dropped, so no
/// process of it outlives the test (a-leaked-child-fails-its-test).
struct Run(Option<Child>);

impl Run {
    fn new(mut command: Command) -> Run {
        let child = command
            .process_group(0)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the set's program starts");
        Run(Some(child))
    }

    fn ended(&mut self) -> bool {
        let child = self.0.as_mut().expect("a child not yet read");
        child.try_wait().expect("the child's state").is_some()
    }

    /// The output of a child that ended.
    fn output(&mut self) -> Output {
        let child = self.0.take().expect("a child not yet read");
        child.wait_with_output().expect("the child's output")
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            // SAFETY: killpg signals the group this test made for its child.
            unsafe { libc::killpg(child.id() as i32, libc::SIGKILL) };
            let _ = child.wait();
        }
    }
}

/// What a command said, with its exit.
fn said(output: &Output) -> String {
    format!(
        "{}\n{}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// Reads `file` until it holds a line with `words`, for up to [`WITHIN`]:
/// whether it came to, and all it holds.
fn comes_to_say(file: &Path, words: &str) -> (bool, String) {
    let deadline = Instant::now() + WITHIN;
    loop {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        if text.contains(words) {
            return (true, text);
        }
        if Instant::now() >= deadline {
            return (false, text);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The runner serves the repository registered to the drive: its
/// `forge-token get` for it goes on to the App's key, which the scratch
/// host does not hold, where a repository of no drive is refused first.
#[test]
fn the_runner_finds_the_drive() {
    let host = Host::attached();
    host.scratch.configure(&format!(
        "{}\n[forge]\napp_id = 1\nkey_file = \"~/no-key.pem\"\n",
        common::keeping(&[])
    ));
    let request = host.scratch.root.join("request");
    std::fs::write(
        &request,
        format!("protocol=https\nhost=github.com\npath={REPOSITORY}.git\n\n"),
    )
    .expect("git's request");
    let output = host
        .command(Path::new(env!("CARGO_BIN_EXE_boomdrive")))
        .args(["forge-token", "get"])
        .stdin(std::fs::File::open(&request).expect("git's request"))
        .output()
        .expect("the runner runs");
    if !String::from_utf8_lossy(&output.stderr).contains("no-key.pem") {
        host.unfound("boomdrive", &said(&output));
    }
}

/// sluice's daemon serves the store of each drive that a `host.toml`
/// names, and says so in its log.
#[test]
fn sluice_finds_the_drive() {
    let host = Host::attached();
    let mut daemon = host.command(&set_program("BOOMDRIVE_SET_SLUICE"));
    daemon.arg("daemon");
    let _daemon = Resident::start(daemon, &host.sluice_scratch());
    let log = host.scratch.home.join(".local/state/sluice/host/log");
    let (serves, log) = comes_to_say(&log, &format!("serves the store sluice_{DRIVE}"));
    if !serves {
        host.unfound("sluice", &log);
    }
}

/// timber's status reads the store of a drive that a `host.toml` names,
/// where no serving process syncs it, as one that is not synced now.
#[test]
fn timber_finds_the_drive() {
    let host = Host::attached();
    let output = host
        .command(&set_program("BOOMDRIVE_SET_TIMBER"))
        .args(["status", "--drive", DRIVE, "--json"])
        .current_dir(host.checkout())
        .output()
        .expect("the set's timber runs");
    let words = format!("no serving process syncs the store timber_{DRIVE}");
    if !said(&output).contains(&words) {
        host.unfound("timber", &said(&output));
    }
}

/// millpond's status names the cloud that the drive's store syncs with.
#[test]
fn millpond_finds_the_drive() {
    let host = Host::attached();
    let output = host
        .command(&set_program("BOOMDRIVE_SET_MILLPOND"))
        .args(["status", "--drive", DRIVE])
        .output()
        .expect("the set's millpond runs");
    let status: Value = serde_json::from_slice(&output.stdout).unwrap_or_default();
    if status["sync"]["backend"] != host.address.as_str() {
        host.unfound("millpond", &said(&output));
    }
}

/// boom's resident says, as it opens the drive's store, that the store
/// syncs with the cloud. The store is an empty event log, since only a
/// person's security key makes one with an entry.
#[test]
fn boom_finds_the_drive() {
    let host = Host::attached();
    let boom = set_program("BOOMDRIVE_SET_BOOM");
    let folder = host.scratch.root.join("b");
    let store = folder.join(format!("stores/boom_{DRIVE}"));
    std::fs::create_dir_all(&store).expect("the store's folder");
    std::fs::write(store.join("eventlog.db"), "").expect("the store's event log");
    let asked = |args: &[&str]| {
        let mut command = host.command(&boom);
        command.arg("--store").arg(&folder).args(args);
        command
    };
    let log = host.scratch.root.join("boom-host.log");
    let mut resident = asked(&["host"]);
    resident.stderr(std::fs::File::create(&log).expect("the resident's log"));
    let resident = resident
        .process_group(0)
        .stdout(Stdio::null())
        .spawn()
        .expect("the set's boom starts");
    let _resident = Run(Some(resident));
    let (leads, started) = comes_to_say(&log, "leads the stores of");
    assert!(leads, "the set's boom host did not start: {started}");

    let read = asked(&["--drive", DRIVE, "verify"])
        .output()
        .expect("the set's boom runs");
    let (_, log) = comes_to_say(&log, &format!("the store of the drive {DRIVE} "));
    if !log.contains(&format!("synced with the cloud at {}", host.address)) {
        host.unfound("boom", &format!("{log}{}", said(&read)));
    }
}

/// headwater's word on a release waits for the cloud to take it.
#[test]
fn headwater_finds_the_drive() {
    let host = Host::attached();
    let checkout = host.checkout();
    host.waits_for_the_cloud("headwater", |drive| {
        let mut command = host.command(&set_program("BOOMDRIVE_SET_HEADWATER"));
        command
            .args(["ack", "pkg:npm/lodash@4.17.21", "--dismiss", "--by", "x"])
            .args(["--drive", drive])
            .current_dir(&checkout);
        command
    });
}

/// Rollway's proposal waits for the cloud to take it.
#[test]
fn rollway_finds_the_drive() {
    let host = Host::attached();
    let draft = host.scratch.root.join("draft.json");
    let chore = json!({"bolts": [], "units": [{
        "repository": REPOSITORY, "bolt": null, "name": "a-chore", "kind": "chore",
        "words": "A chore.", "points": 1
    }]});
    std::fs::write(&draft, chore.to_string()).expect("the draft");
    host.waits_for_the_cloud("rollway", |drive| {
        let mut command = host.command(&set_program("BOOMDRIVE_SET_ROLLWAY"));
        command.args(["propose", "--drive", drive]).arg(&draft);
        command
    });
}
