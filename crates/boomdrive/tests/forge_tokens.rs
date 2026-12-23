//! The Boomdrive App's tokens: a mint from the App's key, over a fake of
//! GitHub's API on the loopback address, and a cloud host's tokens asked
//! of its control plane. No test reaches the network, and each test binary
//! makes its own key (no-credential-in-the-repository).

mod common;
mod fakes;
mod github;

use boomdrive::config::{Address, ForgeApp};
use boomdrive::forge::{Asked, Forge, Https, Minted, Refused};
use boomdrive::forge_token::{self, Operation};
use boomdrive::git::Credential;
use common::{keeping, Scratch};
use github::{GitHub, Key};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

/// The App `1`, its key at `key_file`.
fn app(key_file: PathBuf) -> ForgeApp {
    ForgeApp {
        app_id: 1,
        key_file,
    }
}

fn address(text: &str) -> Address {
    Address::parse(text).expect("an address")
}

/// A forge whose mints call `github` in memory.
fn forge(github: &GitHub) -> Forge {
    Forge::over(github.api())
}

/// A forge whose mints call `github`, listening, over HTTP, each call
/// stopped at `limit`: the contract of the forge's `Https` with GitHub's
/// API.
fn over_http(github: &GitHub, limit: Duration) -> Forge {
    Forge::over(Box::new(Https::at(&github.url).calling_for(limit)))
}

/// A token for one repository, over HTTP: the contract of the forge's
/// `Https` with GitHub's API, its two calls, their methods, paths,
/// headers' JWT and body, and the token read from the answer.
#[test]
fn a_token_is_bought_for_its_repository_alone() {
    let scratch = Scratch::new();
    let github = GitHub::start();
    github.install("agentplot/flume", 7);
    let before = time::OffsetDateTime::now_utc();

    let minted = over_http(&github, Duration::from_secs(5))
        .mint(
            &app(Key::App.write(&scratch.home, 0o600)),
            &address("agentplot/flume"),
        )
        .expect("a token");

    let Minted::Token(token) = minted else {
        panic!("no token: {minted:?}");
    };
    assert_eq!(github.tokens(), [token.secret().to_string()]);
    let lasting = token.ends() - before;
    assert!(
        lasting > time::Duration::minutes(59) && lasting <= time::Duration::minutes(61),
        "{token:?}"
    );
    let requests = github.requests();
    assert_eq!(
        github.calls(),
        [
            "GET /repos/agentplot/flume/installation",
            "POST /app/installations/7/access_tokens"
        ]
    );
    assert_eq!(requests[1].body, r#"{"repositories":["flume"]}"#);
    for request in &requests {
        assert_eq!(request.signed_by, Some(Key::App), "{request:?}");
        assert_eq!(request.iss.as_deref(), Some("1"), "{request:?}");
    }
}

/// The App is not installed: the mint answers so after GitHub's one call
/// for the installation, and no token is made.
#[test]
fn the_app_not_installed_is_its_own_answer() {
    let scratch = Scratch::new();
    let github = GitHub::new();
    github.install("agentplot/sluice", 7);

    let minted = forge(&github).mint(
        &app(Key::App.write(&scratch.home, 0o600)),
        &address("agentplot/flume"),
    );

    assert_eq!(
        minted,
        Ok(Minted::NotInstalled(
            "GitHub finds no installation of app 1 on agentplot/flume".to_string()
        ))
    );
    assert_eq!(github.calls(), ["GET /repos/agentplot/flume/installation"]);
    assert!(github.tokens().is_empty());
}

/// A key others may read: the mint is refused as the host's to fix,
/// naming the key file, its mode and `chmod 600`, and GitHub is not
/// called.
#[test]
fn a_key_others_may_read_calls_no_one() {
    let scratch = Scratch::new();
    let github = GitHub::new();
    github.install("agentplot/flume", 7);
    let key_file = Key::App.write(&scratch.home, 0o644);

    let refused = forge(&github)
        .mint(&app(key_file.clone()), &address("agentplot/flume"))
        .expect_err("a refusal");

    assert!(refused.host_to_fix, "{refused:?}");
    for named in [
        key_file.display().to_string(),
        "0644".to_string(),
        "chmod 600".to_string(),
    ] {
        assert!(refused.words.contains(&named), "{named}: {}", refused.words);
    }
    assert!(github.requests().is_empty());
}

/// A key file that is no key: the mint is refused as the host's to fix,
/// naming the file, and GitHub is not called.
#[test]
fn a_key_file_that_is_no_key_calls_no_one() {
    let scratch = Scratch::new();
    let github = GitHub::new();
    github.install("agentplot/flume", 7);
    let key_file = Key::App.write(&scratch.home, 0o600);
    std::fs::write(
        &key_file,
        "-----BEGIN NOTHING-----\nAAAA\n-----END NOTHING-----\n",
    )
    .expect("the key file overwritten");

    let refused = forge(&github).mint(&app(key_file.clone()), &address("agentplot/flume"));

    assert_eq!(
        refused,
        Err(Refused {
            words: format!(
                "[forge] key_file {} holds no RSA private key in PEM",
                key_file.display()
            ),
            host_to_fix: true,
        })
    );
    assert!(github.requests().is_empty());
}

/// GitHub refuses the App: the refusal names its call, status and
/// message, its words holding neither the JWT nor any line of the key.
#[test]
fn a_refused_mint_names_github_and_holds_no_secret() {
    let scratch = Scratch::new();
    let github = GitHub::new();
    github
        .install("agentplot/flume", 7)
        .answering(401, "A JSON web token could not be decoded");

    let refused = forge(&github)
        .mint(
            &app(Key::App.write(&scratch.home, 0o600)),
            &address("agentplot/flume"),
        )
        .expect_err("a refusal");

    assert_eq!(
        refused,
        Refused {
            words: "GitHub answered 401 to finding app 1's installation on agentplot/flume: \
                    A JSON web token could not be decoded"
                .to_string(),
            host_to_fix: false,
        }
    );
    let requests = github.requests();
    assert_eq!(requests.len(), 1);
    for part in requests[0].jwt.split('.') {
        assert!(!refused.words.contains(part), "{}", refused.words);
    }
    for line in Key::App.pem().lines().filter(|line| !line.is_empty()) {
        assert!(!refused.words.contains(line), "{}", refused.words);
    }
}

/// GitHub's API never answers: the mint is stopped at its limit and
/// refused, not as the host's to fix, saying GitHub could not be reached.
#[test]
fn a_silent_api_is_stopped_at_its_limit() {
    let scratch = Scratch::new();
    let github = GitHub::start();
    github.install("agentplot/flume", 7).silent();
    let forge = over_http(&github, Duration::from_millis(500));
    // Made before the time is taken: a loaded host takes seconds to make it.
    let app = app(Key::App.write(&scratch.home, 0o600));
    let started = Instant::now();

    let refused = forge
        .mint(&app, &address("agentplot/flume"))
        .expect_err("a refusal");

    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    assert!(!refused.host_to_fix, "{refused:?}");
    assert!(
        refused.words.starts_with(
            "GitHub could not be reached to finding app 1's installation on agentplot/flume: "
        ),
        "{}",
        refused.words
    );
}

/// A configuration keeping `agentplot/flume` in the drive `home` and
/// naming the App `1`, its key written at mode 0600 into the scratch home.
fn naming_the_app(scratch: &Scratch) -> String {
    Key::App.write(&scratch.home, 0o600);
    format!(
        "{}\n[forge]\napp_id = 1\nkey_file = \"~/.config/boomdrive/app.pem\"\n",
        keeping(&["agentplot/flume"])
    )
}

/// git's request for `path` on `https://github.com`, as git writes it,
/// with the keys the runner passes over.
fn for_path(path: &str) -> String {
    format!(
        "capability[]=authtype\nprotocol=https\nhost=github.com\npath={path}\n\
         wwwauth[]=Basic realm=\"GitHub\"\n\n"
    )
}

/// `boomdrive forge-token <operation>` answered in-process, over `github`,
/// with `request` as its standard input, under the scratch host's
/// configuration and its local layer: what it answered, and what it wrote
/// on its standard output.
fn ask(
    scratch: &Scratch,
    github: &GitHub,
    operation: Operation,
    request: &str,
) -> (Result<(), Refused>, String) {
    let config = boomdrive::config::read_layers(
        &scratch.config_file(),
        &scratch.local_file(),
        &scratch.home,
    )
    .expect("a configuration");
    let mut output = Vec::new();
    let answered = forge_token::answer(
        &config,
        operation,
        &mut request.as_bytes(),
        &mut output,
        &forge(github),
    );
    (answered, String::from_utf8(output).expect("words"))
}

/// The answer to a `get` that gave `token`, ending an hour from now.
fn the_answer(output: &str, token: &str) {
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(output.lines().count(), 3, "{output}");
    assert_eq!(lines[0], "username=x-access-token");
    assert_eq!(lines[1], format!("password={token}"));
    let ends: i64 = lines[2]
        .strip_prefix("password_expiry_utc=")
        .and_then(|ends| ends.parse().ok())
        .expect("an end in seconds");
    let lasting = ends - time::OffsetDateTime::now_utc().unix_timestamp();
    assert!((59 * 60..=60 * 60).contains(&lasting), "{output}");
    assert!(output.ends_with('\n'), "{output}");
}

/// A served repository: a `get` mints its token and writes the answer on
/// standard output alone.
#[test]
fn a_get_gives_a_served_repositorys_token_on_standard_output_alone() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));
    let github = GitHub::new();
    github.install("agentplot/flume", 7);

    let (answered, output) = ask(
        &scratch,
        &github,
        Operation::Get,
        &for_path("agentplot/flume.git"),
    );

    assert_eq!(answered, Ok(()));
    let tokens = github.tokens();
    assert_eq!(tokens.len(), 1);
    the_answer(&output, &tokens[0]);
    assert_eq!(
        github.calls(),
        [
            "GET /repos/agentplot/flume/installation",
            "POST /app/installations/7/access_tokens"
        ]
    );
}

