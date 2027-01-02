//! The rules held over the tree. The runner reaches its control plane
//! through one interface: crew's crate is the one that names crew,
//! `planes.rs` the one file of the binary's that names it, and the crates
//! depend on each other as an interface and its implementations; the
//! hosted implementation's crate is the one that holds the runner's
//! protocol, only the binary's crate depends on it, and `planes.rs` is the
//! one file of the binary's sources that names it. Every crate is a moon
//! project of its own, its language declared, whose tasks
//! format, lint and test it, one task per check, its lint, Clippy, its type
//! check too, each taking the sources of every crate it builds
//! (each-part-is-a-moon-project, one-task-per-check). Every branch's gate
//! requires check-static, the tasks that read files and run none of the
//! product, each project's format, lint and type check, the one task that
//! checks the specs and the open changes, and `nix:set-lists`, which
//! evaluates the flake and builds nothing, among them; main's requires
//! check-unit and check-subcutaneous too, as the preset Prototype asks; and
//! beside them `site:archive`, which makes the site's file, and all
//! four tasks that make the files of the flake and of the pool's template, or
//! none of them, each run in the pool. No crate's source asks sluice for a branch. `no_listener.rs`, the test
//! that no crate opens a listening socket
//! (no-connection-comes-in-to-a-host), reads every crate's sources beside
//! these. No output but setup's question offers a product: of the crates'
//! sources and `install.sh`, only setup's names a product's app
//! (boomdrive-setup-asks-where-a-drives-release-history-is-kept).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The tree's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the tree's root")
}

/// The name of each directory under `crates/`, in name order.
fn crates() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root().join("crates"))
        .expect("crates/")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.is_dir())
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(!names.is_empty(), "no crate read");
    names
}

/// Each file under `dir`.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).expect("a directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.push(path);
        }
    }
    found
}

/// The crate `name`'s `Cargo.toml`.
fn manifest(name: &str) -> toml::Table {
    let file = root().join("crates").join(name).join("Cargo.toml");
    let text = std::fs::read_to_string(&file).expect("a Cargo.toml");
    toml::from_str(&text).expect("a Cargo.toml that reads")
}

/// The crates of this tree the crate `name` depends on by path, its
/// tests' among them, by their directory's name.
fn path_dependencies(name: &str) -> BTreeSet<String> {
    let manifest = manifest(name);
    ["dependencies", "dev-dependencies"]
        .iter()
        .filter_map(|table| manifest.get(*table)?.as_table())
        .flat_map(|table| table.values())
        .filter_map(|dependency| dependency.get("path")?.as_str())
        .map(|path| {
            Path::new(path)
                .file_name()
                .expect("a crate's directory")
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

/// The crates the crate `name` builds: itself, and each it depends on by
/// path, through those it depends on.
fn built(name: &str) -> BTreeSet<String> {
    let mut built = BTreeSet::from([name.to_string()]);
    let mut next = vec![name.to_string()];
    while let Some(crate_name) = next.pop() {
        for dependency in path_dependencies(&crate_name) {
            if built.insert(dependency.clone()) {
                next.push(dependency);
            }
        }
    }
    built
}

/// A task of a moon project, as its `moon.yml` writes it.
#[derive(Debug, Default)]
struct Task {
    command: String,
    inputs: Vec<String>,
    tags: Vec<String>,
    uncached: bool,
}

/// A moon project's `language` and tasks, read from its `moon.yml` as
/// this tree writes one: each task's `command` or `script` on one line,
/// its `inputs` and `tags` each a list on one line, and its `options` a
/// map on one line.
#[derive(Debug, Default)]
struct Project {
    language: Option<String>,
    tasks: BTreeMap<String, Task>,
}

/// A YAML scalar as written, its quotes left off.
fn unquoted(value: &str) -> String {
    value
        .trim()
        .trim_matches('\'')
        .trim_matches('"')
        .to_string()
}

/// A YAML list written on one line, `[a, 'b']`.
fn listed(value: &str) -> Vec<String> {
    let inner = value
        .trim()
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or_else(|| panic!("{value:?} is no list on one line"));
    inner
        .split(',')
        .map(unquoted)
        .filter(|item| !item.is_empty())
        .collect()
}

/// The moon project of the crate `name`.
fn project(name: &str) -> Project {
    project_at(&format!("crates/{name}"))
}

/// The moon project at `path`, as `.moon/workspace.yml` names its folder.
fn project_at(path: &str) -> Project {
    let file = root().join(path).join("moon.yml");
    let text = std::fs::read_to_string(&file).expect("a moon.yml");
    let mut project = Project::default();
    let mut in_tasks = false;
    let mut task: Option<String> = None;
    for line in text.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') {
            in_tasks = line == "tasks:";
            if let Some(language) = line.strip_prefix("language:") {
                project.language = Some(unquoted(language));
            }
            continue;
        }
        if !in_tasks {
            continue;
        }
        if let Some(named) = line
            .strip_prefix("  ")
            .filter(|rest| !rest.starts_with(' '))
            .and_then(|rest| rest.strip_suffix(':'))
        {
            task = Some(named.to_string());
            project.tasks.insert(named.to_string(), Task::default());
            continue;
        }
        let Some((key, value)) = line
            .strip_prefix("    ")
            .filter(|rest| !rest.starts_with(' '))
            .and_then(|rest| rest.split_once(':'))
        else {
            continue;
        };
        let task = task
            .as_ref()
            .and_then(|task| project.tasks.get_mut(task))
            .unwrap_or_else(|| panic!("{}: {line:?} is in no task", file.display()));
        match key {
            "command" | "script" => task.command = unquoted(value),
            "inputs" if !value.trim().is_empty() => task.inputs = listed(value),
            "tags" => task.tags = listed(value),
            "options" => task.uncached = value.contains("cache: false"),
            _ => {}
        }
    }
    project
}

/// Each project `.moon/workspace.yml` lists, by its name, with its path.
fn workspace_projects() -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(root().join(".moon/workspace.yml")).expect("the workspace");
    let mut projects = BTreeMap::new();
    let mut in_projects = false;
    for line in text.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') {
            in_projects = line == "projects:";
            continue;
        }
        if let Some((name, path)) = line.trim().split_once(':').filter(|_| in_projects) {
            projects.insert(name.to_string(), unquoted(path));
        }
    }
    projects
}

