//! `boomdrive setup` through the binary, over stand-in programs. Every
//! test runs on a `Scratch` home under neutral names
//! (no-private-text-or-real-host-name-in-the-repository), and no test
//! runs the host's `crew`, `gh`, `herdr`, `hostname`, `launchctl`,
//! `claude`, `pendingyou`, `flume` or `open`: each is a stand-in of
//! `common::stand`, first on the binary's `PATH`, which appends each
//! call's arguments to a calls file and answers what the test has put
//! beside it.
//! Nothing reaches the network. They run on macOS, where setup runs and
//! the gate runs.

#![cfg(target_os = "macos")]

mod common;

use common::stand::{refused, said, Stand, CREWS, FLUMES};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Every answer of the drive `home` of `own`, keeping `agentplot/flume`
/// and `agentplot/sluice`, its release history in a timber on this host,
/// with `--json`.
const EVERY: [&str; 13] = [
    "--account",
    "own",
    "--drive",
    "home",
    "--state-repository",
    "example/state",
    "--repository",
    "agentplot/flume",
    "--repository",
    "agentplot/sluice",
    "--releases",
    "self-hosted",
    "--json",
];

/// Every answer of [`EVERY`] but where the history is kept, then each of
/// `history`, then `--json`.
fn every_with<'a>(history: &[&'a str]) -> Vec<&'a str> {
    EVERY[..10]
        .iter()
        .chain(history)
        .chain(&["--json"])
        .copied()
        .collect()
}

