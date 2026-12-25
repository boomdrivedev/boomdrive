//! The work the forge lacks in a clone and in its view: what the runner
//! would lose by removing them. The forge is judged by origin's refs as
//! the last fetch left them, so a misjudgement keeps a clone longer than
//! needed and never loses work.

use crate::clone;
use crate::git::{At, Git, Words};
use crate::view;
use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

/// Something in a clone or its view that the forge lacks, which holds
/// them where they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holding {
    /// A ref of the clone's own, by its full name, holding `ahead`
    /// commits that origin's refs do not reach: a branch, a tag, the
    /// stash.
    Ref { name: String, ahead: u32 },
    /// A worktree of the clone other than its view, whose folder is
    /// there: a Flume place among them.
    Worktree { path: PathBuf },
    /// Changes to tracked files and untracked files in the view, in
    /// `count` files. Files git ignores are not counted.
    ViewChanges { count: usize },
    /// The view's HEAD, holding `ahead` commits that origin's refs do
    /// not reach.
    ViewCommits { ahead: u32 },
}

impl fmt::Display for Holding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Holding::Ref { name, ahead } => write!(
                f,
                "{}, {} the forge lacks",
                ref_words(name),
                commits(*ahead)
            ),
            Holding::Worktree { path } => write!(f, "the worktree {}", path.display()),
            Holding::ViewChanges { count } => {
                write!(f, "the view's changes in {}", files(*count))
            }
            Holding::ViewCommits { ahead } => {
                write!(f, "the view's HEAD, {} the forge lacks", commits(*ahead))
            }
        }
    }
}

/// A ref, in words: a branch or a tag by its own name, the stash, any
/// other ref by its full name.
fn ref_words(name: &str) -> String {
    if let Some(branch) = name.strip_prefix("refs/heads/") {
        format!("branch {branch}")
    } else if let Some(tag) = name.strip_prefix("refs/tags/") {
        format!("tag {tag}")
    } else if name == "refs/stash" {
        "the stash".to_string()
    } else {
        name.to_string()
    }
}

/// `n` commits, in words.
fn commits(n: u32) -> String {
    match n {
        1 => "1 commit".to_string(),
        n => format!("{n} commits"),
    }
}

/// `n` files, in words.
fn files(n: usize) -> String {
    match n {
        1 => "1 file".to_string(),
        n => format!("{n} files"),
    }
}

/// What a clone and its view hold, as read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// Each ref of the clone, by its full name, with how many commits it
    /// holds that origin's refs do not reach.
    pub refs: Vec<(String, u32)>,
    /// Each worktree of the clone other than its bare repository and its
    /// view, with whether its folder is there, as `read` counts one.
    pub worktrees: Vec<(PathBuf, bool)>,
    /// The view, where the folder at its path is the clone's worktree.
    pub view: Option<View>,
}

/// What a view holds, as read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// What `status --porcelain` says in it.
    pub status: String,
    /// How many commits its HEAD holds that origin's refs do not reach.
    pub ahead: u32,
}

/// What the forge lacks of what `facts` reads: each ref of the clone's own
/// holding commits origin's refs do not reach, each worktree other than
/// the view whose folder is there, and what the view holds.
pub fn holdings(facts: &Facts) -> Vec<Holding> {
    let refs = facts
        .refs
        .iter()
        .filter(|(name, ahead)| counted(name) && *ahead > 0)
        .map(|(name, ahead)| Holding::Ref {
            name: name.clone(),
            ahead: *ahead,
        });
    let worktrees = facts
        .worktrees
        .iter()
        .filter(|(_, there)| *there)
        .map(|(path, _)| Holding::Worktree { path: path.clone() });
    refs.chain(worktrees)
        .chain(facts.view.iter().flat_map(view_holdings))
        .collect()
}

/// What the view holds: its changes, untracked files among them and
/// ignored files not, and its HEAD where origin's refs do not reach it.
pub fn view_holdings(view: &View) -> Vec<Holding> {
    let count = view
        .status
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with("!!"))
        .count();
    let mut holdings = Vec::new();
    if count > 0 {
        holdings.push(Holding::ViewChanges { count });
    }
    if view.ahead > 0 {
        holdings.push(Holding::ViewCommits { ahead: view.ahead });
    }
    holdings
}