/// Only crew's crate names crew: no file of `crates/boomdrive/src` but
/// `planes.rs`, and none of `crates/boomdrive-control`, names
/// `boomdrive_crew`.
#[test]
fn only_crews_crate_names_crew() {
    let root = root();
    let planes = root.join("crates/boomdrive/src/planes.rs");
    let read: Vec<PathBuf> = files(&root.join("crates/boomdrive/src"))
        .into_iter()
        .filter(|file| *file != planes)
        .chain(files(&root.join("crates/boomdrive-control")))
        .collect();
    assert!(read.len() > 10, "{read:?}");
    for file in read {
        let text = std::fs::read_to_string(&file).expect("a file");
        for name in ["boomdrive_crew", "boomdrive-crew"] {
            assert!(!text.contains(name), "{} names {name}", file.display());
        }
    }
    let planes = std::fs::read_to_string(planes).expect("planes.rs");
    assert!(
        planes.contains("boomdrive_crew::open"),
        "planes.rs opens crew"
    );
    // A drive's setup under crew is crew's implementation's, reached
    // through planes.rs.
    assert!(
        planes.contains("boomdrive_crew::setup"),
        "planes.rs sets up crew's drive"
    );
}

/// Only setup names a product's app: of every file under `crates/*/src`
/// and `install.sh`, `crates/boomdrive/src/setup.rs` alone names
/// `app.timber.dev`, and none names `app.boomdrive.dev`, so no output but
/// setup's question and the address it opens offers a product
/// (boomdrive-setup-asks-where-a-drives-release-history-is-kept).
#[test]
fn only_setup_names_a_products_app() {
    let root = root();
    let setup = root.join("crates/boomdrive/src/setup.rs");
    let read: Vec<PathBuf> = crates()
        .iter()
        .map(|name| root.join("crates").join(name).join("src"))
        .filter(|src| src.is_dir())
        .flat_map(|src| files(&src))
        .chain([root.join("install.sh")])
        .collect();
    assert!(read.contains(&setup), "{read:?}");
    assert!(read.len() > 10, "{read:?}");
    let mut naming_timbers = Vec::new();
    for file in &read {
        let text = String::from_utf8_lossy(&std::fs::read(file).expect("a file")).into_owned();
        assert!(
            !text.contains("app.boomdrive.dev"),
            "{} names app.boomdrive.dev",
            file.display()
        );
        if text.contains("app.timber.dev") {
            naming_timbers.push(file.clone());
        }
    }
    assert_eq!(naming_timbers, [setup]);
}

/// The crates depend as an interface and its implementations:
/// `boomdrive-control` depends on no implementation; `boomdrive-crew` on
/// `boomdrive-control`, weir-branch and weir-capture; `boomdrive-hosted`
/// on `boomdrive-control` alone of the tree's crates; `boomdrive-versions`,
/// the reader of a release's `versions.json`, and `boomdrive-answers`, the
/// check that the set's tools read each other, on none of them; the
/// runner's library, `boomdrive`, on the interface and the implementations
/// it lists; and the program's own package, `boomdrive-program`, on
/// `boomdrive` alone. weir's crate `weir-bounded`, which runs a git call to a remote to the family's
/// limit, is the binary's crate's and crew's implementation's, and no
/// crate of the tree's own holds it
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds). weir's
/// crate `weir-resident`, which holds the child call, is each of the
/// three crates that start a process: the binary's, crew's
/// implementation's and the hosted implementation's
/// (the-runners-processes-go-through-weir-residents-child-call).
#[test]
fn the_crates_depend_as_decision_1_has_them() {
    let by_path: BTreeMap<String, BTreeSet<String>> = crates()
        .iter()
        .map(|name| (name.clone(), path_dependencies(name)))
        .collect();
    let set = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
    assert_eq!(
        by_path,
        BTreeMap::from([
            (
                "boomdrive".to_string(),
                set(&["boomdrive-control", "boomdrive-crew", "boomdrive-hosted"])
            ),
            ("boomdrive-answers".to_string(), set(&[])),
            ("boomdrive-control".to_string(), set(&[])),
            ("boomdrive-crew".to_string(), set(&["boomdrive-control"])),
            ("boomdrive-hosted".to_string(), set(&["boomdrive-control"])),
            ("boomdrive-program".to_string(), set(&["boomdrive"])),
            ("boomdrive-versions".to_string(), set(&[])),
        ])
    );
    let crew = manifest("boomdrive-crew");
    let dependencies = crew["dependencies"].as_table().expect("its dependencies");
    for name in [
        "boomdrive-control",
        "weir-branch",
        "weir-capture",
        "weir-bounded",
        "weir-resident",
    ] {
        assert!(
            dependencies.contains_key(name),
            "boomdrive-crew lacks {name}"
        );
    }
    let binary = manifest("boomdrive");
    let dependencies = binary["dependencies"].as_table().expect("its dependencies");
    for name in ["weir-bounded", "weir-resident"] {
        assert!(dependencies.contains_key(name), "boomdrive lacks {name}");
    }
    let hosted = manifest("boomdrive-hosted");
    let dependencies = hosted["dependencies"].as_table().expect("its dependencies");
    assert!(
        dependencies.contains_key("weir-resident"),
        "boomdrive-hosted lacks weir-resident"
    );
}