/// The login's uid, as `id -u` gives it.
fn uid() -> String {
    let output = std::process::Command::new("id").arg("-u").output().unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// Asserts that no file setup writes is there, and no state repository
/// was made and no crew run.
fn nothing_written(stand: &Stand) {
    assert!(!stand.config().exists(), "the runner's file is there");
    assert!(!stand.plist().exists(), "the agent's plist is there");
    assert!(!stand.teams().exists(), "crew's file is there");
    assert!(
        !stand
            .calls("gh")
            .iter()
            .any(|call| call.starts_with("repo")),
        "{:?}",
        stand.calls("gh")
    );
    assert!(stand.calls("crew").is_empty(), "{:?}", stand.calls("crew"));
    assert!(stand.calls("launchctl").is_empty());
}

/// The text of a file past its first line.
fn past_first_line(text: &str) -> &str {
    text.split_once('\n').map_or("", |(_, rest)| rest)
}

/// The runner's file is Nix's: where it is a link into the store, setup
/// refuses, naming the file and `services.boomdrive.accounts`, and
/// changes and runs nothing.
#[test]
fn the_runners_file_is_nixs() {
    let stand = Stand::new();
    let target = stand.scratch.root.join("store-config.toml");
    std::fs::write(&target, "[accounts]\n").unwrap();
    std::fs::create_dir_all(stand.config().parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&target, stand.config()).unwrap();
    let reason = refused(&stand.setup(&EVERY), 1);
    let file = stand.config().display().to_string();
    for words in [file.as_str(), "`services.boomdrive.accounts`"] {
        assert!(reason.contains(words), "{reason}");
    }
    assert_eq!(std::fs::read_link(stand.config()).unwrap(), target);
    assert!(!stand.teams().exists());
    assert!(!stand.home().join("Library/LaunchAgents").exists());
    assert!(!stand.ran_any(), "a program was run");
}

/// crew missing: setup refuses, naming `crew` and the package that gives
/// it, and asks GitHub nothing and writes nothing.
#[test]
fn crew_missing() {
    let stand = Stand::new();
    stand.remove("crew");
    let reason = refused(&stand.setup(&EVERY), 2);
    for words in ["`crew`", "github:boomdrivedev/boomdrive#crew"] {
        assert!(reason.contains(words), "{reason}");
    }
    assert!(stand.calls("gh").is_empty(), "{:?}", stand.calls("gh"));
    nothing_written(&stand);
}

/// flume missing where the host is attached: setup refuses, naming
/// `flume` and the package that gives it, and asks GitHub nothing and
/// writes nothing.
#[test]
fn flume_missing_where_the_host_is_attached() {
    let stand = Stand::new();
    stand.remove("flume");
    let reason = refused(
        &stand.setup(&every_with(&["--releases", "cloud", "--code", "ABCD-1234"])),
        2,
    );
    for words in ["`flume`", "github:boomdrivedev/boomdrive#flume"] {
        assert!(reason.contains(words), "{reason}");
    }
    assert!(stand.calls("gh").is_empty(), "{:?}", stand.calls("gh"));
    assert!(stand.calls("open").is_empty(), "{:?}", stand.calls("open"));
    nothing_written(&stand);
}

/// GitHub not signed in: setup refuses, naming GitHub's sign-in and
/// `gh auth login`, and writes nothing.
#[test]
fn github_not_signed_in() {
    let stand = Stand::new();
    stand.answer(
        "gh",
        Some("auth-status"),
        "",
        "You are not logged into any GitHub hosts.\n",
        1,
    );
    let reason = refused(&stand.setup(&EVERY), 2);
    for words in ["GitHub's sign-in", "`gh auth login`"] {
        assert!(reason.contains(words), "{reason}");
    }
    assert_eq!(stand.calls("gh"), ["auth status --hostname github.com"]);
    nothing_written(&stand);
}

/// Both files there: where the runner's file and the file set aside both
/// stand, setup refuses, naming both, and changes neither.
#[test]
fn both_files_there() {
    let stand = Stand::new();
    let own = "fetch_interval = \"5m\"\n[accounts]\n";
    let before = "[accounts]\n";
    stand.scratch.configure(own);
    std::fs::write(stand.aside(), before).unwrap();
    let reason = refused(&stand.setup(&EVERY), 2);
    let (file, aside) = (
        stand.config().display().to_string(),
        stand.aside().display().to_string(),
    );
    for words in [file.as_str(), aside.as_str()] {
        assert!(reason.contains(words), "{reason}");
    }
    assert_eq!(std::fs::read_to_string(stand.config()).unwrap(), own);
    assert_eq!(std::fs::read_to_string(stand.aside()).unwrap(), before);
    assert!(stand.calls("gh").is_empty(), "{:?}", stand.calls("gh"));
    assert!(!stand.plist().exists());
    assert!(stand.calls("crew").is_empty());
}

/// Claude Code not signed in: setup goes on, and its answer names Claude
/// Code's sign-in as missing, with the command that signs in.
#[test]
fn claude_code_not_signed_in() {
    let stand = Stand::new();
    stand.answer("claude", None, "{\"loggedIn\":false}\n", "", 1);
    let answer = stand.set_up(&EVERY);
    assert_eq!(
        answer["missing"],
        json!([{"what": "Claude Code's sign-in", "fix": "claude auth login"}])
    );
    assert_eq!(stand.calls("claude"), ["auth status --json"]);
}

/// Pending You not installed: setup goes on, and its answer names Pending
/// You's sign-in as missing, with the command that installs it.
#[test]
fn pending_you_not_installed() {
    let stand = Stand::new();
    stand.remove("pendingyou");
    let answer = stand.set_up(&EVERY);
    assert_eq!(
        answer["missing"],
        json!([{"what": "Pending You's sign-in", "fix": "npx -y pendingyou@latest init"}])
    );
}

/// One drive under crew: the runner's file, past its first line, is the
/// file Nix's module renders for the same drive.
#[test]
fn one_drive_under_crew_is_the_modules_file() {
    let stand = Stand::new();
    stand.set_up(&EVERY);
    let written = std::fs::read_to_string(stand.config()).unwrap();
    let modules = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../nix/tests/files/setup.toml"),
    )
    .unwrap();
    assert_eq!(
        written.lines().next(),
        Some("# Written by boomdrive setup; a change goes through boomdrive setup.")
    );
    assert_eq!(past_first_line(&written), past_first_line(&modules));
}

