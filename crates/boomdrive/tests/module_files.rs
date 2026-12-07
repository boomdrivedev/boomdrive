//! The files the flake's modules render, so the runner reads each file:
//! each file under `nix/tests/files`, which `nix:test` holds byte for byte
//! to what the modules render of their settings, is read by the runner's
//! own reader against a scratch home, refusing no key, with the accounts,
//! drives, repositories, drives in the cloud, control plane and App its
//! settings named; each control plane's table is one its implementation
//! reads.

mod common;

use boomdrive::config::{self, Config, ForgeApp};
use boomdrive::planes;
use common::Scratch;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The folder of the rendered files.
fn files() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../nix/tests/files")
}

/// The rendered file `name`, read as the runner reads its file, with `~`
/// as the scratch home.
fn read(scratch: &Scratch, name: &str) -> Config {
    let file = files().join(name);
    config::read(&file, &scratch.home).unwrap_or_else(|refusal| panic!("{refusal}"))
}

/// The repositories `config` keeps, as written, in the order kept.
fn kept(config: &Config) -> Vec<String> {
    config.repositories().map(ToString::to_string).collect()
}

/// A drive's name with its repositories as written.
type Drive<'a> = (&'a str, Vec<String>);

/// Each account `config` names, with each of its drives and their
/// repositories as written.
fn accounts(config: &Config) -> Vec<(&str, Vec<Drive<'_>>)> {
    config
        .accounts
        .iter()
        .map(|account| {
            let drives = account
                .drives
                .iter()
                .map(|drive| {
                    let repositories = drive.repositories.iter().map(ToString::to_string);
                    (drive.name.as_str(), repositories.collect())
                })
                .collect();
            (account.name.as_str(), drives)
        })
        .collect()
}

#[test]
fn each_rendered_file_is_one_read_here() {
    let mut names: Vec<String> = std::fs::read_dir(files())
        .expect("nix/tests/files")
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "cloud.toml",
            "crew.toml",
            "empty.toml",
            "hosted.toml",
            "setup.toml"
        ]
    );
}

/// The runner reads the cloud id: the file of a drive with its cloud id
/// beside a drive with none reads, refusing no key, the drive `home`
/// naming `drv-a` and the drive `garden` naming none
/// (a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names).
#[test]
fn the_runner_reads_the_cloud_id() {
    let scratch = Scratch::new();
    let config = read(&scratch, "cloud.toml");
    assert_eq!(
        accounts(&config),
        [(
            "own",
            vec![
                ("garden", vec!["example/crew".to_string()]),
                ("home", vec!["agentplot/flume".to_string()]),
            ]
        )]
    );
    let cloud_ids: Vec<(&str, Option<&str>)> = config
        .drives()
        .map(|drive| (drive.name.as_str(), drive.cloud_id.as_deref()))
        .collect();
    assert_eq!(cloud_ids, [("garden", None), ("home", Some("drv-a"))]);
}

/// Only accounts: the runner's own defaults hold for every key the file
/// leaves out.
#[test]
fn the_empty_file_keeps_nothing_with_the_runners_defaults() {
    let scratch = Scratch::new();
    let config = read(&scratch, "empty.toml");
    assert!(config.accounts.is_empty());
    assert!(kept(&config).is_empty());
    assert_eq!(config.repository_root, scratch.home.join("Code"));
    assert_eq!(config.fetch_interval, Duration::from_secs(2 * 60));
    assert!(!config.code_workspaces);
    assert_eq!(config.control_plane, None);
    assert_eq!(config.forge, None);
}