/// Only the hosted implementation's crate holds the protocol: no file of
/// `crates/boomdrive/src` but `planes.rs`, which opens it, and none of
/// `crates/boomdrive-control` or `crates/boomdrive-crew`, names it; no file
/// under `crates/` outside `crates/boomdrive-hosted` is a JSON Schema;
/// only the binary's crate depends on it, which depends on
/// `boomdrive-control` alone of the tree's crates.
#[test]
fn only_the_hosted_implementations_crate_holds_the_protocol() {
    let root = root();
    let hosted = root.join("crates/boomdrive-hosted");
    let planes = root.join("crates/boomdrive/src/planes.rs");
    let read: Vec<PathBuf> = files(&root.join("crates/boomdrive/src"))
        .into_iter()
        .filter(|file| *file != planes)
        .chain(files(&root.join("crates/boomdrive-control")))
        .chain(files(&root.join("crates/boomdrive-crew")))
        .collect();
    assert!(read.len() > 30, "{read:?}");
    for file in read {
        let text = String::from_utf8_lossy(&std::fs::read(&file).expect("a file")).into_owned();
        for named in ["boomdrive_hosted", "boomdrive-hosted"] {
            assert!(!text.contains(named), "{} names {named}", file.display());
        }
    }
    let listed: Vec<PathBuf> = files(&root.join("crates"))
        .into_iter()
        .filter(|file| !file.starts_with(&hosted))
        .collect();
    for file in listed {
        let name = file.file_name().unwrap().to_string_lossy();
        assert!(
            !name.ends_with(".schema.json"),
            "{} is a JSON Schema outside the hosted implementation's crate",
            file.display()
        );
    }
    let planes = std::fs::read_to_string(planes).expect("planes.rs");
    assert!(
        planes.contains("boomdrive_hosted::open"),
        "planes.rs opens the hosted implementation"
    );
    for name in crates() {
        let dependencies = path_dependencies(&name);
        match name.as_str() {
            "boomdrive-hosted" => assert_eq!(
                dependencies,
                BTreeSet::from(["boomdrive-control".to_string()])
            ),
            "boomdrive" => assert!(
                dependencies.contains("boomdrive-hosted"),
                "boomdrive does not depend on boomdrive-hosted"
            ),
            _ => assert!(
                !dependencies.contains("boomdrive-hosted"),
                "{name} depends on boomdrive-hosted"
            ),
        }
    }
}

/// Every crate is a crate of the cargo workspace, and a moon project of
/// its own in `.moon/workspace.yml`, its language declared as rust
/// (each-part-is-a-moon-project).
#[test]
fn every_crate_is_a_moon_project_of_its_own() {
    let projects = workspace_projects();
    let workspace: toml::Table =
        toml::from_str(&std::fs::read_to_string(root().join("Cargo.toml")).expect("Cargo.toml"))
            .expect("Cargo.toml reads");
    let members: Vec<&str> = workspace["workspace"]["members"]
        .as_array()
        .expect("the workspace's members")
        .iter()
        .filter_map(|member| member.as_str())
        .collect();
    for name in crates() {
        let path = format!("crates/{name}");
        assert!(members.contains(&path.as_str()), "{path} is no member");
        assert_eq!(
            projects.get(&name),
            Some(&path),
            "{name} is no project of .moon/workspace.yml: {projects:?}"
        );
        assert_eq!(project(&name).language.as_deref(), Some("rust"), "{name}");
    }
}

/// The layers that a test's task is tagged with, by what its tests touch
/// (logic-is-tested-as-units-and-few-tests-run-the-binary).
const TEST_LAYERS: [&str; 4] = [
    "check-unit",
    "check-subcutaneous",
    "check-contract",
    "check-e2e",
];

/// Whether `tag` names a layer, check-static or a test's.
fn is_layer(tag: &str) -> bool {
    tag == "check-static" || TEST_LAYERS.contains(&tag)
}

/// Each crate's tasks format, lint and test it, one task per check, each
/// one command, the first two in check-static alone and its test in the
/// layers of what its suite touches, and never in check-static. Clippy runs the compiler's type check, so the
/// lint is the type check too: it covers every target and every feature,
/// and no task runs `cargo check` (one-task-per-check). The tests run under
/// cargo-nextest (each-tools-tests-run-under-cargo-nextest).
#[test]
fn each_check_is_one_task() {
    let checks = [
        ("format", "cargo fmt --check -p"),
        ("lint", "cargo clippy -p"),
        ("test", "cargo nextest run -p"),
    ];
    for name in crates() {
        let project = project(&name);
        let package = manifest(&name)["package"]["name"]
            .as_str()
            .expect("a package's name")
            .to_string();
        for (check, command) in checks {
            let task = project
                .tasks
                .get(check)
                .unwrap_or_else(|| panic!("{name} has no task {check}"));
            let named = format!("{command} {package}");
            assert!(
                task.command == named || task.command.starts_with(&format!("{named} ")),
                "{name}:{check} runs {:?}",
                task.command
            );
            for joined in ["&&", "||", ";", "|"] {
                assert!(
                    !task.command.contains(joined),
                    "{name}:{check} runs more than one command"
                );
            }
            if check == "test" {
                assert!(
                    !task.tags.is_empty()
                        && task
                            .tags
                            .iter()
                            .all(|tag| TEST_LAYERS.contains(&tag.as_str())),
                    "{name}:{check} is tagged {:?}",
                    task.tags
                );
            } else {
                assert_eq!(task.tags, ["check-static"], "{name}:{check}");
            }
        }
        assert_eq!(
            project.tasks["lint"].command,
            format!("cargo clippy -p {package} --all-targets --all-features -- -D warnings"),
            "{name}:lint is the crate's type check, over every target and feature"
        );
        for (check, task) in &project.tasks {
            assert!(
                !task.command.contains("cargo check"),
                "{name}:{check} compiles again what {name}:lint type-checks"
            );
        }
    }
}