/// A second drive of the same account is added beside the first, each
/// with its own partition and state repository.
#[test]
fn a_second_drive_keeps_the_first() {
    let stand = Stand::new();
    stand.set_up(&EVERY);
    stand.set_up(&[
        "--account",
        "own",
        "--drive",
        "work",
        "--state-repository",
        "example/work",
        "--repository",
        "example/app",
        "--releases",
        "self-hosted",
        "--json",
    ]);
    let file: toml::Table =
        toml::from_str(&std::fs::read_to_string(stand.config()).unwrap()).unwrap();
    let want: toml::Table = toml::from_str(
        "[accounts.own]\n\
         control_plane = \"crew\"\n\
         [accounts.own.drives.home]\n\
         repositories = [\"agentplot/flume\", \"agentplot/sluice\"]\n\
         [accounts.own.drives.work]\n\
         repositories = [\"example/app\"]\n\
         [control_plane.crew]\n\
         host = \"host-a\"\n\
         [[control_plane.crew.partitions]]\n\
         label = \"home\"\n\
         state_repository = \"example/state\"\n\
         [[control_plane.crew.partitions]]\n\
         label = \"work\"\n\
         state_repository = \"example/work\"\n",
    )
    .unwrap();
    assert_eq!(file, want);
}

/// Nothing changed: setup run again with the same answers leaves the
/// runner's file untouched and answers `unchanged`.
#[test]
fn nothing_changed_writes_nothing() {
    let stand = Stand::new();
    stand.set_up(&EVERY);
    let modified = std::fs::metadata(stand.config())
        .unwrap()
        .modified()
        .unwrap();
    let text = std::fs::read_to_string(stand.config()).unwrap();
    let answer = stand.set_up(&EVERY);
    assert_eq!(answer["config"]["outcome"], json!("unchanged"));
    assert_eq!(
        std::fs::metadata(stand.config())
            .unwrap()
            .modified()
            .unwrap(),
        modified
    );
    assert_eq!(std::fs::read_to_string(stand.config()).unwrap(), text);
}

/// A local layer beside the runner's file is left as it was.
#[test]
fn a_local_layer_beside_it_is_left() {
    let stand = Stand::new();
    let local = "[accounts.own.drives.home]\nrepositories = [\"example/app\"]\n";
    stand.scratch.configure_local(local);
    stand.set_up(&EVERY);
    assert_eq!(
        std::fs::read_to_string(stand.scratch.local_file()).unwrap(),
        local
    );
}

/// A person's own file, which setup did not write, is moved aside, and
/// the answer names where.
#[test]
fn a_persons_own_file_is_moved_aside() {
    let stand = Stand::new();
    let own = "fetch_interval = \"5m\"\n[accounts]\n";
    stand.scratch.configure(own);
    let answer = stand.set_up(&EVERY);
    assert_eq!(std::fs::read_to_string(stand.aside()).unwrap(), own);
    let written = std::fs::read_to_string(stand.config()).unwrap();
    assert!(
        written.starts_with("# Written by boomdrive setup;"),
        "{written}"
    );
    assert_eq!(
        answer["config"],
        json!({
            "file": stand.config().display().to_string(),
            "outcome": "written",
            "aside": stand.aside().display().to_string(),
        })
    );
}

/// crew's flags, through the binary: setup runs crew's `drive set` once,
/// with the drive, its roles and each repository's clone and view
/// folders, and with none of `--flume`, `--roles` or `--console`.
#[test]
fn crews_flags_through_setup() {
    let stand = Stand::new();
    stand.set_up(&EVERY);
    let home = stand.home().display().to_string();
    let mut want = format!(
        "drive set home --json --state example/state --blueprints agentplot/flume \
         --machine host-a --hosts host-a host-a darwin --session home --folder {home}/Code \
         --repos agentplot/flume --repos agentplot/sluice"
    );
    for role in ["design", "planner", "reviewer", "ops", "operator"] {
        want.push_str(&format!(" --accounts {role} own"));
    }
    for role in ["design", "planner", "reviewer", "ops", "operator"] {
        want.push_str(&format!(" --runs {role} standing"));
    }
    want.push_str(" --review 5 4");
    want.push_str(" --unit-kind change");
    for repository in ["agentplot/flume", "agentplot/sluice"] {
        want.push_str(&format!(
            " --repositories {repository} {home}/.local/share/boomdrive/repositories/{repository} \
             {home}/Code/{repository}"
        ));
    }
    assert_eq!(stand.calls("crew"), [want]);
    for flag in ["--flume", "--roles", "--console"] {
        assert!(!stand.calls("crew")[0].contains(flag));
    }
}