/// A repository the local layer adds is served, its token minted for it
/// alone.
#[test]
fn a_repository_the_local_layer_adds_is_served() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));
    scratch.configure_local("accounts.own.drives.home.repositories = [\"agentplot/sluice\"]\n");
    let github = GitHub::new();
    github.install("agentplot/sluice", 9);

    let (answered, output) = ask(
        &scratch,
        &github,
        Operation::Get,
        &for_path("agentplot/sluice"),
    );

    assert_eq!(answered, Ok(()));
    the_answer(&output, &github.tokens()[0]);
    assert_eq!(
        github.calls(),
        [
            "GET /repos/agentplot/sluice/installation",
            "POST /app/installations/9/access_tokens"
        ]
    );
    assert_eq!(github.requests()[1].body, r#"{"repositories":["sluice"]}"#);
}

/// Each get mints: two `get`s give two tokens, each minted afresh.
#[test]
fn each_get_mints() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));
    let github = GitHub::new();
    github.install("agentplot/flume", 7);

    let (first, once) = ask(
        &scratch,
        &github,
        Operation::Get,
        &for_path("agentplot/flume"),
    );
    let (second, twice) = ask(
        &scratch,
        &github,
        Operation::Get,
        &for_path("agentplot/flume"),
    );

    assert_eq!((first, second), (Ok(()), Ok(())));
    let tokens = github.tokens();
    assert_eq!(tokens.len(), 2);
    assert_ne!(tokens[0], tokens[1]);
    the_answer(&once, &tokens[0]);
    the_answer(&twice, &tokens[1]);
}