/// A host under crew: its keys as its settings named them, and a table
/// crew's implementation opens.
#[test]
fn the_crew_file_opens_crews_implementation() {
    let scratch = Scratch::new();
    let file = files().join("crew.toml");
    let config = read(&scratch, "crew.toml");
    assert_eq!(
        accounts(&config),
        [(
            "own",
            vec![(
                "home",
                vec![
                    "agentplot/flume".to_string(),
                    "agentplot/sluice".to_string()
                ]
            )]
        )]
    );
    assert_eq!(kept(&config), ["agentplot/flume", "agentplot/sluice"]);
    assert_eq!(config.repository_root, scratch.home.join("Code"));
    assert_eq!(config.fetch_interval, Duration::from_secs(2 * 60));
    assert!(config.code_workspaces);
    let table = config.control_plane.expect("a control plane named");
    assert_eq!(table.implementations.len(), 1);
    assert_eq!(table.poll_interval, Duration::from_secs(60));
    assert_eq!(
        table.table("crew").unwrap()["host"].as_str(),
        Some("host-a")
    );
    let opened = planes::open(
        &table,
        &file,
        &scratch.data(),
        &|_| Box::new(|line| panic!("said {line:?} at its opening")),
        &|_| Box::new(|| panic!("woken at its opening")),
        &weir_bounded::Halt::default(),
    );
    assert!(opened.is_ok(), "{:?}", opened.err());
}

/// The file `boomdrive setup` writes for one account's drive: the account
/// `own`'s drive `home`, crew named as the control plane with no other key
/// of the runner's set, so the runner's own defaults hold, and a table
/// crew's implementation reads, naming the host and the drive's one
/// partition with its state repository.
#[test]
fn the_setup_file_keeps_one_drive_under_crew() {
    let scratch = Scratch::new();
    let file = files().join("setup.toml");
    let config = read(&scratch, "setup.toml");
    assert_eq!(
        accounts(&config),
        [(
            "own",
            vec![(
                "home",
                vec![
                    "agentplot/flume".to_string(),
                    "agentplot/sluice".to_string()
                ]
            )]
        )]
    );
    assert_eq!(config.repository_root, scratch.home.join("Code"));
    assert_eq!(config.fetch_interval, Duration::from_secs(2 * 60));
    assert!(!config.code_workspaces);
    let table = config.control_plane.expect("a control plane named");
    assert_eq!(table.implementations.len(), 1);
    assert_eq!(table.poll_interval, Duration::from_secs(60));
    let held = table.table("crew").expect("crew's table");
    let crew = planes::carried("crew").expect("crew's implementation");
    let read = (crew.read)(held, &file);
    assert!(read.is_ok(), "{:?}", read.err());
    let mut keys: Vec<&String> = held.keys().collect();
    keys.sort();
    assert_eq!(keys, ["host", "partitions"]);
    assert_eq!(held["host"].as_str(), Some("host-a"));
    let partitions = held["partitions"].as_array().expect("partitions");
    assert_eq!(partitions.len(), 1);
    let partition = partitions[0].as_table().expect("a partition");
    assert_eq!(partition.len(), 2);
    assert_eq!(partition["label"].as_str(), Some("home"));
    assert_eq!(
        partition["state_repository"].as_str(),
        Some("example/state")
    );
}

/// The App named: the App `1`, its key at `.config/boomdrive/app.pem`
/// under the home, whether or not a file stands there.
#[test]
fn the_crew_file_names_the_app() {
    let scratch = Scratch::new();
    let config = read(&scratch, "crew.toml");
    assert_eq!(
        config.forge,
        Some(ForgeApp {
            app_id: 1,
            key_file: scratch.home.join(".config/boomdrive/app.pem"),
        })
    );
    assert_eq!(read(&scratch, "hosted.toml").forge, None);
}

/// A host under a hosted control plane: a table the hosted
/// implementation reads, whose enrollment of a label it lacks is refused
/// naming its partitions, before any credential store is looked for or
/// any request made.
#[test]
fn the_hosted_file_names_its_partitions() {
    let scratch = Scratch::new();
    let file = files().join("hosted.toml");
    let config = read(&scratch, "hosted.toml");
    assert_eq!(
        accounts(&config),
        [
            (
                "home",
                vec![("garden", vec!["agentplot/flume".to_string()])]
            ),
            ("work", vec![]),
        ]
    );
    assert_eq!(kept(&config), ["agentplot/flume"]);
    let table = config.control_plane.expect("a control plane named");
    assert_eq!(table.implementations.len(), 1);
    assert_eq!(
        table.table("hosted").unwrap()["url"].as_str(),
        Some("https://control.example")
    );
    let refusal = planes::enroll(&table, &file, "garden", || Ok(String::new())).unwrap_err();
    assert_eq!(
        refusal.words,
        "[control_plane.hosted] names no partition `garden`: it names `home`, `work`"
    );
}