/// crew refuses: setup refuses with crew's words, and writes no runner's
/// file, loads no agent and links no plugin.
#[test]
fn crews_refusal_writes_no_runner_file() {
    let stand = Stand::new();
    stand.answer(
        "crew",
        None,
        "",
        "the teams file crew drive set would write is refused\n",
        1,
    );
    let reason = refused(&stand.setup(&EVERY), 1);
    assert!(
        reason.contains("the teams file crew drive set would write is refused"),
        "{reason}"
    );
    assert!(!stand.config().exists());
    assert!(!stand.plist().exists());
    assert!(stand.calls("launchctl").is_empty());
    assert!(stand.calls("herdr").is_empty());
}

/// Both plugins linked: setup links Flume's and sluice's herdr plugins,
/// herdr given no `HERDR_` variable.
#[test]
fn both_plugins_linked() {
    let stand = Stand::new();
    let answer = stand.set_up(&EVERY);
    let (flume, sluice) = (stand.plugin("flume"), stand.plugin("sluice"));
    assert_eq!(
        stand.calls("herdr"),
        [
            "plugin list --json".to_string(),
            format!("plugin link {}", flume.display()),
            format!("plugin link {}", sluice.display()),
        ]
    );
    assert_eq!(
        answer["plugins"],
        json!([
            {"plugin": "flume", "folder": flume.display().to_string(), "outcome": "linked"},
            {"plugin": "sluice", "folder": sluice.display().to_string(), "outcome": "linked"},
        ])
    );
    let seen = std::fs::read_to_string(stand.folder().join("herdr.env")).unwrap_or_default();
    assert_eq!(seen, "", "herdr was given {seen}");
    assert_eq!(answer["missing"], json!([]));
}

/// A plugin already linked is left, and a link herdr refuses is named
/// with its words.
#[test]
fn a_plugin_already_linked_is_left() {
    let stand = Stand::new();
    stand.listing(&[&stand.plugin("flume")]);
    stand.answer(
        "herdr",
        Some("plugin-link"),
        "",
        "plugin sluice needs herdr 0.9\n",
        1,
    );
    let answer = stand.set_up(&EVERY);
    let sluice = stand.plugin("sluice");
    assert_eq!(
        stand.calls("herdr"),
        [
            "plugin list --json".to_string(),
            format!("plugin link {}", sluice.display()),
        ]
    );
    assert_eq!(answer["plugins"][0]["outcome"], json!("there"));
    assert_eq!(answer["plugins"][1]["outcome"], json!("refused"));
    assert_eq!(
        answer["plugins"][1]["words"],
        json!("plugin sluice needs herdr 0.9")
    );
}

/// No plugin in the profile: setup links none, and its answer names the
/// set's herdr plugins as missing, with the command that adds them.
#[test]
fn no_plugin_in_the_profile() {
    let stand = Stand::new();
    std::fs::remove_dir_all(stand.home().join(".nix-profile")).unwrap();
    let answer = stand.set_up(&EVERY);
    assert!(
        !stand
            .calls("herdr")
            .iter()
            .any(|call| call.starts_with("plugin link")),
        "{:?}",
        stand.calls("herdr")
    );
    assert_eq!(answer["plugins"], json!([]));
    assert_eq!(
        answer["missing"],
        json!([{
            "what": "the set's herdr plugins",
            "fix": "nix profile add github:boomdrivedev/boomdrive#herdr-plugins"
        }])
    );
}

/// First loaded: setup writes and loads sluice's daemon's agent, then the
/// runner's.
#[test]
fn first_loaded() {
    let stand = Stand::new();
    let answer = stand.set_up(&EVERY);
    let uid = uid();
    assert_eq!(
        stand.calls("launchctl"),
        [
            format!("print gui/{uid}/io.github.agentplot.sluice"),
            format!("bootstrap gui/{uid} {}", stand.sluice_plist().display()),
            format!("print gui/{uid}/io.github.agentplot.boomdrive"),
            format!("bootstrap gui/{uid} {}", stand.plist().display()),
        ]
    );
    assert_eq!(
        answer["sluice_daemon"],
        json!({
            "file": stand.sluice_plist().display().to_string(),
            "plist": "written",
            "outcome": "loaded",
        })
    );
    assert_eq!(
        answer["service"],
        json!({
            "file": stand.plist().display().to_string(),
            "plist": "written",
            "outcome": "loaded",
        })
    );
    let plist = std::fs::read_to_string(stand.plist()).unwrap();
    assert!(plist.contains("<string>io.github.agentplot.boomdrive</string>"));
    let plist = std::fs::read_to_string(stand.sluice_plist()).unwrap();
    assert!(plist.contains("<string>io.github.agentplot.sluice</string>"));
    assert!(plist.contains("exec sluice daemon</string>"));
}

