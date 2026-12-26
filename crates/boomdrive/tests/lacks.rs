//! What a clone holds that origin's refs do not reach, read over real git:
//! each ref's count is the one that git gives for that ref alone, though
//! git is asked for all of them together.

mod common;

use boomdrive::lacks;
use common::Scratch;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

/// A bare repository of the test's own, with no ref.
fn bare(scratch: &Scratch) -> PathBuf {
    let bare = scratch.root.join("clone.git");
    scratch.git(
        &scratch.root,
        &["init", "--quiet", "--bare", &bare.to_string_lossy()],
    );
    bare
}

/// A commit of the empty tree on `parents`, named `subject`.
fn commit(scratch: &Scratch, bare: &Path, subject: &str, parents: &[&str]) -> String {
    let tree = scratch.git(bare, &["hash-object", "-w", "-t", "tree", "/dev/null"]);
    let mut args = vec!["commit-tree", &tree, "-m", subject];
    for parent in parents {
        args.extend(["-p", parent]);
    }
    scratch.git(bare, &args)
}

/// How many commits `name` alone holds that origin's refs do not reach, by
/// a git call of its own.
fn alone(scratch: &Scratch, bare: &Path, name: &str) -> u32 {
    let args = [
        "rev-list",
        "--count",
        name,
        "--not",
        "--remotes=origin",
        "--",
    ];
    scratch.git(bare, &args).parse().expect("a count")
}

/// The refs read of `bare`, each checked against its count alone.
fn read(scratch: &Scratch, bare: &Path) -> Vec<(String, u32)> {
    let facts = lacks::read(&scratch.runner_git(), bare, None).expect("the clone read");
    for (name, ahead) in &facts.refs {
        assert_eq!(*ahead, alone(scratch, bare, name), "{name}");
    }
    facts.refs
}

/// Every kind of ref, with origin's refs and with none of them.
#[test]
fn each_refs_count_is_the_one_git_gives_it_alone() {
    let scratch = Scratch::new();
    let bare = bare(&scratch);
    let git = |args: &[&str]| scratch.git(&bare, args);
    let first = commit(&scratch, &bare, "first", &[]);
    let pushed = commit(&scratch, &bare, "pushed", &[&first]);
    let mine = commit(&scratch, &bare, "mine", &[&first]);
    let more = commit(&scratch, &bare, "more", &[&mine]);
    let index = commit(&scratch, &bare, "index on main", &[&pushed]);
    let stash = commit(&scratch, &bare, "WIP on main", &[&pushed, &index]);
    let tree = git(&["rev-parse", &format!("{first}^{{tree}}")]);
    let note = scratch.root.join("note");
    fs::write(&note, "a note\n").expect("a file");
    let blob = git(&["hash-object", "-w", &note.to_string_lossy()]);
    for (name, at) in [
        ("refs/remotes/origin/main", &pushed),
        ("refs/remotes/upstream/main", &mine),
        ("refs/boomdrive/view", &more),
        ("refs/heads/main", &pushed),
        ("refs/heads/old", &first),
        ("refs/heads/wip", &more),
        ("refs/heads/wip-too", &more),
        ("refs/stash", &stash),
        ("refs/tags/light", &first),
        ("refs/tags/light-mine", &mine),
        ("refs/tags/of-a-tree", &tree),
        ("refs/tags/of-a-blob", &blob),
    ] {
        git(&["update-ref", name, at]);
    }
    for (name, of) in [
        ("noted", &*pushed),
        ("noted-mine", &*more),
        ("nested", "noted"),
        ("nested-mine", "noted-mine"),
        ("noted-tree", &*tree),
        ("noted-blob", &*blob),
    ] {
        git(&["tag", "--annotate", "--message", name, name, of]);
    }

    let refs = read(&scratch, &bare);

    let held: Vec<(&str, u32)> = refs
        .iter()
        .filter(|(_, ahead)| *ahead > 0)
        .map(|(name, ahead)| (name.as_str(), *ahead))
        .collect();
    assert_eq!(
        held,
        [
            ("refs/heads/wip", 2),
            ("refs/heads/wip-too", 2),
            ("refs/remotes/upstream/main", 1),
            ("refs/stash", 2),
            ("refs/tags/light-mine", 1),
            ("refs/tags/nested-mine", 2),
            ("refs/tags/noted-mine", 2),
        ]
    );
    // All but origin's ref and the runner's.
    assert_eq!(refs.len(), 16);

    git(&["update-ref", "-d", "refs/remotes/origin/main"]);

    let refs = read(&scratch, &bare);

    assert_eq!(refs.len(), 16);
    let nothing_held = ["of-a-tree", "of-a-blob", "noted-tree", "noted-blob"]
        .map(|name| format!("refs/tags/{name}"));
    for (name, ahead) in &refs {
        assert_eq!(*ahead == 0, nothing_held.contains(name), "{name}");
    }
}

/// More commits than a pipe holds are handed to git, and the call ends.
#[test]
fn a_clone_of_seven_thousand_refs_is_read() {
    const REFS: usize = 7000;
    let scratch = Scratch::new();
    let bare = bare(&scratch);
    // A chain of commits, a tag at each, origin at the last but one.
    let mut stream = String::new();
    for n in 1..=REFS {
        stream.push_str(&format!(
            "commit refs/heads/main\nmark :{n}\n\
             committer Test <test@example.invalid> {n} +0000\ndata 0\n\
             reset refs/tags/v{n:04}\nfrom :{n}\n\n"
        ));
    }
    stream.push_str(&format!(
        "reset refs/remotes/origin/main\nfrom :{}\n\n",
        REFS - 1
    ));
    let file = scratch.root.join("stream");
    fs::write(&file, stream).expect("the stream");
    let imported = scratch
        .command("git")
        .arg("--git-dir")
        .arg(&bare)
        .args(["fast-import", "--quiet"])
        .stdin(File::open(&file).expect("the stream"))
        .status()
        .expect("git runs");
    assert!(imported.success());

    let facts = lacks::read(&scratch.runner_git(), &bare, None).expect("the clone read");

    assert_eq!(facts.refs.len(), REFS + 1);
    let held: Vec<_> = facts.refs.iter().filter(|(_, ahead)| *ahead > 0).collect();
    assert_eq!(
        held,
        [
            &("refs/heads/main".to_string(), 1),
            &(format!("refs/tags/v{REFS}"), 1)
        ]
    );
}