/// Each task in a layer, check-static or a test's, takes as inputs the
/// sources of every crate it builds: its own, and each it depends on by
/// path.
#[test]
fn each_task_takes_the_sources_of_every_crate_it_builds() {
    for name in crates() {
        let built = built(&name);
        for (check, task) in project(&name).tasks {
            if !task.tags.iter().any(|tag| is_layer(tag)) {
                continue;
            }
            assert!(!task.inputs.is_empty(), "{name}:{check} reads no inputs");
            for crate_name in &built {
                let sources = format!("/crates/{crate_name}/**/*");
                assert!(
                    task.inputs.contains(&sources),
                    "{name}:{check} builds {crate_name} and does not take {sources}"
                );
            }
        }
    }
}

/// The tasks that make a version's files, the flake's, those of the pool's
/// template on AWS CodeBuild and the site's. A branch requires them together or
/// not at all.
const FILES: [&str; 5] = [
    "root:release-install",
    "nix:release-versions",
    "aws-codebuild:release-pool",
    "aws-codebuild:release-run-machine",
    "site:archive",
];

/// The layers that `branch` requires, as the preset Prototype asks:
/// check-static, and on main check-unit and check-subcutaneous too.
fn layers(branch: &str) -> &'static [&'static str] {
    if branch == "main" {
        &["#check-static", "#check-unit", "#check-subcutaneous"]
    } else {
        &["#check-static"]
    }
}

/// What each branch of `policy` requires otherwise than it should, each line
/// naming the branch: the branch's `layers`, then every task of `FILES` or
/// none, the same on each branch, and nothing else.
fn wrongly_required(policy: &toml::Table) -> Vec<String> {
    let branches = policy["branches"].as_table().expect("a table of branches");
    let required: BTreeMap<&str, Vec<&str>> = branches
        .iter()
        .map(|(branch, rules)| {
            let checks = rules["require"]
                .as_array()
                .unwrap_or_else(|| panic!("{branch} requires no list"))
                .iter()
                .map(|check| check.as_str().expect("a check's name"))
                .collect();
            (branch.as_str(), checks)
        })
        .collect();
    let mut wrong: Vec<String> = required
        .iter()
        .filter(|(branch, checks)| {
            let layers = layers(branch);
            let with_files: Vec<&str> = layers.iter().chain(&FILES).copied().collect();
            **checks != layers && **checks != with_files
        })
        .map(|(branch, checks)| format!("{branch} requires {checks:?}"))
        .collect();
    let files = |branch: &str| -> Vec<&str> {
        required[branch]
            .iter()
            .filter(|check| !layers(branch).contains(check))
            .copied()
            .collect()
    };
    for branch in required.keys() {
        if files(branch) != files("main") {
            wrong.push(format!("{branch} requires other files' tasks than main"));
        }
    }
    wrong
}

/// A bolt's gate requires check-static, and main's check-static, check-unit
/// and check-subcutaneous, as the preset Prototype asks (`layers`), and
/// beside them each requires all five tasks of `FILES` or none, the same on
/// each (`wrongly_required`). A branch that requires none makes no version
/// (a-preset-is-a-policy-that-a-repository-extends;
/// each-gate-requires-the-layers-that-the-changes-risk-tier-asks-for;
/// a-version-holds-every-file-built-for-its-own-merge). A policy whose
/// branches require one file's task alone fails, naming each. The policy names
/// one pool, `forge`, sluice's Actions pool on GitHub, whose one runner is
/// `linux-x64` and whose setup is `nix` and then `proto`, since
/// `versions.json` reads versions from the flake that no pin of
/// `.prototools` gives
/// (a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names). Its
/// `[place]` puts the five file tasks in the pool alone, whose job pushes
/// their files to timber's store, and every other check on the hosts alone
/// (a-policy-lists-where-a-check-may-run). Each branch trusts deneb's
/// `sessions` and `forge`, its checks are of `macos-arm64`, deneb's one
/// system, and its `systems_for` puts the five file tasks alone on
/// `linux-x64` (sluice-runs-in-a-workflow-by-its-own-action).
#[test]
fn every_branch_requires_the_layers_the_flakes_lists_and_a_versions_files() {
    let text =
        std::fs::read_to_string(root().join(".config/sluice.toml")).expect("sluice's policy");
    let policy: toml::Table = toml::from_str(&text).expect("a policy that reads");
    let place: toml::Table = toml::from_str(
        r##"
        "#check-static" = ["hosts"]
        "#check-unit" = ["hosts"]
        "#check-subcutaneous" = ["hosts"]
        "root:release-install" = ["forge"]
        "nix:release-versions" = ["forge"]
        "aws-codebuild:release-pool" = ["forge"]
        "aws-codebuild:release-run-machine" = ["forge"]
        "site:archive" = ["forge"]
        "##,
    )
    .expect("a table that reads");
    assert_eq!(
        policy.get("place").and_then(|place| place.as_table()),
        Some(&place),
        "[place] puts the versions' five files in the pool, and every other check on the hosts"
    );
    let files: toml::Table = FILES
        .iter()
        .map(|task| (task.to_string(), toml::Value::from(vec!["linux-x64"])))
        .collect();
    let pools = policy["pools"].as_table().expect("a table of pools");
    assert_eq!(
        pools.keys().collect::<Vec<_>>(),
        ["forge"],
        "the policy's pools"
    );
    assert_eq!(
        pools["forge"]["github"]["workflow"].as_str(),
        Some(".github/workflows/sluice.yml"),
        "the pool forge's workflow"
    );
    assert_eq!(
        pools["forge"]["runners"]
            .as_table()
            .expect("the pool forge's runners")
            .keys()
            .collect::<Vec<_>>(),
        ["linux-x64"],
        "the pool forge's systems"
    );
    assert_eq!(
        pools["forge"]["setup"],
        toml::Value::from(vec!["nix", "proto"]),
        "the pool forge's setup"
    );
    let systems = |table: &toml::Value, owner: &str| -> Vec<String> {
        table["systems"]
            .as_array()
            .unwrap_or_else(|| panic!("{owner} names no systems"))
            .iter()
            .map(|system| system.as_str().expect("a system's name").to_string())
            .collect()
    };
    assert_eq!(
        systems(&policy["signers"]["sessions"], "the signer sessions"),
        ["macos-arm64"],
        "the signer sessions claims a system other than deneb's"
    );
    let branches = policy["branches"].as_table().expect("a table of branches");
    assert!(
        branches.contains_key("main") && branches.contains_key("bolt/*"),
        "{branches:?}"
    );
    for (branch, rules) in branches {
        let trust: Vec<&str> = rules["trust"]
            .as_array()
            .unwrap_or_else(|| panic!("{branch} trusts no list"))
            .iter()
            .map(|signer| signer.as_str().expect("a signer's name"))
            .collect();
        assert_eq!(trust, ["sessions", "forge"], "{branch}'s trust");
        assert_eq!(
            systems(rules, branch),
            ["macos-arm64"],
            "{branch}'s checks are of a system other than deneb's"
        );
        assert_eq!(
            rules.get("systems_for").and_then(|table| table.as_table()),
            Some(&files),
            "{branch} puts the versions' five files, and no other check, on linux-x64"
        );
    }
    assert_eq!(wrongly_required(&policy), Vec::<String>::new());
    // Off since 30 December 2026, until GitHub's jobs run the newer Sluice.
    // Then they come back here, all together, with the same lines of
    // .config/sluice.toml.
    // for (branch, rules) in branches {
    //     let required = rules["require"].as_array().expect("a list of checks");
    //     for file in FILES {
    //         assert!(
    //             required.iter().any(|check| check.as_str() == Some(file)),
    //             "{branch} does not require {file}"
    //         );
    //     }
    // }

    // Each branch of `branches` with `files` beside the layers.
    let requiring = |files: &[&str], branches: &[&str]| {
        let mut copy = policy.clone();
        for branch in branches {
            let checks = layers(branch)
                .iter()
                .chain(files)
                .copied()
                .collect::<Vec<_>>();
            copy["branches"][*branch]["require"] = toml::Value::from(checks);
        }
        wrongly_required(&copy)
    };
    let both = ["main", "bolt/*"];
    assert!(requiring(&FILES, &both).is_empty(), "every file's task");
    assert!(requiring(&[], &both).is_empty(), "no file's task");
    for file in FILES {
        let one = requiring(&[file], &both);
        for branch in both {
            assert!(
                one.iter().any(|line| line.starts_with(branch)),
                "{file} alone passes on {branch}: {one:?}"
            );
        }
    }
    // Whichever of the two the tree's policy holds, main now has the other.
    let is_on = policy["branches"]["main"]["require"]
        .as_array()
        .is_some_and(|checks| checks.iter().any(|check| check.as_str() == Some(FILES[0])));
    let other: &[&str] = if is_on { &[] } else { &FILES };
    assert!(
        !requiring(other, &["main"]).is_empty(),
        "main requires other files' tasks than a bolt, and it passes"
    );
}