/// Loaded and unchanged: where both agents run, from the files setup
/// would write, setup rewrites neither file and loads neither agent.
#[test]
fn loaded_and_unchanged() {
    let stand = Stand::new();
    stand.set_up(&EVERY);
    let modified = |path: PathBuf| std::fs::metadata(path).unwrap().modified().unwrap();
    let (plist, sluice_plist) = (modified(stand.plist()), modified(stand.sluice_plist()));
    stand.loaded();
    stand.forget();
    let answer = stand.set_up(&EVERY);
    let uid = uid();
    assert_eq!(
        stand.calls("launchctl"),
        [
            format!("print gui/{uid}/io.github.agentplot.sluice"),
            format!("print gui/{uid}/io.github.agentplot.boomdrive"),
        ]
    );
    for agent in ["sluice_daemon", "service"] {
        assert_eq!(answer[agent]["plist"], json!("unchanged"), "{agent}");
        assert_eq!(answer[agent]["outcome"], json!("running"), "{agent}");
    }
    assert_eq!(modified(stand.plist()), plist);
    assert_eq!(modified(stand.sluice_plist()), sluice_plist);
}

/// Changed and loaded: a running agent whose file changed is booted out
/// and loaded again, and a `launchctl` refusal is carried with its words.
#[test]
fn a_changed_plist_is_booted_out_first() {
    let stand = Stand::new();
    std::fs::create_dir_all(stand.plist().parent().unwrap()).unwrap();
    std::fs::write(stand.plist(), "an older agent\n").unwrap();
    std::fs::write(
        stand.sluice_plist(),
        boomdrive::setup::sluice_agent(stand.home()),
    )
    .unwrap();
    stand.loaded();
    let answer = stand.set_up(&EVERY);
    let uid = uid();
    assert_eq!(
        stand.calls("launchctl"),
        [
            format!("print gui/{uid}/io.github.agentplot.sluice"),
            format!("print gui/{uid}/io.github.agentplot.boomdrive"),
            format!("bootout gui/{uid}/io.github.agentplot.boomdrive"),
            format!("bootstrap gui/{uid} {}", stand.plist().display()),
        ]
    );
    assert_eq!(answer["sluice_daemon"]["outcome"], json!("running"));
    assert_eq!(answer["service"]["outcome"], json!("reloaded"));

    let stand = Stand::new();
    stand.answer(
        "launchctl",
        Some("bootstrap-gui"),
        "",
        "Bootstrap failed: 5: Input/output error\n",
        5,
    );
    let reason = refused(&stand.setup(&EVERY), 1);
    assert!(reason.contains("Input/output error"), "{reason}");
}

/// The answer, and its words without `--json`, ending with the command
/// that starts crew's agents.
#[test]
fn the_answer() {
    let stand = Stand::new();
    let answer = stand.set_up(&EVERY);
    let crews: Value = serde_json::from_str(CREWS).unwrap();
    assert_eq!(
        answer,
        json!({
            "account": "own",
            "drive": "home",
            "repositories": ["agentplot/flume", "agentplot/sluice"],
            "releases": {
                "kept": "self_hosted_timber",
                "cloud": null,
                "outcome": "on_this_host",
                "attach": null,
            },
            "control_plane": {
                "state_repository": {"repository": "example/state", "outcome": "made"},
                "drive": crews,
                "start": "crew main up home",
            },
            "config": {
                "file": stand.config().display().to_string(),
                "outcome": "written",
                "aside": null,
            },
            "sluice_daemon": {
                "file": stand.sluice_plist().display().to_string(),
                "plist": "written",
                "outcome": "loaded",
            },
            "service": {
                "file": stand.plist().display().to_string(),
                "plist": "written",
                "outcome": "loaded",
            },
            "plugins": [
                {"plugin": "flume", "folder": stand.plugin("flume").display().to_string(), "outcome": "linked"},
                {"plugin": "sluice", "folder": stand.plugin("sluice").display().to_string(), "outcome": "linked"},
            ],
            "missing": [],
            "host": "Boomdrive Local",
            "accounts": [],
        })
    );

    let stand = Stand::new();
    let output = stand.setup(&EVERY[..EVERY.len() - 1]);
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    let words = String::from_utf8(output.stdout).unwrap();
    assert!(words.lines().count() > 3, "{words}");
    assert_eq!(words.lines().last(), Some("start: crew main up home"));
}