/// Whether the commits of the ref `name` are counted: any ref but
/// origin's own and the runner's.
fn counted(name: &str) -> bool {
    !name.starts_with("refs/remotes/origin/") && !name.starts_with("refs/boomdrive/")
}

/// Reads what the clone `bare` holds, and its view at `view` where the
/// runner made one. A worktree registered at the view's path is the
/// view's, whatever stands there now. Any other worktree's folder is
/// there while it is the clone's worktree, or while it is inside the
/// clone's container, which removing the container would take; a
/// folder elsewhere that git still registers but that is no longer the
/// clone's worktree, as an old view's replaced by a folder of the
/// user's, loses nothing and is never touched.
pub fn read(git: &Git, bare: &Path, view: Option<&Path>) -> Result<Facts, Words> {
    let refs = read_refs(git, At::GitDir(bare))?;
    let container = bare
        .parent()
        .map(|container| container.canonicalize().unwrap_or(container.to_path_buf()));
    let mut worktrees = Vec::new();
    for worktree in clone::worktrees(git, bare)? {
        if worktree.bare || view.is_some_and(|view| view::same_path(&worktree.path, view)) {
            continue;
        }
        let inside = container
            .as_ref()
            .is_some_and(|container| worktree.path.starts_with(container));
        let there = worktree.path.symlink_metadata().is_ok()
            && (inside || view::is_worktree_of(git, bare, &worktree.path)?);
        worktrees.push((worktree.path, there));
    }
    let view = match view {
        Some(path) if view::is_worktree_of(git, bare, path)? => Some(read_view(git, path)?),
        _ => None,
    };
    Ok(Facts {
        refs,
        worktrees,
        view,
    })
}

/// How `for-each-ref` gives a ref: its name, its object and that object's
/// type, and, for an annotated tag, the object it is taken down to and that
/// one's type.
const REF: &str = "--format=%(refname) %(objectname) %(objecttype) %(*objectname) %(*objecttype)";

/// Each counted ref of the clone at `at` with how many commits it holds
/// that origin's refs do not reach. git is asked once, for every ref
/// together, which commits those are, and once more only for each ref that
/// may hold one.
fn read_refs(git: &Git, at: At) -> Result<Vec<(String, u32)>, Words> {
    let listed = git.run(at, ["for-each-ref", REF])?;
    let refs: Vec<(&str, Option<&str>)> = listed
        .lines()
        .map(read_ref)
        .filter(|(name, _)| counted(name))
        .collect();
    let lacked = lacked(git, at, refs.iter().filter_map(|(_, tip)| *tip).collect())?;
    refs.into_iter()
        .map(|(name, tip)| {
            // A wrong 0 loses work, so only a commit that git left out is 0 unasked.
            let ahead = match tip {
                Some(tip) if !lacked.contains(tip) => 0,
                _ => ahead(git, at, name)?,
            };
            Ok((name.to_string(), ahead))
        })
        .collect()
}

/// The ref a `line` of [`REF`]'s form gives, and the commit at its tip:
/// none where git does not say that its object, or the one its tag is
/// taken down to, is a commit.
fn read_ref(line: &str) -> (&str, Option<&str>) {
    let mut fields = line.split(' ');
    let mut next = || fields.next().unwrap_or("");
    let (name, object, kind, tagged, tagged_kind) = (next(), next(), next(), next(), next());
    let tip = match (kind, tagged_kind) {
        ("commit", _) => Some(object),
        ("tag", "commit") => Some(tagged),
        _ => None,
    };
    (name, tip.filter(|tip| !tip.is_empty()))
}

/// Every commit that `tips` reach at `at` and origin's refs do not, by one
/// call, which starts no git where there is no tip. The tips go on git's
/// standard input, since a clone may hold more than a command line takes.
fn lacked(git: &Git, at: At, tips: BTreeSet<&str>) -> Result<BTreeSet<String>, Words> {
    if tips.is_empty() {
        return Ok(BTreeSet::new());
    }
    let mut asked = String::new();
    for line in tips.into_iter().chain(["--not", "--remotes=origin"]) {
        asked.push_str(line);
        asked.push('\n');
    }
    let said = git.run_given(at, ["rev-list", "--stdin"], asked)?;
    Ok(said.lines().map(str::to_string).collect())
}