/// The tasks tagged check-static read files and run none of the product:
/// each project's format, lint and type check, the family's example's among
/// them, and of the pool's template the two checkers of its files too, a
/// crate's lint being its type check too (one-task-per-check),
/// `root:commits`, which holds every commit since the newest release tag to
/// the convention (boomdrives-version-is-git-cliffs-from-its-conventional-commits),
/// `root:component`, `root:openspec`, `root:lint-structure`, which checks the
/// drawing of the structure, `nix:mac-sh`, `nix:set-lists`, which evaluates
/// the flake, and `site:build`, and no other. Each carries that tag alone,
/// but `root:openspec`, which keeps check-openspec beside it.
/// `boomdrive:count`, which runs `tests/parts.rs`, the count of a crew
/// part's passes (a-host-fetches-only-for-an-act-even-under-load), is in
/// check-subcutaneous alone, which main's gate requires, and
/// `boomdrive:test` runs every test of the crate, its own among them.
#[test]
fn the_static_checks_are_each_projects_format_lint_and_type_check() {
    let mut expected: BTreeSet<String> = [
        "root:lint-structure",
        "root:openspec",
        "root:component",
        "root:format",
        "root:licenses",
        "root:commits",
        "root:workflow",
        "nix:format",
        "nix:lint",
        "nix:typecheck",
        "nix:mac-sh",
        "nix:set-lists",
        "site:check",
        "site:build",
        "site:workflow",
        "site-address:format",
        "site-address:lint",
        "site-address:typecheck",
        "models:typecheck",
        "policies:format",
        "policies:lint",
        "policies:typecheck",
        "examples:format",
        "examples:lint",
        "examples:typecheck",
        "aws-codebuild:format",
        "aws-codebuild:lint",
        "aws-codebuild:typecheck",
        "aws-codebuild:templates",
        "aws-codebuild:security",
        "aws-codebuild:size",
        "aws-codebuild:workflow",
    ]
    .iter()
    .map(|task| task.to_string())
    .collect();
    for name in crates() {
        for check in ["format", "lint"] {
            expected.insert(format!("{name}:{check}"));
        }
    }
    let mut tagged = BTreeSet::new();
    for (name, path) in workspace_projects() {
        for (check, task) in project_at(&path).tasks {
            if task.tags.iter().any(|tag| tag == "check-static") {
                let named = format!("{name}:{check}");
                if named == "root:openspec" {
                    assert_eq!(task.tags, ["check-openspec", "check-static"], "{named}");
                } else {
                    assert_eq!(task.tags, ["check-static"], "{named}");
                }
                tagged.insert(named);
            }
        }
    }
    assert!(
        tagged.contains("nix:set-lists"),
        "nix:set-lists is not tagged check-static, by which every branch's gate requires it"
    );
    assert_eq!(tagged, expected);
    assert_eq!(
        project_at(".").tasks["lint-structure"].command,
        "check-structure"
    );
    let boomdrive = project("boomdrive");
    assert_eq!(boomdrive.tasks["count"].tags, ["check-subcutaneous"]);
    assert_eq!(
        boomdrive.tasks["count"].command,
        "cargo nextest run -p boomdrive --test parts"
    );
    assert_eq!(
        boomdrive.tasks["test"].command,
        "cargo nextest run -p boomdrive"
    );
}