/// Run again: setup makes no state repository, links no plugin, loads no
/// agent and changes no file, and asks crew as it did the first time.
#[test]
fn run_again_changes_nothing() {
    let stand = Stand::new();
    stand.set_up(&EVERY);
    let first_crew = stand.calls("crew");
    let modified = |path: PathBuf| std::fs::metadata(path).unwrap().modified().unwrap();
    let (config, plist, sluice_plist) = (
        modified(stand.config()),
        modified(stand.plist()),
        modified(stand.sluice_plist()),
    );
    stand.answer("gh", Some("repo-view"), "{\"name\":\"state\"}\n", "", 0);
    stand.listing(&[&stand.plugin("flume"), &stand.plugin("sluice")]);
    stand.loaded();
    stand.forget();
    let answer = stand.set_up(&EVERY);
    assert_eq!(
        stand.calls("gh"),
        [
            "auth status --hostname github.com",
            "repo view example/state --json name"
        ]
    );
    assert_eq!(stand.calls("crew"), first_crew);
    assert_eq!(stand.calls("herdr"), ["plugin list --json"]);
    let uid = uid();
    assert_eq!(
        stand.calls("launchctl"),
        [
            format!("print gui/{uid}/io.github.agentplot.sluice"),
            format!("print gui/{uid}/io.github.agentplot.boomdrive"),
        ]
    );
    assert_eq!(modified(stand.config()), config);
    assert_eq!(modified(stand.plist()), plist);
    assert_eq!(modified(stand.sluice_plist()), sluice_plist);
    assert_eq!(
        answer["control_plane"]["state_repository"]["outcome"],
        json!("there")
    );
    assert_eq!(answer["config"]["outcome"], json!("unchanged"));
    assert_eq!(answer["sluice_daemon"]["outcome"], json!("running"));
    assert_eq!(answer["service"]["outcome"], json!("running"));
}

/// A refusal in JSON: an account name setup refuses is answered in JSON,
/// naming it, before any program runs.
#[test]
fn a_refusal_in_json() {
    let stand = Stand::new();
    let reason = refused(
        &stand.setup(&[
            "--json",
            "--account",
            "Own",
            "--drive",
            "home",
            "--state-repository",
            "example/state",
            "--repository",
            "agentplot/flume",
        ]),
        2,
    );
    assert!(reason.contains("Own"), "{reason}");
    assert!(!stand.ran_any());
}

/// Every answer given: setup asks nothing and says nothing on standard
/// error.
#[test]
fn every_answer_given_asks_nothing() {
    let stand = Stand::new();
    let output = stand.setup(&EVERY);
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["set_up"]["account"], json!("own"));
    assert_eq!(answer["set_up"]["drive"], json!("home"));
    assert_eq!(
        answer["set_up"]["repositories"],
        json!(["agentplot/flume", "agentplot/sluice"])
    );
}

/// A repository added is kept beside the others, in the runner's file and
/// in what crew is given.
#[test]
fn a_repository_added_is_kept_and_given_crew() {
    let stand = Stand::new();
    stand.set_up(&EVERY);
    stand.forget();
    let answer = stand.set_up(&["--add-repository", "agentplot/crew", "--json"]);
    assert_eq!(
        answer["repositories"],
        json!(["agentplot/flume", "agentplot/sluice", "agentplot/crew"])
    );
    let crew = stand.calls("crew");
    assert_eq!(crew.len(), 1);
    for repository in ["agentplot/flume", "agentplot/sluice", "agentplot/crew"] {
        assert!(
            crew[0].contains(&format!("--repos {repository} ")),
            "{}",
            crew[0]
        );
        assert!(
            crew[0].contains(&format!("--repositories {repository} ")),
            "{}",
            crew[0]
        );
    }
    assert!(crew[0].contains("--state example/state "), "{}", crew[0]);
    let file = std::fs::read_to_string(stand.config()).unwrap();
    assert!(
        file.contains(
            "repositories = [\"agentplot/flume\", \"agentplot/sluice\", \"agentplot/crew\"]"
        ),
        "{file}"
    );
}