/// Reads what the view at `path`, a worktree of the clone, holds.
pub fn read_view(git: &Git, path: &Path) -> Result<View, Words> {
    let at = At::Dir(path);
    let status = git.run(
        at,
        [
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--untracked-files=all",
        ],
    )?;
    let born = git
        .ask(at, ["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])?
        .is_some();
    let ahead = if born { ahead(git, at, "HEAD")? } else { 0 };
    Ok(View { status, ahead })
}

/// How many commits `rev` holds at `at` that origin's refs do not reach.
fn ahead(git: &Git, at: At, rev: &str) -> Result<u32, Words> {
    let counted = git.run(
        at,
        [
            "rev-list",
            "--count",
            rev,
            "--not",
            "--remotes=origin",
            "--",
        ],
    )?;
    counted
        .trim()
        .parse()
        .map_err(|_| Words(format!("rev-list counted {:?}", counted.trim())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use weir_resident::kit::{Answer, Scripted};

    /// A clone whose every ref origin reaches, but for `lacking` of them,
    /// asks git for its refs in two calls, and in one more for each ref
    /// that the forge lacks, however many it has.
    #[test]
    fn a_clones_refs_take_two_calls_and_one_for_each_the_forge_lacks() {
        const REFS: usize = 500;
        for lacking in [0, 3] {
            let scripted = Scripted::default();
            let script = |args: &[&str], said: String| {
                let args = [&["--git-dir", "/d/r.git"], args].concat();
                scripted.script("git", &args, Answer::code(0).stdout(said));
            };
            let name = |n: usize| format!("refs/tags/v{n:03}");
            let tip = |n: usize| format!("{n:040x}");
            let ahead = |n: usize| u32::from(n < lacking);
            script(
                &["for-each-ref", REF],
                (0..REFS)
                    .map(|n| format!("{} {} commit  \n", name(n), tip(n)))
                    .collect(),
            );
            script(
                &["rev-list", "--stdin"],
                (0..lacking).map(|n| tip(n) + "\n").collect(),
            );
            for n in 0..REFS {
                script(
                    &[
                        "rev-list",
                        "--count",
                        &name(n),
                        "--not",
                        "--remotes=origin",
                        "--",
                    ],
                    format!("{}\n", ahead(n)),
                );
            }
            script(&["worktree", "list", "--porcelain", "-z"], String::new());
            let git = Git::new(Arc::new(scripted.clone()), Vec::new());

            let facts = read(&git, Path::new("/d/r.git"), None).expect("the clone read");

            let expected: Vec<_> = (0..REFS).map(|n| (name(n), ahead(n))).collect();
            assert_eq!(facts.refs, expected);
            let calls = scripted.calls();
            let of_refs = calls
                .iter()
                .filter(|call| call.arguments[2] != "worktree")
                .count();
            assert_eq!(of_refs, 2 + lacking);
        }
    }

    /// Only a tip that git calls a commit is taken from the one answer.
    #[test]
    fn a_tip_is_only_what_git_calls_a_commit() {
        for (line, tip) in [
            ("refs/heads/main c1 commit  ", Some("c1")),
            ("refs/tags/v1 a1 tag c1 commit", Some("c1")),
            ("refs/tags/nested a2 tag a1 tag", None),
            ("refs/tags/files a3 tag t1 tree", None),
            ("refs/tags/tree t1 tree  ", None),
            ("refs/tags/blob b1 blob  ", None),
            ("refs/tags/untold a4 tag  ", None),
        ] {
            let name = line.split(' ').next().expect("a name");
            assert_eq!(read_ref(line), (name, tip), "{line}");
        }
    }

    fn refs(refs: &[(&str, u32)]) -> Facts {
        Facts {
            refs: refs
                .iter()
                .map(|(name, ahead)| (name.to_string(), *ahead))
                .collect(),
            ..Facts::default()
        }
    }

    fn view(status: &str, ahead: u32) -> Facts {
        Facts {
            view: Some(View {
                status: status.to_string(),
                ahead,
            }),
            ..Facts::default()
        }
    }

    #[test]
    fn nothing_held() {
        assert_eq!(holdings(&Facts::default()), []);
        assert_eq!(
            holdings(&refs(&[("refs/heads/main", 0), ("refs/tags/v1", 0)])),
            []
        );
        assert_eq!(holdings(&view("", 0)), []);
    }

    #[test]
    fn a_ref_the_forge_lacks() {
        assert_eq!(
            holdings(&refs(&[
                ("refs/heads/main", 0),
                ("refs/heads/wip", 2),
                ("refs/stash", 2),
                ("refs/tags/mine", 1),
            ])),
            [
                Holding::Ref {
                    name: "refs/heads/wip".to_string(),
                    ahead: 2
                },
                Holding::Ref {
                    name: "refs/stash".to_string(),
                    ahead: 2
                },
                Holding::Ref {
                    name: "refs/tags/mine".to_string(),
                    ahead: 1
                },
            ]
        );
    }

    #[test]
    fn origins_refs_and_the_runners_are_not_counted() {
        assert_eq!(
            holdings(&refs(&[
                ("refs/remotes/origin/main", 3),
                ("refs/remotes/origin/HEAD", 3),
                ("refs/boomdrive/view", 1),
            ])),
            []
        );
        assert_eq!(
            holdings(&refs(&[("refs/remotes/upstream/main", 1)])),
            [Holding::Ref {
                name: "refs/remotes/upstream/main".to_string(),
                ahead: 1
            }]
        );
    }

    #[test]
    fn a_worktree_whose_folder_is_there() {
        let facts = Facts {
            worktrees: vec![
                (PathBuf::from("/d/r/places/change--one"), true),
                (PathBuf::from("/d/r/places/change--gone"), false),
            ],
            ..Facts::default()
        };
        assert_eq!(
            holdings(&facts),
            [Holding::Worktree {
                path: PathBuf::from("/d/r/places/change--one")
            }]
        );
    }

    #[test]
    fn changes_in_the_view() {
        assert_eq!(
            holdings(&view(" M README\n?? notes\n?? build/out\n", 0)),
            [Holding::ViewChanges { count: 3 }]
        );
    }

    #[test]
    fn ignored_files_hold_nothing() {
        assert_eq!(holdings(&view("!! build/\n!! target/out\n", 0)), []);
        assert_eq!(
            holdings(&view("!! build/\n?? notes\n", 0)),
            [Holding::ViewChanges { count: 1 }]
        );
    }

    #[test]
    fn a_commit_in_the_view() {
        assert_eq!(holdings(&view("", 1)), [Holding::ViewCommits { ahead: 1 }]);
    }

    #[test]
    fn every_holding_together() {
        let facts = Facts {
            worktrees: vec![(PathBuf::from("/d/r/places/change--one"), true)],
            ..view(" M README\n", 2)
        };
        let facts = Facts {
            refs: vec![("refs/heads/wip".to_string(), 1)],
            ..facts
        };
        assert_eq!(
            holdings(&facts),
            [
                Holding::Ref {
                    name: "refs/heads/wip".to_string(),
                    ahead: 1
                },
                Holding::Worktree {
                    path: PathBuf::from("/d/r/places/change--one")
                },
                Holding::ViewChanges { count: 1 },
                Holding::ViewCommits { ahead: 2 },
            ]
        );
    }

    #[test]
    fn each_holdings_words() {
        let said = |holding: Holding| holding.to_string();
        assert_eq!(
            said(Holding::Ref {
                name: "refs/heads/wip".to_string(),
                ahead: 2
            }),
            "branch wip, 2 commits the forge lacks"
        );
        assert_eq!(
            said(Holding::Ref {
                name: "refs/tags/v1".to_string(),
                ahead: 1
            }),
            "tag v1, 1 commit the forge lacks"
        );
        assert_eq!(
            said(Holding::Ref {
                name: "refs/stash".to_string(),
                ahead: 2
            }),
            "the stash, 2 commits the forge lacks"
        );
        assert_eq!(
            said(Holding::Ref {
                name: "refs/notes/commits".to_string(),
                ahead: 1
            }),
            "refs/notes/commits, 1 commit the forge lacks"
        );
        assert_eq!(
            said(Holding::Worktree {
                path: PathBuf::from("/d/r/places/change--one")
            }),
            "the worktree /d/r/places/change--one"
        );
        assert_eq!(
            said(Holding::ViewChanges { count: 1 }),
            "the view's changes in 1 file"
        );
        assert_eq!(
            said(Holding::ViewChanges { count: 3 }),
            "the view's changes in 3 files"
        );
        assert_eq!(
            said(Holding::ViewCommits { ahead: 1 }),
            "the view's HEAD, 1 commit the forge lacks"
        );
    }
}