/// `root:openspec` alone is tagged `check-openspec`, with `check-static`
/// beside it, and runs
/// plugin-openspec's program of that name over the specs and the open
/// changes (the-open-changes-check-is-one-plugins-check-that-sluice-runs,
/// the-specs-check-is-one-plugins-check-that-sluice-runs).
#[test]
fn one_task_checks_the_specs_and_the_open_changes() {
    let mut tagged = Vec::new();
    for (name, path) in workspace_projects() {
        for (check, task) in project_at(&path).tasks {
            if task.tags.iter().any(|tag| tag == "check-openspec") {
                tagged.push((format!("{name}:{check}"), task.command, task.tags));
            }
        }
    }
    assert_eq!(
        tagged,
        [(
            "root:openspec".to_string(),
            "check-openspec".to_string(),
            vec!["check-openspec".to_string(), "check-static".to_string()]
        )]
    );
}

/// The policy library is the moon project `policies`, at `policies`,
/// with one task for each check: `format`, `lint` and `typecheck` in
/// `check-static`, and `test` in `check-subcutaneous`, each
/// one command, and each naming the shell's pins among its inputs where it
/// is cached (the spec policy-library, "The library is a moon project of
/// its own"; each-part-is-a-moon-project; one-task-per-check).
#[test]
fn the_policy_library_is_a_moon_project_of_its_own() {
    assert_eq!(
        workspace_projects().get("policies").map(String::as_str),
        Some("policies"),
        "policies is no project of .moon/workspace.yml"
    );
    let project = project_at("policies");
    for (check, command, tags) in [
        ("format", "taplo fmt --check", &["check-static"][..]),
        (
            "lint",
            "sh policies/check-formats.sh",
            &["check-static"][..],
        ),
        (
            "typecheck",
            "sh policies/check-policies.sh",
            &["check-static"][..],
        ),
        (
            "test",
            "sh policies/test-policies.sh",
            &["check-subcutaneous"][..],
        ),
    ] {
        let task = project
            .tasks
            .get(check)
            .unwrap_or_else(|| panic!("policies has no task {check}"));
        assert!(
            task.command == command || task.command.starts_with(&format!("{command} ")),
            "policies:{check} runs {:?}",
            task.command
        );
        for joined in ["&&", "||", ";", "|"] {
            assert!(
                !task.command.contains(joined),
                "policies:{check} runs more than one command"
            );
        }
        assert_eq!(task.tags, tags, "policies:{check}");
        if !task.uncached {
            for pin in ["/devenv.nix", "/devenv.lock", "/.prototools"] {
                assert!(
                    task.inputs.iter().any(|input| input == pin),
                    "policies:{check} is cached and names no {pin}: {:?}",
                    task.inputs
                );
            }
        }
    }
    assert!(
        project.tasks["lint"].uncached,
        "policies:lint reads tags, so it never replays"
    );
}

/// The templates of a pool on AWS CodeBuild are the moon project
/// `aws-codebuild`, at `templates/aws-codebuild`, with one task for each
/// check: `format` and `lint` (Biome), `typecheck` (tsc), `templates`
/// (cfn-lint), `security` (cfn-nag), `size` (`size.ts`, each template's
/// bytes) and `workflow` (actionlint, the images' workflow) in
/// `check-static`, and `test` in `check-unit` and `check-subcutaneous`, each one command
/// naming the shell's pins among its inputs, and no other task tagged with a
/// layer: neither the two that copy a template to `dist/`, which each branch's
/// gate requires by name, nor one that runs the script for a real account, nor
/// `images` and `images-try`, which need a container daemon and are never
/// cached (the spec aws-codebuild-pool, "The
/// template is a moon project of its own"; each-part-is-a-moon-project;
/// one-task-per-check).
#[test]
fn the_aws_codebuild_template_is_a_moon_project_of_its_own() {
    assert_eq!(
        workspace_projects()
            .get("aws-codebuild")
            .map(String::as_str),
        Some("templates/aws-codebuild"),
        "aws-codebuild is no project of .moon/workspace.yml"
    );
    let project = project_at("templates/aws-codebuild");
    assert_eq!(project.language.as_deref(), Some("typescript"));
    let fixed = &["check-static"][..];
    let templates = &["pool.yaml", "run-machine.yaml"][..];
    let sources = &["*.ts", "test/**/*"][..];
    let checks = [
        ("format", "biome format .", sources, fixed),
        ("lint", "biome lint .", sources, fixed),
        ("typecheck", "bun run typecheck", sources, fixed),
        (
            "templates",
            "cfn-lint --non-zero-exit-code informational pool.yaml run-machine.yaml",
            templates,
            fixed,
        ),
        (
            "security",
            "cfn_nag --fail-on-warnings --output-format txt pool.yaml run-machine.yaml",
            templates,
            fixed,
        ),
        ("size", "bun size.ts", &["size.ts", "*.yaml"][..], fixed),
        (
            "workflow",
            "actionlint ../../.github/workflows/pool-images.yml",
            &["/.github/workflows/pool-images.yml"][..],
            fixed,
        ),
        (
            "test",
            "bun run test",
            &[
                "*.ts",
                "*.yaml",
                "images/**/*",
                "test/**/*",
                "/.github/workflows/pool-images.yml",
                "/.github/workflows/cache.yml",
            ][..],
            &["check-unit", "check-subcutaneous"][..],
        ),
    ];
    for (check, command, reads, tags) in checks {
        let task = project
            .tasks
            .get(check)
            .unwrap_or_else(|| panic!("aws-codebuild has no task {check}"));
        assert_eq!(task.command, command, "aws-codebuild:{check}");
        assert_eq!(task.tags, tags, "aws-codebuild:{check}");
        let pins = ["/devenv.nix", "/devenv.lock", "/.prototools"];
        for input in reads.iter().chain(&pins) {
            assert!(
                task.inputs.iter().any(|named| named == input),
                "aws-codebuild:{check} names no {input}: {:?}",
                task.inputs
            );
        }
    }
    for (name, command) in [
        ("images", "bun images.ts"),
        ("images-try", "bun test/images-try.ts"),
    ] {
        let task = project
            .tasks
            .get(name)
            .unwrap_or_else(|| panic!("aws-codebuild has no task {name}"));
        assert_eq!(task.command, command, "aws-codebuild:{name}");
        assert!(task.tags.is_empty(), "aws-codebuild:{name} is in a layer");
        assert!(task.uncached, "aws-codebuild:{name} is cached");
    }
    for (name, task) in &project.tasks {
        assert!(
            !task.command.contains("prove"),
            "aws-codebuild:{name} runs the script for a real account"
        );
        assert!(
            task.tags.is_empty() || checks.iter().any(|(check, ..)| check == name),
            "aws-codebuild:{name} is tagged {:?}",
            task.tags
        );
    }
}