/// A repository removed: crew and the runner's file keep the one left,
/// and the removed one's clone and view are left for the runner to let go
/// by its own rules.
#[test]
fn a_repository_removed_leaves_both() {
    let stand = Stand::new();
    stand.set_up(&EVERY);
    let clone = stand.scratch.container("agentplot/sluice");
    let view = stand.home().join("Code/agentplot/sluice");
    for folder in [&clone, &view] {
        std::fs::create_dir_all(folder).unwrap();
    }
    stand.forget();
    let answer = stand.set_up(&["--remove-repository", "agentplot/sluice", "--json"]);
    assert_eq!(answer["repositories"], json!(["agentplot/flume"]));
    let crew = stand.calls("crew");
    assert_eq!(crew.len(), 1);
    assert!(crew[0].contains("--repos agentplot/flume "), "{}", crew[0]);
    assert!(!crew[0].contains("agentplot/sluice"), "{}", crew[0]);
    let file = std::fs::read_to_string(stand.config()).unwrap();
    assert!(
        file.contains("[accounts.own.drives.home]\nrepositories = [\"agentplot/flume\"]\n"),
        "{file}"
    );
    assert!(clone.is_dir() && view.is_dir());
}

/// Attached to timber's cloud: flume's attach runs once, after GitHub's
/// sign-in is read and before any `gh repo` and any `crew`, and its
/// answer is carried as flume printed it.
#[test]
fn attached_to_timbers_cloud() {
    let stand = Stand::new();
    let answer = stand.set_up(&every_with(&["--releases", "cloud", "--code", "ABCD-1234"]));
    assert_eq!(
        stand.calls("flume"),
        ["host attach --cloud https://app.timber.dev ABCD-1234 --json"]
    );
    let order = stand.order();
    let at = |name: &str| {
        order
            .iter()
            .position(|call| call.starts_with(name))
            .unwrap_or_else(|| panic!("no {name} in {order:?}"))
    };
    assert!(at("gh auth status") < at("flume"), "{order:?}");
    assert!(at("flume") < at("gh repo"), "{order:?}");
    assert!(at("flume") < at("crew"), "{order:?}");
    let flumes: Value = serde_json::from_str(FLUMES).unwrap();
    assert_eq!(
        answer["releases"],
        json!({
            "kept": "timber_cloud",
            "cloud": "https://app.timber.dev",
            "outcome": "attached",
            "attach": flumes,
        })
    );
    assert!(stand.calls("open").is_empty(), "{:?}", stand.calls("open"));
}

/// One the person hosts: `--releases self-hosted --cloud <address>` attaches the
/// host to that address.
#[test]
fn one_the_person_hosts() {
    let stand = Stand::new();
    let answer = stand.set_up(&every_with(&[
        "--releases",
        "self-hosted",
        "--cloud",
        "https://timber.example.com",
        "--code",
        "ABCD-1234",
    ]));
    assert_eq!(
        stand.calls("flume"),
        ["host attach --cloud https://timber.example.com ABCD-1234 --json"]
    );
    assert_eq!(answer["releases"]["kept"], json!("self_hosted_timber"));
    assert_eq!(
        answer["releases"]["cloud"],
        json!("https://timber.example.com")
    );
    assert_eq!(answer["releases"]["outcome"], json!("attached"));
}

/// A lapsed code: flume's refusal refuses setup with flume's words, and
/// setup makes no repository, runs no crew, writes no runner file and
/// loads no agent.
#[test]
fn a_lapsed_code_refuses_setup() {
    let stand = Stand::new();
    stand.answer("flume", None, "", "the attach code has lapsed\n", 1);
    let reason = refused(
        &stand.setup(&every_with(&["--releases", "cloud", "--code", "ABCD-1234"])),
        1,
    );
    assert!(reason.contains("the attach code has lapsed"), "{reason}");
    assert!(!reason.contains("ABCD-1234"), "{reason}");
    assert_eq!(stand.calls("flume").len(), 1);
    nothing_written(&stand);
    assert!(!stand.sluice_plist().exists());
}