/// A `get` refused with `words`, as a refusal of what was asked, with
/// nothing on standard output.
fn refused_with(asked: (Result<(), Refused>, String), words: &str) {
    assert_eq!(
        asked,
        (
            Err(Refused {
                words: words.to_string(),
                host_to_fix: false,
            }),
            String::new()
        )
    );
}

/// A repository no drive serves is refused, and GitHub is not called.
#[test]
fn a_repository_no_drive_serves_is_refused() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));
    let github = GitHub::new();
    github.install("someone/else", 7);

    refused_with(
        ask(
            &scratch,
            &github,
            Operation::Get,
            &for_path("someone/else.git"),
        ),
        "someone/else is a repository of no drive this host serves",
    );
    assert!(github.requests().is_empty());
}

/// Another host, or another protocol than https, is refused; the host's
/// name is matched whatever its case.
#[test]
fn another_host_is_refused() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));
    let github = GitHub::new();
    github.install("agentplot/flume", 7);

    refused_with(
        ask(
            &scratch,
            &github,
            Operation::Get,
            "protocol=https\nhost=example.com\npath=agentplot/flume\n\n",
        ),
        "git asked for https://example.com, and the runner gives tokens for https://github.com \
         alone",
    );
    refused_with(
        ask(
            &scratch,
            &github,
            Operation::Get,
            "protocol=http\nhost=github.com\npath=agentplot/flume\n",
        ),
        "git asked for http://github.com, and the runner gives tokens for https://github.com \
         alone",
    );
    let (answered, _) = ask(
        &scratch,
        &github,
        Operation::Get,
        "protocol=https\nhost=GitHub.com\npath=agentplot/flume\n",
    );
    assert_eq!(answered, Ok(()));
}

/// A request with no path, or with a path that is no repository's
/// address, is refused, and GitHub is not called.
#[test]
fn a_request_with_no_path_is_refused() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));
    let github = GitHub::new();
    github.install("agentplot/flume", 7);

    refused_with(
        ask(
            &scratch,
            &github,
            Operation::Get,
            "protocol=https\nhost=github.com\n\n",
        ),
        "git named no repository: set credential.useHttpPath so git sends its path",
    );
    refused_with(
        ask(&scratch, &github, Operation::Get, &for_path("agentplot")),
        "agentplot is no repository's address",
    );
    assert!(github.requests().is_empty());
}

/// A repository the App is not installed on is refused, saying to install
/// the app on it.
#[test]
fn a_repository_the_app_is_not_installed_on_is_refused() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));
    let github = GitHub::new();

    refused_with(
        ask(
            &scratch,
            &github,
            Operation::Get,
            &for_path("agentplot/flume"),
        ),
        "GitHub finds no installation of app 1 on agentplot/flume: install the app on it",
    );
    assert_eq!(github.calls(), ["GET /repos/agentplot/flume/installation"]);
}

/// A token erased and asked for again: the erase revokes nothing and
/// prints nothing, and the next `get` mints afresh.
#[test]
fn an_erase_revokes_nothing_and_the_next_get_mints_afresh() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));
    let github = GitHub::new();
    github.install("agentplot/flume", 7);

    let (_, given) = ask(
        &scratch,
        &github,
        Operation::Get,
        &for_path("agentplot/flume"),
    );
    let erased = github.tokens()[0].clone();
    the_answer(&given, &erased);
    let (answered, output) = ask(
        &scratch,
        &github,
        Operation::Erase,
        &format!(
            "protocol=https\nhost=github.com\npath=agentplot/flume\n\
             username=x-access-token\npassword={erased}\n"
        ),
    );
    assert_eq!((answered, output), (Ok(()), String::new()));
    let (answered, again) = ask(
        &scratch,
        &github,
        Operation::Get,
        &for_path("agentplot/flume"),
    );

    assert_eq!(answered, Ok(()));
    let tokens = github.tokens();
    assert_eq!(tokens.len(), 2);
    assert_ne!(tokens[1], erased);
    the_answer(&again, &tokens[1]);
    assert_eq!(
        github.calls(),
        [
            "GET /repos/agentplot/flume/installation",
            "POST /app/installations/7/access_tokens",
            "GET /repos/agentplot/flume/installation",
            "POST /app/installations/7/access_tokens"
        ]
    );
}

/// Each file under `dir`, by its path beneath it, sorted.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut walking = vec![dir.to_path_buf()];
    while let Some(at) = walking.pop() {
        let Ok(entries) = std::fs::read_dir(&at) else {
            continue;
        };
        for entry in entries {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                walking.push(path);
            } else {
                found.push(path.strip_prefix(dir).expect("beneath").to_path_buf());
            }
        }
    }
    found.sort();
    found
}

/// Nothing is left behind: a `get` and a refused `get` leave the data and
/// configuration directories as they were, and the refusal holds no
/// token.
#[test]
fn nothing_is_left_behind() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));
    let github = GitHub::new();
    github.install("agentplot/flume", 7);
    let config_dir = scratch.home.join(".config");
    let before = (files(&scratch.data()), files(&config_dir));

    let (answered, _) = ask(
        &scratch,
        &github,
        Operation::Get,
        &for_path("agentplot/flume"),
    );
    assert_eq!(answered, Ok(()));
    github.answering(403, "Resource not accessible by integration");
    let (answered, output) = ask(
        &scratch,
        &github,
        Operation::Get,
        &for_path("agentplot/flume"),
    );

    let refused = answered.expect_err("a refusal");
    assert_eq!(output, "");
    let token = &github.tokens()[0];
    assert!(!refused.words.contains(token.as_str()), "{}", refused.words);
    assert_eq!((files(&scratch.data()), files(&config_dir)), before);
}