/// The family's example is the moon project `examples`, at `examples`,
/// with one task for each check: `format` (shfmt), `lint` (shellcheck) and
/// `typecheck` (macOS's /bin/sh, by `examples/mac-sh.sh`) over the script
/// and its test, in `check-static`, and `test`, which
/// runs the script on stubs that sign nothing, in `check-e2e`, each
/// one command naming the shell's pins among its inputs, and no other task
/// tagged with a layer (the spec family-example, "The example is a moon
/// project of its own"; each-part-is-a-moon-project; one-task-per-check).
#[test]
fn the_example_is_a_moon_project_of_its_own() {
    assert_eq!(
        workspace_projects().get("examples").map(String::as_str),
        Some("examples"),
        "examples is no project of .moon/workspace.yml"
    );
    let project = project_at("examples");
    assert_eq!(project.language.as_deref(), Some("bash"));
    let both = [
        "examples/claim-to-main.sh",
        "examples/check-claim-to-main.sh",
    ];
    let checks = [
        ("format", "shfmt -d -i 2", &both[..], &["check-static"][..]),
        (
            "lint",
            "shellcheck --shell=sh",
            &both[..],
            &["check-static"][..],
        ),
        (
            "typecheck",
            "sh examples/mac-sh.sh",
            &[][..],
            &["check-static"][..],
        ),
        (
            "test",
            "sh examples/check-claim-to-main.sh",
            &[][..],
            &["check-e2e"][..],
        ),
    ];
    for (check, command, reads, tags) in checks {
        let task = project
            .tasks
            .get(check)
            .unwrap_or_else(|| panic!("examples has no task {check}"));
        assert!(
            task.command == command || task.command.starts_with(&format!("{command} ")),
            "examples:{check} runs {:?}",
            task.command
        );
        for script in reads {
            assert!(
                task.command.split(' ').any(|word| word == *script),
                "examples:{check} does not read {script}: {:?}",
                task.command
            );
        }
        for joined in ["&&", "||", ";", "|"] {
            assert!(
                !task.command.contains(joined),
                "examples:{check} runs more than one command"
            );
        }
        assert_eq!(task.tags, tags, "examples:{check}");
        assert!(!task.uncached, "examples:{check} sets cache: false");
        for pin in ["/devenv.nix", "/devenv.lock"] {
            assert!(
                task.inputs.iter().any(|input| input == pin),
                "examples:{check} is cached and names no {pin}: {:?}",
                task.inputs
            );
        }
    }
    let typecheck = std::fs::read_to_string(root().join("examples/mac-sh.sh")).expect("a reader");
    for script in both {
        assert!(
            typecheck.contains(script),
            "examples:typecheck does not have macOS's /bin/sh read {script}"
        );
    }
    assert!(typecheck.contains("\"$BOOMDRIVE_MAC_SH\" --posix -n"));
    let layered: Vec<&String> = project
        .tasks
        .iter()
        .filter(|(check, task)| {
            !checks.iter().any(|(named, ..)| named == check)
                && task.tags.iter().any(|tag| is_layer(tag))
        })
        .map(|(check, _)| check)
        .collect();
    assert!(
        layered.is_empty(),
        "examples tags other tasks with a layer: {layered:?}"
    );
}

/// No `.rs` file under any crate's `src` holds the argument list of
/// `sluice branch create` or `sluice branch delete`, so no crate asks
/// sluice for a branch: a branch is made, moved or removed only through
/// Flume's acts on a place
/// (the-cloud-moves-branches-only-through-flumes-acts-on-a-place).
#[test]
fn no_crate_asks_sluice_for_a_branch() {
    let root = root();
    let read: Vec<PathBuf> = crates()
        .iter()
        .flat_map(|name| files(&root.join("crates").join(name).join("src")))
        .filter(|file| file.extension().is_some_and(|extension| extension == "rs"))
        .collect();
    assert!(read.len() > 20, "{read:?}");
    let asking: Vec<String> = read
        .iter()
        .filter(|file| {
            let text = std::fs::read_to_string(file).expect("a file");
            ["create", "delete"]
                .iter()
                .any(|verb| text.contains(&format!("\"branch\", \"{verb}\"")))
        })
        .map(|file| file.display().to_string())
        .collect();
    assert!(
        asking.is_empty(),
        "these ask sluice for a branch (core.52): {asking:?}"
    );
}