/// Already attached to timber's cloud: setup runs no flume and opens no
/// page, needing no code.
#[test]
fn already_attached_to_timbers_cloud() {
    let stand = Stand::new();
    stand.attached("acct_a", "https://app.timber.dev");
    let answer = stand.set_up(&every_with(&["--releases", "cloud"]));
    assert!(
        stand.calls("flume").is_empty(),
        "{:?}",
        stand.calls("flume")
    );
    assert!(stand.calls("open").is_empty(), "{:?}", stand.calls("open"));
    assert_eq!(answer["releases"]["outcome"], json!("was_attached"));
    assert_eq!(answer["releases"]["kept"], json!("timber_cloud"));
    assert_eq!(answer["releases"]["attach"], Value::Null);
}

/// Run again once attached: the second run, with the same code, runs no
/// flume, the code left unspent.
#[test]
fn run_again_once_attached() {
    let stand = Stand::new();
    let args = every_with(&["--releases", "cloud", "--code", "ABCD-1234"]);
    let first = stand.set_up(&args);
    assert_eq!(first["releases"]["outcome"], json!("attached"));
    stand.attached("acct_a", "https://app.timber.dev");
    stand.forget();
    let second = stand.set_up(&args);
    assert!(
        stand.calls("flume").is_empty(),
        "{:?}",
        stand.calls("flume")
    );
    assert_eq!(second["releases"]["outcome"], json!("was_attached"));
}

/// On this machine: `--releases self-hosted` alone runs no flume and opens no
/// page.
#[test]
fn on_this_machine() {
    let stand = Stand::new();
    let answer = stand.set_up(&EVERY);
    assert!(
        stand.calls("flume").is_empty(),
        "{:?}",
        stand.calls("flume")
    );
    assert!(stand.calls("open").is_empty(), "{:?}", stand.calls("open"));
    assert_eq!(
        answer["releases"],
        json!({"kept": "self_hosted_timber", "cloud": null, "outcome": "on_this_host", "attach": null})
    );
}

/// A repository added later keeps where its history is kept: with no
/// terminal and no `--releases`, setup asks nothing, runs no flume and
/// opens no page.
#[test]
fn a_repository_added_later_keeps_where_its_history_is_kept() {
    let stand = Stand::new();
    stand.set_up(&EVERY);
    stand.forget();
    let output = stand.setup(&["--add-repository", "agentplot/crew", "--json"]);
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        answer["set_up"]["releases"],
        json!({"outcome": "unchanged"})
    );
    assert!(
        stand.calls("flume").is_empty(),
        "{:?}",
        stand.calls("flume")
    );
    assert!(stand.calls("open").is_empty(), "{:?}", stand.calls("open"));
}

/// Boomdrive Local: a host that no attachment names is called Boomdrive
/// Local, in its answer and in its words, said before `start`.
#[test]
fn boomdrive_local() {
    let stand = Stand::new();
    let answer = stand.set_up(&EVERY);
    assert_eq!(answer["host"], json!("Boomdrive Local"));
    assert_eq!(answer["accounts"], json!([]));

    let stand = Stand::new();
    let output = stand.setup(&EVERY[..EVERY.len() - 1]);
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    let words = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = words.lines().collect();
    assert_eq!(
        lines[lines.len() - 2..],
        [
            "host: Boomdrive Local, attached to no account",
            "start: crew main up home"
        ],
        "{words}"
    );
}

/// An attached host: its answer names each attachment's account and
/// cloud, a line for each, and no Boomdrive Local.
#[test]
fn an_attached_host() {
    let stand = Stand::new();
    stand.attached("acct_a", "https://app.timber.dev");
    let answer = stand.set_up(&every_with(&["--releases", "cloud"]));
    assert_eq!(answer["host"], json!("attached"));
    assert_eq!(
        answer["accounts"],
        json!([{"account": "acct_a", "cloud": "https://app.timber.dev"}])
    );

    let output = stand.setup(&every_with(&["--releases", "cloud"])[..12]);
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    let words = String::from_utf8(output.stdout).unwrap();
    assert!(!words.contains("Boomdrive Local"), "{words}");
    assert!(
        words
            .lines()
            .any(|line| line == "host: attached to the account acct_a at https://app.timber.dev"),
        "{words}"
    );
}