/// Whether a command reads the request on its standard input.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Request {
    /// It must read the request, so a broken pipe fails its test.
    Read,
    /// It refuses before it reads, so it may exit before the request is
    /// written, and a broken pipe is that exit.
    Unread,
}

/// What `child` answers, given `input` on its piped standard input, which
/// it reads as `request` says.
fn answer_to(mut child: Child, input: &str, request: Request) -> Output {
    let written = child
        .stdin
        .take()
        .expect("its standard input")
        .write_all(input.as_bytes());
    match written {
        Err(error) if request == Request::Unread && error.kind() == ErrorKind::BrokenPipe => {}
        written => written.expect("the request written"),
    }
    child.wait_with_output().expect("its answer")
}

/// A child that exits 2 and reads nothing, given more than a pipe holds, so
/// the write to it always breaks: the order a loaded host runs a refusal
/// in (code-behaves-correctly-under-load).
fn refused_unread(request: Request) -> Output {
    let child = Command::new("sh")
        .args(["-c", "exit 2"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("sh run");
    answer_to(child, &"x".repeat(1 << 20), request)
}

/// A command that refuses before it reads still answers, however early it
/// exits.
#[test]
fn a_refusal_before_the_request_is_read_is_its_answer() {
    assert_eq!(refused_unread(Request::Unread).status.code(), Some(2));
}

/// A command that must read the request fails its test where it does not.
#[test]
#[should_panic(expected = "the request written")]
fn a_request_that_must_be_read_fails_on_a_broken_pipe() {
    refused_unread(Request::Read);
}

/// The runner's binary run as `boomdrive forge-token <args>` on the scratch
/// host, `input` its standard input, read as `request` says.
fn run(scratch: &Scratch, args: &[&str], input: &str, request: Request) -> Output {
    let child = scratch
        .boomdrive()
        .arg("forge-token")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the runner run");
    answer_to(child, input, request)
}

/// What `output` exits with, its standard output, which every refusal
/// leaves empty, and its standard error.
fn refusal(output: &Output) -> (Option<i32>, String, String) {
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// git asks it to store: `store` is a usage error, exit 2, with nothing on
/// standard output.
#[test]
fn a_store_is_a_usage_error() {
    let scratch = Scratch::new();
    scratch.configure(&naming_the_app(&scratch));

    let (code, stdout, stderr) = refusal(&run(
        &scratch,
        &["store"],
        &for_path("agentplot/flume"),
        Request::Unread,
    ));

    assert_eq!((code, stdout.as_str()), (Some(2), ""));
    assert!(stderr.contains("Usage:"), "{stderr}");
    assert!(stderr.contains("forge-token"), "{stderr}");
}

/// No `[forge]` and no control plane that holds the App: exit 2, naming
/// what the configuration lacks.
#[test]
fn no_forge_must_be_fixed() {
    let scratch = Scratch::new();
    scratch.configure(&keeping(&["agentplot/flume"]));

    let (code, stdout, stderr) = refusal(&run(
        &scratch,
        &["get"],
        &for_path("agentplot/flume"),
        Request::Unread,
    ));

    assert_eq!((code, stdout.as_str()), (Some(2), ""));
    assert_eq!(
        stderr,
        "boomdrive forge-token: the configuration names no [forge], the Boomdrive App's app_id \
         and key_file, and no control plane that holds the App\n"
    );
}

/// A configuration it cannot read: exit 2, with one line naming the
/// file.
#[test]
fn a_configuration_it_cannot_read_must_be_fixed() {
    let scratch = Scratch::new();
    let file = scratch.configure("accounts = [\n");

    let (code, stdout, stderr) = refusal(&run(
        &scratch,
        &["get"],
        &for_path("agentplot/flume"),
        Request::Unread,
    ));

    assert_eq!((code, stdout.as_str()), (Some(2), ""));
    assert!(
        stderr.starts_with(&format!("boomdrive forge-token: {}", file.display())),
        "{stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
}

/// A configuration naming the hosted control plane, keeping
/// `agentplot/flume` in the drive `home`.
fn hosted() -> String {
    format!(
        "{}\naccounts.own.control_plane = \"hosted\"\n[control_plane]\n\n[control_plane.hosted]\n\
         url = \"https://control.example\"\n\n[[control_plane.hosted.partitions]]\n\
         label = \"home\"\nrepositories = [\"agentplot/flume\"]\n",
        keeping(&["agentplot/flume"])
    )
}

/// `boomdrive forge-token <operation>` answered in-process on a cloud
/// host, its forge asking `tokens`, as the control plane's, with `request`
/// as its standard input, under the scratch host's configuration: what it
/// answered, and what it wrote on its standard output.
fn ask_a_cloud_host(
    scratch: &Scratch,
    tokens: &boomdrive_control::fake::Tokens,
    operation: Operation,
    request: &str,
) -> (Result<(), Refused>, String) {
    let config = boomdrive::config::read_layers(
        &scratch.config_file(),
        &scratch.local_file(),
        &scratch.home,
    )
    .expect("a configuration");
    let mut output = Vec::new();
    let answered = forge_token::answer(
        &config,
        operation,
        &mut request.as_bytes(),
        &mut output,
        &Forge::asking(Box::new(tokens.clone())),
    );
    (answered, String::from_utf8(output).expect("words"))
}

/// The control plane's token `secret` for `agentplot/flume`, ending at
/// 2026-11-18T13:00:00Z.
fn the_cloud_gives(tokens: &boomdrive_control::fake::Tokens, secret: &str) {
    tokens.set(
        "agentplot/flume",
        boomdrive_control::TokenAsked::Token(boomdrive_control::ForgeToken::new(
            secret,
            boomdrive_control::At::parse("2026-11-18T13:00:00Z")
                .expect("a time")
                .time(),
        )),
    );
}

/// The three lines a `get` gives for `secret`, ending at
/// 2026-11-18T13:00:00Z, 1795006800 in Unix seconds.
fn the_cloud_answer(secret: &str) -> String {
    format!("username=x-access-token\npassword={secret}\npassword_expiry_utc=1795006800\n")
}

/// A get on a cloud host: the three lines with the control plane's token
/// and its end in Unix seconds, nothing else, and an answer.
#[test]
fn a_get_on_a_cloud_host() {
    let scratch = Scratch::new();
    scratch.configure(&hosted());
    let tokens = boomdrive_control::fake::Tokens::new();
    the_cloud_gives(&tokens, "ghs_cloud");

    let (answered, output) = ask_a_cloud_host(
        &scratch,
        &tokens,
        Operation::Get,
        &for_path("agentplot/flume.git"),
    );

    assert_eq!(answered, Ok(()));
    assert_eq!(output, the_cloud_answer("ghs_cloud"));
    assert_eq!(
        boomdrive_control::At::parse("2026-11-18T13:00:00Z")
            .unwrap()
            .time()
            .unix_timestamp(),
        1_795_006_800
    );
    assert_eq!(tokens.asks("agentplot/flume"), 1);
}

/// Each get on a cloud host asks: two `get`s ask the control plane twice,
/// and each gives the token it was given.
#[test]
fn each_get_on_a_cloud_host_asks() {
    let scratch = Scratch::new();
    scratch.configure(&hosted());
    let tokens = boomdrive_control::fake::Tokens::new();

    the_cloud_gives(&tokens, "ghs_first");
    let (first, once) = ask_a_cloud_host(
        &scratch,
        &tokens,
        Operation::Get,
        &for_path("agentplot/flume"),
    );
    the_cloud_gives(&tokens, "ghs_second");
    let (second, again) = ask_a_cloud_host(
        &scratch,
        &tokens,
        Operation::Get,
        &for_path("agentplot/flume"),
    );

    assert_eq!((first, second), (Ok(()), Ok(())));
    assert_eq!(once, the_cloud_answer("ghs_first"));
    assert_eq!(again, the_cloud_answer("ghs_second"));
    assert_eq!(tokens.asks("agentplot/flume"), 2);
}

/// A repository no drive serves on a cloud host: refused naming
/// `someone/else`, and the control plane not asked.
#[test]
fn a_repository_no_drive_serves_on_a_cloud_host() {
    let scratch = Scratch::new();
    scratch.configure(&hosted());
    let tokens = boomdrive_control::fake::Tokens::new();

    let asked = ask_a_cloud_host(&scratch, &tokens, Operation::Get, &for_path("someone/else"));

    refused_with(
        asked,
        "someone/else is a repository of no drive this host serves",
    );
    assert_eq!(tokens.asks("someone/else"), 0);
}

/// An erase on a cloud host: nothing printed, an answer, and the control
/// plane not asked.
#[test]
fn an_erase_on_a_cloud_host() {
    let scratch = Scratch::new();
    scratch.configure(&hosted());
    let tokens = boomdrive_control::fake::Tokens::new();

    let (answered, output) = ask_a_cloud_host(
        &scratch,
        &tokens,
        Operation::Erase,
        "protocol=https\nhost=github.com\npath=agentplot/flume\nusername=x-access-token\n\
         password=ghs_n0t4r34lt0k3n\n",
    );

    assert_eq!((answered, output.as_str()), (Ok(()), ""));
    assert_eq!(tokens.asks("agentplot/flume"), 0);
}

/// The App not installed on a cloud host: refused, not the host's to fix,
/// saying to install the app on `agentplot/flume` and holding the control
/// plane's words.
#[test]
fn the_app_not_installed_on_a_cloud_host() {
    let scratch = Scratch::new();
    scratch.configure(&hosted());
    let tokens = boomdrive_control::fake::Tokens::new();
    tokens.set(
        "agentplot/flume",
        boomdrive_control::TokenAsked::NotInstalled(
            "`home`: the installation on this host's account does not cover agentplot/flume"
                .to_string(),
        ),
    );

    let (answered, output) = ask_a_cloud_host(
        &scratch,
        &tokens,
        Operation::Get,
        &for_path("agentplot/flume"),
    );

    let refused = answered.expect_err("a refusal");
    assert_eq!(output, "");
    assert!(!refused.host_to_fix, "{refused:?}");
    assert!(
        refused.words.contains("agentplot/flume") && refused.words.contains("install the app"),
        "{}",
        refused.words
    );
    assert!(
        refused.words.contains(
            "`home`: the installation on this host's account does not cover agentplot/flume"
        ),
        "{}",
        refused.words
    );
}

/// A cloud host's refusal: refused, not the host's to fix, in one line
/// holding the control plane's words.
#[test]
fn a_cloud_hosts_refusal() {
    let scratch = Scratch::new();
    scratch.configure(&hosted());
    let tokens = boomdrive_control::fake::Tokens::new();
    tokens.set(
        "agentplot/flume",
        boomdrive_control::TokenAsked::Refused {
            words: "`home`: the control plane refused agentplot/flume's token: the drive's \
                    account is closed"
                .to_string(),
            host_to_fix: false,
        },
    );

    let (answered, output) = ask_a_cloud_host(
        &scratch,
        &tokens,
        Operation::Get,
        &for_path("agentplot/flume"),
    );

    let refused = answered.expect_err("a refusal");
    assert_eq!(output, "");
    assert!(!refused.host_to_fix, "{refused:?}");
    assert!(
        refused.words.contains("the drive's account is closed"),
        "{}",
        refused.words
    );
    assert!(!refused.words.contains('\n'), "one line: {}", refused.words);
}

/// Nothing is left behind on a cloud host: a `get` given the control
/// plane's token, then a `get` the control plane refuses, leave the
/// scratch host's data and configuration directories as they were, and no
/// refusal holds the token.
#[test]
fn nothing_is_left_behind_on_a_cloud_host() {
    let scratch = Scratch::new();
    scratch.configure(&hosted());
    let tokens = boomdrive_control::fake::Tokens::new();
    the_cloud_gives(&tokens, "ghs_n0t-l3ft");
    let config_dir = scratch.home.join(".config");
    let before = (files(&scratch.data()), files(&config_dir));

    let (answered, _) = ask_a_cloud_host(
        &scratch,
        &tokens,
        Operation::Get,
        &for_path("agentplot/flume"),
    );
    assert_eq!(answered, Ok(()));
    tokens.set(
        "agentplot/flume",
        boomdrive_control::TokenAsked::Refused {
            words: "the drive's account is closed".to_string(),
            host_to_fix: false,
        },
    );
    let (answered, output) = ask_a_cloud_host(
        &scratch,
        &tokens,
        Operation::Get,
        &for_path("agentplot/flume"),
    );

    let refused = answered.expect_err("a refusal");
    assert_eq!(output, "");
    assert!(!refused.words.contains("ghs_n0t-l3ft"), "{}", refused.words);
    assert_eq!((files(&scratch.data()), files(&config_dir)), before);
}

/// A cloud host with no partition's key, by the binary on the scratch
/// host, its stub `systemd-creds` first on its `PATH`, so no real store is
/// reached: the hosted control plane at a loopback port with nothing on
/// it, its partition `home` served `agentplot/flume` and no key of `home`
/// in the host's store, so it exits 2, with nothing on standard output and
/// one line naming the command that enrolls `home`, `--drive home` with
/// its repositories.
#[test]
fn a_cloud_host_with_no_partitions_key() {
    let scratch = Scratch::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let port = listener.local_addr().expect("its address").port();
    drop(listener);
    scratch.configure(&format!(
        "{}\naccounts.own.control_plane = \"hosted\"\n[control_plane]\n\n[control_plane.hosted]\n\
         url = \"http://127.0.0.1:{port}/boomdrive\"\n\n[[control_plane.hosted.partitions]]\n\
         label = \"home\"\nrepositories = [\"agentplot/flume\"]\n",
        keeping(&["agentplot/flume"])
    ));
    let creds = fakes::CredsStub::new();
    let rest = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(
        std::iter::once(creds.dir.path().to_path_buf()).chain(std::env::split_paths(&rest)),
    )
    .expect("a PATH");
    let child = scratch
        .boomdrive()
        .args(["forge-token", "get"])
        .env("PATH", path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the runner run");
    let output = answer_to(child, &for_path("agentplot/flume"), Request::Read);

    let (code, stdout, stderr) = refusal(&output);
    assert_eq!((code, stdout.as_str()), (Some(2), ""), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.starts_with("boomdrive forge-token: "), "{stderr}");
    assert!(stderr.contains("--drive home --repository "), "{stderr}");
}

/// A repository no drive serves, refused by the binary, whose `--config`
/// names the file: exit 1, with one line naming the repository.
#[test]
fn the_binary_refuses_a_repository_no_drive_serves() {
    let scratch = Scratch::new();
    let file = scratch.root.join("elsewhere.toml");
    std::fs::write(&file, naming_the_app(&scratch)).expect("the configuration written");

    let (code, stdout, stderr) = refusal(&run(
        &scratch,
        &["--config", &file.to_string_lossy(), "get"],
        &for_path("someone/else.git"),
        Request::Read,
    ));

    assert_eq!(
        (code, stdout.as_str(), stderr.as_str()),
        (
            Some(1),
            "",
            "boomdrive forge-token: someone/else is a repository of no drive this host serves\n"
        )
    );
}

/// A token for a registered repository: the configuration names
/// `[forge]` and keeps no repository, `host.toml` registers
/// `agentplot/flume` to `drv-a`, and `get` for it, read as the command
/// reads the configuration, gives `username=x-access-token` and the token
/// minted for it.
#[test]
fn a_token_for_a_registered_repository() {
    let scratch = Scratch::new();
    Key::App.write(&scratch.home, 0o600);
    scratch.configure(&format!(
        "{}\n[forge]\napp_id = 1\nkey_file = \"~/.config/boomdrive/app.pem\"\n",
        keeping(&[])
    ));
    fakes::attach_registered(
        &scratch.home.join(".config/flume/accounts"),
        "acct-1",
        &[("drv-a", None)],
        &[("drv-a", &["agentplot/flume"])],
    );
    let github = GitHub::new();
    github.install("agentplot/flume", 7);
    let overlay = scratch.overlay();
    let (config, _) = forge_token::read(None, |name| {
        overlay
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    })
    .expect("the configuration");
    let mut output = Vec::new();

    let answered = forge_token::answer(
        &config,
        Operation::Get,
        &mut for_path("agentplot/flume.git").as_bytes(),
        &mut output,
        &forge(&github),
    );

    assert_eq!(answered, Ok(()));
    the_answer(
        &String::from_utf8(output).expect("words"),
        &github.tokens()[0],
    );
    assert_eq!(github.requests()[1].body, r#"{"repositories":["flume"]}"#);
}

/// A repository registered nowhere: `host.toml` registers
/// `agentplot/flume` to `drv-a`, and the binary refuses `get` for
/// `someone/else`, exit 1, naming it as a repository of no drive this host
/// serves.
#[test]
fn a_repository_registered_nowhere() {
    let scratch = Scratch::new();
    Key::App.write(&scratch.home, 0o600);
    scratch.configure(&format!(
        "{}\n[forge]\napp_id = 1\nkey_file = \"~/.config/boomdrive/app.pem\"\n",
        keeping(&[])
    ));
    fakes::attach_registered(
        &scratch.home.join(".config/flume/accounts"),
        "acct-1",
        &[("drv-a", None)],
        &[("drv-a", &["agentplot/flume"])],
    );

    let (code, stdout, stderr) = refusal(&run(
        &scratch,
        &["get"],
        &for_path("someone/else.git"),
        Request::Read,
    ));

    assert_eq!(
        (code, stdout.as_str(), stderr.as_str()),
        (
            Some(1),
            "",
            "boomdrive forge-token: someone/else is a repository of no drive this host serves\n"
        )
    );
}

/// The runner's own ask for `agentplot/flume`'s credential, the App `app`.
fn ask_for_flume(forge: &Forge, app: &ForgeApp) -> Asked {
    forge.credential(Some(app), &address("agentplot/flume"))
}

/// The token a credential gives.
fn token_of(asked: &Asked) -> String {
    match &asked.credential {
        Credential::Token(token) => token.clone(),
        other => panic!("no token: {other:?}"),
    }
}

/// A token kept across passes, asked of the forge: the token is given
/// again, and no App named gives the host's own helpers.
#[test]
fn a_token_is_given_again_until_five_minutes_before_its_end() {
    let scratch = Scratch::new();
    let github = GitHub::new();
    github.install("agentplot/flume", 7);
    let app = app(Key::App.write(&scratch.home, 0o600));
    let forge = forge(&github);

    let first = ask_for_flume(&forge, &app);
    let second = ask_for_flume(&forge, &app);

    assert_eq!(first.refused, None);
    assert_eq!(token_of(&first), github.tokens()[0]);
    assert_eq!(second, first);
    assert_eq!(github.tokens().len(), 1);
    assert_eq!(
        forge.credential(None, &address("agentplot/flume")),
        Asked {
            credential: Credential::Host,
            refused: None
        }
    );
    assert_eq!(github.tokens().len(), 1);
}

/// A token near its end, four minutes from it, is bought again at each
/// ask.
#[test]
fn a_token_near_its_end_is_bought_again() {
    let scratch = Scratch::new();
    let github = GitHub::new();
    github
        .install("agentplot/flume", 7)
        .lasting(Duration::from_secs(4 * 60));
    let app = app(Key::App.write(&scratch.home, 0o600));
    let forge = forge(&github);

    let first = token_of(&ask_for_flume(&forge, &app));
    let second = token_of(&ask_for_flume(&forge, &app));

    assert_eq!(github.tokens(), [first, second]);
}

/// A token dropped, as a failed fetch drops it, is bought again.
#[test]
fn a_dropped_token_is_bought_again() {
    let scratch = Scratch::new();
    let github = GitHub::new();
    github.install("agentplot/flume", 7);
    let app = app(Key::App.write(&scratch.home, 0o600));
    let forge = forge(&github);

    let first = token_of(&ask_for_flume(&forge, &app));
    forge.drop(&address("AgentPlot/Flume"));
    let second = token_of(&ask_for_flume(&forge, &app));

    assert_eq!(github.tokens(), [first, second]);
}

/// Another App drops every token: an ask under another App's key mints
/// afresh, signed by that key.
#[test]
fn another_app_drops_every_token() {
    let scratch = Scratch::new();
    let github = GitHub::new();
    github.install("agentplot/flume", 7);
    let first_app = app(Key::App.write(&scratch.home, 0o600));
    let other_app = app(Key::Other.write(&scratch.home, 0o600));
    let forge = forge(&github);

    let first = token_of(&ask_for_flume(&forge, &first_app));
    let second = token_of(&ask_for_flume(&forge, &other_app));

    assert_eq!(github.tokens(), [first, second]);
    let signers: Vec<_> = github
        .requests()
        .iter()
        .map(|request| request.signed_by)
        .collect();
    assert_eq!(
        signers,
        [
            Some(Key::App),
            Some(Key::App),
            Some(Key::Other),
            Some(Key::Other)
        ]
    );
}

/// The App's absence kept: where the App is not installed, a second ask
/// gives no credential and calls GitHub no more.
#[test]
fn the_apps_absence_is_kept() {
    let scratch = Scratch::new();
    let github = GitHub::new();
    let app = app(Key::App.write(&scratch.home, 0o600));
    let forge = forge(&github);

    let first = ask_for_flume(&forge, &app);
    let second = ask_for_flume(&forge, &app);

    let nothing = Asked {
        credential: Credential::Nothing,
        refused: None,
    };
    assert_eq!((first, second), (nothing.clone(), nothing));
    assert_eq!(github.calls(), ["GET /repos/agentplot/flume/installation"]);
}

/// A forge asking `tokens`, a control plane's that holds the App, as a
/// cloud host's runner makes it: it asks in place of minting, whatever
/// `[forge]` names.
fn asking(tokens: &boomdrive_control::fake::Tokens) -> Forge {
    Forge::asking(Box::new(tokens.clone()))
}

/// A token of `secret` the control plane gives, ending `lasting` from now.
fn given(secret: &str, lasting: Duration) -> boomdrive_control::TokenAsked {
    boomdrive_control::TokenAsked::Token(boomdrive_control::ForgeToken::new(
        secret,
        time::OffsetDateTime::now_utc() + lasting,
    ))
}

/// The runner's own ask for `agentplot/flume`'s credential on a cloud
/// host, which names no App.
fn ask_a_cloud_host_for_flume(forge: &Forge) -> Asked {
    forge.credential(None, &address("agentplot/flume"))
}

/// A cloud host's token kept across passes: the control plane's token,
/// ending in an hour, is given again, and the control plane is asked
/// once.
#[test]
fn a_cloud_hosts_token_is_kept_across_passes() {
    let tokens = boomdrive_control::fake::Tokens::new();
    tokens.set(
        "agentplot/flume",
        given("ghs_cloud", Duration::from_secs(60 * 60)),
    );
    let forge = asking(&tokens);

    let first = ask_a_cloud_host_for_flume(&forge);
    let second = ask_a_cloud_host_for_flume(&forge);

    assert_eq!(first.refused, None);
    assert_eq!(token_of(&first), "ghs_cloud");
    assert_eq!(second, first);
    assert_eq!(tokens.asks("agentplot/flume"), 1);
}

/// A cloud host's token near its end: the control plane's token ends in
/// four minutes, so it is asked each time.
#[test]
fn a_cloud_hosts_token_near_its_end_is_asked_again() {
    let tokens = boomdrive_control::fake::Tokens::new();
    tokens.set(
        "agentplot/flume",
        given("ghs_cloud", Duration::from_secs(4 * 60)),
    );
    let forge = asking(&tokens);

    let first = token_of(&ask_a_cloud_host_for_flume(&forge));
    let second = token_of(&ask_a_cloud_host_for_flume(&forge));

    assert_eq!(
        (first.as_str(), second.as_str()),
        ("ghs_cloud", "ghs_cloud")
    );
    assert_eq!(tokens.asks("agentplot/flume"), 2);
}

/// A cloud host's refusal kept not at all: the control plane refuses
/// `agentplot/flume`'s token, so each ask gives no credential with its
/// words, and the control plane is asked each time.
#[test]
fn a_cloud_hosts_refusal_is_kept_not_at_all() {
    let tokens = boomdrive_control::fake::Tokens::new();
    tokens.set(
        "agentplot/flume",
        boomdrive_control::TokenAsked::Refused {
            words: "the drive's account is closed".to_string(),
            host_to_fix: false,
        },
    );
    let forge = asking(&tokens);

    let first = ask_a_cloud_host_for_flume(&forge);
    let second = ask_a_cloud_host_for_flume(&forge);

    let refused = Asked {
        credential: Credential::Nothing,
        refused: Some("the drive's account is closed".to_string()),
    };
    assert_eq!((first, second), (refused.clone(), refused));
    assert_eq!(tokens.asks("agentplot/flume"), 2);
}

/// The control plane's word kept: the control plane says the App's
/// installation does not cover `agentplot/flume`, so each ask gives no
/// credential and no words, and the control plane is asked once.
#[test]
fn the_control_planes_word_that_the_app_is_not_installed_is_kept() {
    let tokens = boomdrive_control::fake::Tokens::new();
    tokens.set(
        "agentplot/flume",
        boomdrive_control::TokenAsked::NotInstalled(
            "`home`: the installation does not cover agentplot/flume".to_string(),
        ),
    );
    let forge = asking(&tokens);

    let first = ask_a_cloud_host_for_flume(&forge);
    let second = ask_a_cloud_host_for_flume(&forge);

    let nothing = Asked {
        credential: Credential::Nothing,
        refused: None,
    };
    assert_eq!((first, second), (nothing.clone(), nothing));
    assert_eq!(tokens.asks("agentplot/flume"), 1);
}

/// crew's repository and a cloud's side by side: the account `own` under
/// crew keeps `agentplot/flume` and the account `cloud` under the hosted
/// control plane keeps `example/app`. Each repository's token comes from
/// its own account's control plane. The hosted plane's forge tokens are
/// opened for `example/app` alone, so `example/app`'s token is asked of
/// it, and `agentplot/flume`'s is not: it is minted, and with no `[forge]`
/// named here, refused as the host's to fix, naming `[forge]`.
#[test]
fn crews_repository_and_a_clouds_side_by_side() {
    let text = "accounts.own.control_plane = \"crew\"\n\
                accounts.own.drives.home.repositories = [\"agentplot/flume\"]\n\
                accounts.cloud.control_plane = \"hosted\"\n\
                accounts.cloud.drives.garden.repositories = [\"example/app\"]\n\n\
                [control_plane.crew]\nhost = \"host-a\"\n\n\
                [[control_plane.crew.partitions]]\nlabel = \"home\"\n\
                state_repository = \"example/state\"\n\n\
                [control_plane.hosted]\nurl = \"https://control.example\"\n\n\
                [[control_plane.hosted.partitions]]\nlabel = \"cloud\"\n\
                repositories = [\"example/app\"]\n";
    let file = Path::new("/c/config.toml");
    let config = boomdrive::config::parse(text, file, Path::new("/h")).expect("a configuration");
    let (opened, asked) = boomdrive::planes::forge_tokens(&config, file, &{
        let run: std::sync::Arc<dyn weir_resident::children::Run> =
            std::sync::Arc::new(weir_resident::kit::Scripted::default());
        run
    })
    .expect("the hosted plane holds the App");
    assert!(opened.is_ok(), "{:?}", opened.err());
    let asked: Vec<String> = asked.iter().map(ToString::to_string).collect();
    assert_eq!(asked, ["example/app"]);

    let tokens = boomdrive_control::fake::Tokens::new();
    tokens.set(
        "example/app",
        boomdrive_control::TokenAsked::Token(boomdrive_control::ForgeToken::new(
            "ghs_cloud",
            boomdrive_control::At::parse("2026-11-18T13:00:00Z")
                .expect("a time")
                .time(),
        )),
    );
    let forge = Forge::asking_for(
        Box::new(tokens.clone()),
        vec![Address::parse("example/app").expect("an address")],
    );
    assert!(matches!(
        forge.fresh(None, &Address::parse("example/app").expect("an address")),
        Ok(Minted::Token(_))
    ));
    let minted = forge.fresh(
        None,
        &Address::parse("agentplot/flume").expect("an address"),
    );
    let refused = minted.expect_err("refused: no [forge] to mint from");
    assert!(refused.host_to_fix, "{}", refused.words);
    assert!(refused.words.contains("[forge]"), "{}", refused.words);
    assert_eq!(tokens.asks("example/app"), 1);
    assert_eq!(tokens.asks("agentplot/flume"), 0);
}