/// No `.rs` file under any crate's `src` but
/// `crates/boomdrive/src/setup.rs`, which links the set's herdr plugins,
/// holds `HERDR_` or a string literal that begins with a multiplexer's
/// name, so no code of the runner's names a multiplexer or runs one's
/// command line: the runner reaches an agent's terminal only through
/// Flume.
#[test]
fn no_crate_names_a_multiplexer() {
    let root = root();
    let allowed = root.join("crates/boomdrive/src/setup.rs");
    let read: Vec<PathBuf> = crates()
        .iter()
        .flat_map(|name| files(&root.join("crates").join(name).join("src")))
        .filter(|file| file.extension().is_some_and(|extension| extension == "rs"))
        .filter(|file| *file != allowed)
        .collect();
    assert!(read.len() > 20, "{read:?}");
    let naming: Vec<String> = read
        .iter()
        .filter(|file| {
            let text = std::fs::read_to_string(file).expect("a file");
            text.contains("HERDR_")
                || ["herdr", "tmux", "zellij", "rex"]
                    .iter()
                    .any(|multiplexer| text.contains(&format!("\"{multiplexer}")))
        })
        .map(|file| file.display().to_string())
        .collect();
    assert!(
        naming.is_empty(),
        "these name a multiplexer (core.29): {naming:?}"
    );
}

/// Only the program's own package holds its tree id, by weir's one call
/// (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree,
/// a-rule-two-tools-apply-has-one-owner): `crates/boomdrive-program` alone
/// has a build script, `weir_git_tree::stamp` and nothing else; no file of
/// another crate's `src` names a variable that it gives; and
/// `weir-git-tree` is a build dependency of that crate alone, at a revision
/// of weir's of its own, beside the one revision of every other crate of
/// weir's.
#[test]
fn only_the_programs_package_holds_its_tree_id() {
    let holder = "boomdrive-program";
    let text = |path: &Path| std::fs::read_to_string(path).expect("a file of the tree");
    for name in crates() {
        let folder = root().join("crates").join(&name);
        let manifest = manifest(&name);
        let scripted =
            folder.join("build.rs").exists() || manifest["package"].get("build").is_some();
        assert_eq!(scripted, name == holder, "{name}'s build script");
        for table in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let named = manifest
                .get(table)
                .and_then(|table| table.get("weir-git-tree"))
                .is_some();
            assert_eq!(
                named,
                name == holder && table == "build-dependencies",
                "weir-git-tree in {name}'s {table}"
            );
        }
        if name == holder {
            continue;
        }
        for file in files(&folder.join("src")) {
            let read = String::from_utf8_lossy(&std::fs::read(&file).expect("a file")).into_owned();
            for variable in ["BOOMDRIVE_TREE", "BOOMDRIVE_BUILD"] {
                assert!(
                    !read.contains(variable),
                    "{} names {variable}",
                    file.display()
                );
            }
        }
    }

    let script: String = text(&root().join("crates").join(holder).join("build.rs"))
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(str::split_whitespace)
        .collect();
    assert_eq!(
        script,
        "fnmain(){weir_git_tree::stamp(\"BOOMDRIVE\",&[\"crates\",\"Cargo.toml\",\
         \"Cargo.lock\",\"rust-toolchain.toml\",\".prototools\",],);}"
    );

    let table = |file: &str| -> toml::Table {
        toml::from_str(&text(&root().join(file))).expect("a TOML file that reads")
    };
    let (workspace, lock) = (table("Cargo.toml"), table("Cargo.lock"));
    let mut named = BTreeMap::new();
    for (name, dependency) in workspace["workspace"]["dependencies"]
        .as_table()
        .expect("the workspace's dependencies")
    {
        if name.starts_with("weir-") {
            let rev = dependency["rev"].as_str().expect("a revision of weir's");
            named.insert(name.clone(), rev.to_string());
        }
    }
    let mut locked = BTreeMap::new();
    for package in lock["package"].as_array().expect("the locked packages") {
        let name = package["name"].as_str().expect("a package's name");
        if name.starts_with("weir-") {
            let source = package["source"].as_str().expect("a source of weir's");
            let (_, rev) = source.rsplit_once('#').expect("a source at a revision");
            let twice = locked.insert(name.to_string(), rev.to_string());
            assert_eq!(twice, None, "{name} is locked twice");
        }
    }
    for (file, mut revisions) in [("Cargo.toml", named), ("Cargo.lock", locked)] {
        let own = revisions
            .remove("weir-git-tree")
            .unwrap_or_else(|| panic!("{file} names no weir-git-tree"));
        let others: BTreeSet<String> = revisions.into_values().collect();
        assert_eq!(others.len(), 1, "{file}'s other crates of weir: {others:?}");
        assert!(!others.contains(&own), "{file}: weir-git-tree is at {own}");
    }
}

/// No gate builds the runner with Nix: `nix:tree`, which does, carries no
/// layer's tag, so it is run by its name alone
/// (the-flakes-merge-gate-builds-each-system-and-boots).
#[test]
fn no_gate_builds_the_runner_with_nix() {
    let tree = &project_at("nix").tasks["tree"];
    assert_eq!(tree.command, "sh nix/tree.sh");
    assert!(tree.tags.is_empty(), "nix:tree is tagged {:?}", tree.tags);
}

/// The reader of moon's files reads this tree's own shapes.
#[test]
fn moons_files_are_read() {
    let project = project("boomdrive");
    assert_eq!(
        project.tasks.keys().collect::<Vec<_>>(),
        ["count", "examples", "format", "lint", "test", "test-files"]
    );
    assert!(project.tasks["test"]
        .inputs
        .contains(&"/flake.lock".to_string()));
    assert_eq!(project.tasks["lint"].tags, ["check-static"]);
    assert_eq!(project_at("site").tasks["check"].tags, ["check-static"]);
    assert_eq!(
        workspace_projects().get("root").map(String::as_str),
        Some(".")
    );
    assert_eq!(listed("['/a/**/*', '/b']"), ["/a/**/*", "/b"]);
    assert_eq!(
        built("boomdrive"),
        BTreeSet::from([
            "boomdrive".to_string(),
            "boomdrive-control".to_string(),
            "boomdrive-crew".to_string(),
            "boomdrive-hosted".to_string()
        ])
    );
}
