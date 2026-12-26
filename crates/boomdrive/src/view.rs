//! A repository's view: a worktree of its clone at
//! `<repository_root>/<owner>/<name>`, detached at `origin/<default>` and
//! never on a branch. It is made where its folder is missing and never
//! over a folder that is there, and moved, whoever put it where it is,
//! while it is detached, clean of tracked changes and at a commit that
//! `origin/<default>` holds or that the runner last put it at, so a view
//! holding work of the user's is left as they have it.
//! When the repository root changes, the old view is removed once it
//! holds nothing the forge lacks, and the view made at the new path.

use crate::clone;
use crate::git::{At, Git, Words};
use crate::lacks::{self, Holding};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// The key in a clone's own git config that records the path its view
/// was last made or moved at.
const PATH: &str = "boomdrive.view";

/// The ref in a clone that records the commit the runner last put its
/// view at, which keeps that commit reachable.
pub(crate) const COMMIT: &str = "refs/boomdrive/view";

/// What stands at a view's path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stands {
    /// Nothing. `registered` where git still registers a worktree of the
    /// clone there, as after the user deleted the view.
    Missing { registered: bool },
    /// A folder that is not a worktree of the clone.
    Other,
    /// A worktree of the clone, as it has things checked out.
    Worktree(Checkout),
}

/// What a worktree of the clone has checked out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkout {
    /// Whether its HEAD is detached, naming no branch.
    pub detached: bool,
    /// The commit its HEAD is at.
    pub head: String,
    /// Whether it holds a change to a tracked file. Untracked files are
    /// not counted: they do not hold a view.
    pub changed: bool,
}

/// What deciding a view reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewFacts {
    /// What stands at the view's path.
    pub stands: Stands,
    /// The commit the runner last put the view at, where it has.
    pub recorded: Option<String>,
    /// The commit `origin/<default>` is at, none where origin names no
    /// default branch.
    pub target: Option<String>,
    /// Whether `target` holds the commit the view's HEAD is at. Read, as
    /// `under_way` is, only of a detached view, clean of tracked changes
    /// and not at `target`, and false of any other.
    pub held: bool,
    /// Whether a rebase, a bisect, a merge, a cherry-pick or a revert is
    /// under way in the view.
    pub under_way: bool,
}

/// What becomes of a view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewAct {
    /// Nothing is done or said: origin names no default, the view is at
    /// origin's already, or it holds work of the user's.
    Leave,
    /// The view is made, detached at this commit, `force` over a
    /// registration whose folder is gone.
    Make { at: String, force: bool },
    /// The view is moved, detached, to this commit.
    Move { to: String },
    /// The folder at the view's path is not the clone's worktree: it is
    /// left untouched and named, and no view is made elsewhere.
    Occupied,
}

/// What becomes of a view whose path is the one the configuration gives:
/// made where it is missing, never over a folder that is there, and moved
/// only while it is detached, clean of tracked changes, with nothing under
/// way in it, and at a commit that origin's default branch holds, whoever
/// put it there, or at the one the runner last put it at, which a default
/// branch rewritten since no longer holds.
pub fn decide(facts: &ViewFacts) -> ViewAct {
    let Some(target) = &facts.target else {
        return ViewAct::Leave;
    };
    match &facts.stands {
        Stands::Missing { registered } => ViewAct::Make {
            at: target.clone(),
            force: *registered,
        },
        Stands::Other => ViewAct::Occupied,
        Stands::Worktree(checkout) => {
            let idle = checkout.detached && !checkout.changed && !facts.under_way;
            let safe = facts.held || facts.recorded.as_ref() == Some(&checkout.head);
            if idle && safe && checkout.head != *target {
                ViewAct::Move { to: target.clone() }
            } else {
                ViewAct::Leave
            }
        }
    }
}

/// The HEAD of the view the runner leaves away from origin, none where
/// it does not
/// (the-runner-names-each-view-it-leaves-and-boomdrive-status-lists-them):
/// a worktree of the clone that [`decide`] leaves, where origin names a
/// default branch and the worktree's HEAD is not at its commit. Such a
/// view is on a branch, holds a tracked change, has a rebase or a bisect
/// under way, or is at a commit that origin's default branch does not hold
/// and the runner did not record. A view at origin's tip is not left, on a
/// branch or not.
pub fn left(facts: &ViewFacts) -> Option<String> {
    let (Stands::Worktree(checkout), Some(target)) = (&facts.stands, &facts.target) else {
        return None;
    };
    (decide(facts) == ViewAct::Leave && checkout.head != *target).then(|| checkout.head.clone())
}

/// How far the view whose HEAD is `head` stands behind origin's default
/// branch `default`, read in the clone `bare` after its fetch: the count
/// of commits `refs/remotes/origin/<default>` reaches and `head` does not,
/// 0 for a view ahead of origin's tip. A worktree shares the clone's
/// objects, so `head` is there even on a branch of the user's own.
pub fn behind(git: &Git, bare: &Path, head: &str, default: &str) -> Result<u64, Words> {
    let said = git.run(
        At::GitDir(bare),
        [
            "rev-list",
            "--count",
            &format!("{head}..refs/remotes/origin/{default}"),
        ],
    )?;
    said.trim()
        .parse()
        .map_err(|_| Words(format!("git rev-list --count said {:?}", said.trim())))
}

/// What stands where the runner last made or moved the view, once the
/// repository root no longer gives that path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Old {
    /// Nothing, or a folder that is not the clone's worktree.
    Gone,
    /// The clone's worktree, holding these, which the forge lacks.
    View(Vec<Holding>),
}

/// What becomes of the old view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OldAct {
    /// It is forgotten, any folder there left untouched, and the view is
    /// kept at the new path.
    Forget,
    /// It is removed and forgotten, and the view is kept at the new path.
    Remove,
    /// It is left and named with what holds it, and no view is made at
    /// the new path.
    Hold(Vec<Holding>),
}

/// What becomes of a view whose recorded path the repository root no
/// longer gives: removed once it holds nothing the forge lacks, left while
/// it holds anything, and forgotten where it is no longer the clone's
/// worktree.
pub fn decide_old(old: &Old) -> OldAct {
    match old {
        Old::Gone => OldAct::Forget,
        Old::View(held) if held.is_empty() => OldAct::Remove,
        Old::View(held) => OldAct::Hold(held.clone()),
    }
}

/// Reads what stands at `path`, the old view of the clone `bare`.
pub fn old(git: &Git, bare: &Path, path: &Path) -> Result<Old, Words> {
    if !is_worktree_of(git, bare, path)? {
        return Ok(Old::Gone);
    }
    Ok(Old::View(lacks::view_holdings(&lacks::read_view(
        git, path,
    )?)))
}

/// Reads the facts of the view at `path` of the clone `bare`, whose
/// origin's default branch is `default`.
pub fn facts(git: &Git, bare: &Path, path: &Path, default: &str) -> Result<ViewFacts, Words> {
    let at = At::GitDir(bare);
    let commit = |name: &str| -> Result<Option<String>, Words> {
        let said = git.ask(
            at,
            [
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{name}^{{commit}}"),
            ],
        )?;
        Ok(said.map(|said| said.trim().to_string()))
    };
    let stands = stands(git, bare, path)?;
    let target = commit(&format!("refs/remotes/origin/{default}"))?;
    let (held, under_way) = match (&stands, &target) {
        (Stands::Worktree(checkout), Some(target))
            if checkout.detached && !checkout.changed && checkout.head != *target =>
        {
            let holds = git.ask(at, ["merge-base", "--is-ancestor", &checkout.head, target])?;
            (holds.is_some(), under_way(git, path)?)
        }
        _ => (false, false),
    };
    Ok(ViewFacts {
        stands,
        recorded: commit(COMMIT)?,
        target,
        held,
        under_way,
    })
}

/// What git keeps in a worktree's own git folder while a command of the
/// user's is under way there, each able to leave the worktree detached and
/// clean: a rebase by either of its backends, `git am` with the second, a
/// bisect, a merge, a cherry-pick and a revert. `git switch` refuses in
/// each but a bisect, where it only warns.
const UNDER_WAY: [&str; 6] = [
    "rebase-merge",
    "rebase-apply",
    "BISECT_LOG",
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
];

/// Whether any of [`UNDER_WAY`] is under way in the worktree at `path`.
fn under_way(git: &Git, path: &Path) -> Result<bool, Words> {
    let said = git.run(At::Dir(path), ["rev-parse", "--absolute-git-dir"])?;
    let own = Path::new(said.strip_suffix('\n').unwrap_or(&said));
    for name in UNDER_WAY {
        let kept = own.join(name);
        if kept
            .try_exists()
            .map_err(|error| Words(format!("{}: {error}", kept.display())))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// What stands at `path`. A link there is a folder that is not the
/// clone's worktree: it is not followed.
fn stands(git: &Git, bare: &Path, path: &Path) -> Result<Stands, Words> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let real = resolved(path);
            let registered = clone::worktrees(git, bare)?
                .iter()
                .any(|worktree| !worktree.bare && (worktree.path == path || worktree.path == real));
            return Ok(Stands::Missing { registered });
        }
        Ok(metadata) if metadata.is_dir() => {}
        _ => return Ok(Stands::Other),
    }
    if !is_worktree(git, bare, path) {
        return Ok(Stands::Other);
    }
    let said = git.run(
        At::Dir(path),
        [
            "--no-optional-locks",
            "status",
            "--porcelain=v2",
            "--branch",
            "--untracked-files=no",
        ],
    )?;
    read_status(&said)
        .map(Stands::Worktree)
        .ok_or_else(|| Words(format!("git status names no HEAD in {}", path.display())))
}

/// Whether the folder at `path` is a worktree of the clone `bare`, a
/// link there not followed.
pub fn is_worktree_of(git: &Git, bare: &Path, path: &Path) -> Result<bool, Words> {
    Ok(matches!(stands(git, bare, path)?, Stands::Worktree(_)))
}

/// Whether `a` and `b` name one folder: as written, as git records a
/// worktree's folder, or on disk.
pub fn same_path(a: &Path, b: &Path) -> bool {
    a == b || resolved(a) == resolved(b) || same(a, b)
}

/// `path` as git records a worktree's folder: its nearest ancestor that
/// exists resolved, so a folder that is gone still matches its
/// registration.
fn resolved(path: &Path) -> PathBuf {
    for ancestor in path.ancestors() {
        if let (Ok(real), Ok(rest)) = (ancestor.canonicalize(), path.strip_prefix(ancestor)) {
            return real.join(rest);
        }
    }
    path.to_path_buf()
}

/// Whether the folder `path` is a worktree of the clone `bare`: git
/// there names `bare` as its common repository and `path` itself as its
/// top level, each the same folder on disk.
fn is_worktree(git: &Git, bare: &Path, path: &Path) -> bool {
    let Ok(said) = git.run(
        At::Dir(path),
        [
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
            "--show-toplevel",
        ],
    ) else {
        return false;
    };
    let mut lines = said.lines();
    match (lines.next(), lines.next()) {
        (Some(common), Some(top)) => same(Path::new(common), bare) && same(Path::new(top), path),
        _ => false,
    }
}

/// Whether `a` and `b` are one folder on disk, however each is spelled.
fn same(a: &Path, b: &Path) -> bool {
    match (fs::metadata(a), fs::metadata(b)) {
        (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
        _ => false,
    }
}

/// What `status --porcelain=v2 --branch` says in `said`: the HEAD from
/// its `# branch.` headers, and a change where any other line is.
fn read_status(said: &str) -> Option<Checkout> {
    let mut head = None;
    let mut detached = None;
    let mut changed = false;
    for line in said.lines() {
        if let Some(oid) = line.strip_prefix("# branch.oid ") {
            head = Some(oid.to_string());
        } else if let Some(branch) = line.strip_prefix("# branch.head ") {
            detached = Some(branch == "(detached)");
        } else if !line.starts_with('#') && !line.is_empty() {
            changed = true;
        }
    }
    Some(Checkout {
        detached: detached?,
        head: head?,
        changed,
    })
}

/// Makes the view at `path`, a worktree of `bare` detached at `commit`,
/// git making the folders above it. `force` overrides only git's refusal
/// of a path it still registers as a worktree whose folder is gone,
/// since no branch is named.
pub fn make(git: &Git, bare: &Path, path: &Path, commit: &str, force: bool) -> Result<(), Words> {
    let mut args = vec![
        OsStr::new("worktree"),
        OsStr::new("add"),
        OsStr::new("--quiet"),
        OsStr::new("--detach"),
    ];
    if force {
        args.push(OsStr::new("--force"));
    }
    args.extend([path.as_os_str(), OsStr::new(commit)]);
    git.run(At::GitDir(bare), args)?;
    Ok(())
}

/// Moves the view at `path` to `commit`, detached. Untracked files are
/// carried across, and git refuses where the commit would overwrite one.
pub fn move_to(git: &Git, path: &Path, commit: &str) -> Result<(), Words> {
    git.run(At::Dir(path), ["switch", "--quiet", "--detach", commit])?;
    Ok(())
}

/// The path the runner last made or moved the view of the clone `bare`
/// at, where it has.
pub fn recorded_path(git: &Git, bare: &Path) -> Result<Option<PathBuf>, Words> {
    let said = git.ask(At::GitDir(bare), ["config", "--local", "--get", PATH])?;
    Ok(said.map(|said| PathBuf::from(said.strip_suffix('\n').unwrap_or(&said))))
}

/// Removes the view at `path`, a worktree of the clone `bare` that holds
/// nothing the forge lacks, then its owner's folder where that leaves it
/// empty: a folder holding anything else, an owner's workspace an earlier
/// runner kept among it, is left as it is. git refuses a view that has
/// changed since.
pub fn remove(git: &Git, bare: &Path, path: &Path) -> Result<(), Words> {
    git.run(
        At::GitDir(bare),
        [
            OsStr::new("worktree"),
            OsStr::new("remove"),
            path.as_os_str(),
        ],
    )?;
    if let Some(owner) = path.parent() {
        // Removed only where empty: one holding anything is left.
        let _ = fs::remove_dir(owner);
    }
    Ok(())
}

/// Forgets, in `bare`, the path the runner last put its view at.
pub fn forget(git: &Git, bare: &Path) -> Result<(), Words> {
    git.run(At::GitDir(bare), ["config", "--local", "--unset", PATH])?;
    Ok(())
}

/// Records in `bare` that the runner put its view at `path`, at `commit`.
pub fn record(git: &Git, bare: &Path, path: &Path, commit: &str) -> Result<(), Words> {
    let at = At::GitDir(bare);
    git.run(at, ["update-ref", COMMIT, commit])?;
    git.run(
        at,
        [OsStr::new("config"), OsStr::new(PATH), path.as_os_str()],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// One of a few commits, so that a HEAD, a recorded commit and a
    /// target meet as often as they differ.
    fn a_commit() -> impl Strategy<Value = String> {
        prop_oneof![Just("c0"), Just("c1"), Just("c2")].prop_map(str::to_string)
    }

    /// Anything that can stand at a view's path.
    fn stands() -> impl Strategy<Value = Stands> {
        prop_oneof![
            any::<bool>().prop_map(|registered| Stands::Missing { registered }),
            Just(Stands::Other),
            (any::<bool>(), a_commit(), any::<bool>()).prop_map(|(detached, head, changed)| {
                Stands::Worktree(Checkout {
                    detached,
                    head,
                    changed,
                })
            }),
        ]
    }

    /// Any facts of a view.
    fn view_facts() -> impl Strategy<Value = ViewFacts> {
        (
            stands(),
            proptest::option::of(a_commit()),
            proptest::option::of(a_commit()),
            any::<bool>(),
            any::<bool>(),
        )
            .prop_map(|(stands, recorded, target, held, under_way)| ViewFacts {
                stands,
                recorded,
                target,
                held,
                under_way,
            })
    }

    proptest! {
        /// A view is left exactly where it is a worktree of the clone
        /// that the runner leaves, origin names a default branch, and its
        /// HEAD is not at that branch's commit: on a branch, holding a
        /// tracked change, with a command under way, or at a commit that
        /// neither origin's default branch holds nor the runner recorded.
        #[test]
        fn a_view_is_left_where_it_is_not_moved_and_not_at_origin(facts in view_facts()) {
            let expected = match (&facts.stands, &facts.target) {
                (Stands::Worktree(checkout), Some(target)) => {
                    let the_users = !checkout.detached
                        || checkout.changed
                        || facts.under_way
                        || (!facts.held && facts.recorded.as_ref() != Some(&checkout.head));
                    (the_users && checkout.head != *target).then(|| checkout.head.clone())
                }
                _ => None,
            };
            if expected.is_some() {
                prop_assert_eq!(decide(&facts), ViewAct::Leave);
            }
            prop_assert_eq!(left(&facts), expected);
        }
    }

    fn checkout(detached: bool, head: &str, changed: bool) -> Stands {
        Stands::Worktree(Checkout {
            detached,
            head: head.to_string(),
            changed,
        })
    }

    /// Facts whose target is `t`, the view recorded at `c`, a commit `t`
    /// does not hold, with nothing under way.
    fn facts(stands: Stands) -> ViewFacts {
        ViewFacts {
            stands,
            recorded: Some("c".to_string()),
            target: Some("t".to_string()),
            held: false,
            under_way: false,
        }
    }

    #[test]
    fn no_target_is_left() {
        for stands in [
            Stands::Missing { registered: false },
            Stands::Other,
            checkout(true, "c", false),
        ] {
            let facts = ViewFacts {
                target: None,
                ..facts(stands)
            };
            assert_eq!(decide(&facts), ViewAct::Leave, "{facts:?}");
        }
    }

    #[test]
    fn missing_is_made() {
        assert_eq!(
            decide(&facts(Stands::Missing { registered: false })),
            ViewAct::Make {
                at: "t".to_string(),
                force: false
            }
        );
        let never = ViewFacts {
            recorded: None,
            ..facts(Stands::Missing { registered: false })
        };
        assert_eq!(
            decide(&never),
            ViewAct::Make {
                at: "t".to_string(),
                force: false
            }
        );
    }

    #[test]
    fn missing_but_registered_is_made_by_force() {
        assert_eq!(
            decide(&facts(Stands::Missing { registered: true })),
            ViewAct::Make {
                at: "t".to_string(),
                force: true
            }
        );
    }

    #[test]
    fn a_folder_not_the_clones_worktree_is_named() {
        assert_eq!(decide(&facts(Stands::Other)), ViewAct::Occupied);
    }

    #[test]
    fn where_the_runner_put_it_is_moved() {
        assert_eq!(
            decide(&facts(checkout(true, "c", false))),
            ViewAct::Move {
                to: "t".to_string()
            }
        );
    }

    #[test]
    fn at_origin_already_is_left() {
        let level = ViewFacts {
            recorded: Some("t".to_string()),
            ..facts(checkout(true, "t", false))
        };
        assert_eq!(decide(&level), ViewAct::Leave);
    }

    #[test]
    fn at_a_commit_origin_holds_is_moved_whoever_put_it_there() {
        for recorded in [None, Some("c".to_string())] {
            let held = ViewFacts {
                recorded,
                held: true,
                ..facts(checkout(true, "u", false))
            };
            assert_eq!(
                decide(&held),
                ViewAct::Move {
                    to: "t".to_string()
                },
                "{held:?}"
            );
        }
    }

    #[test]
    fn at_a_commit_origin_lacks_is_left() {
        for recorded in [None, Some("c".to_string())] {
            let lacked = ViewFacts {
                recorded,
                ..facts(checkout(true, "u", false))
            };
            assert_eq!(decide(&lacked), ViewAct::Leave, "{lacked:?}");
        }
    }

    #[test]
    fn on_a_branch_with_a_change_or_with_a_command_under_way_is_left() {
        for (detached, changed, under_way) in [
            (false, false, false),
            (true, true, false),
            (true, false, true),
        ] {
            for held in [false, true] {
                let working = ViewFacts {
                    held,
                    under_way,
                    ..facts(checkout(detached, "c", changed))
                };
                assert_eq!(decide(&working), ViewAct::Leave, "{working:?}");
            }
        }
    }

    #[test]
    fn status_read() {
        let clean = "# branch.oid 1a2b\n# branch.head (detached)\n";
        assert_eq!(
            read_status(clean),
            Some(Checkout {
                detached: true,
                head: "1a2b".to_string(),
                changed: false,
            })
        );
        let changed = "# branch.oid 1a2b\n# branch.head mine\n\
                       1 .M N... 100644 100644 100644 3c4d 3c4d README\n";
        assert_eq!(
            read_status(changed),
            Some(Checkout {
                detached: false,
                head: "1a2b".to_string(),
                changed: true,
            })
        );
        assert_eq!(read_status(""), None);
    }

    #[test]
    fn an_old_view_that_is_gone_is_forgotten() {
        assert_eq!(decide_old(&Old::Gone), OldAct::Forget);
    }

    #[test]
    fn an_old_view_holding_nothing_is_removed() {
        assert_eq!(decide_old(&Old::View(Vec::new())), OldAct::Remove);
    }

    #[test]
    fn an_old_view_holding_work_is_left() {
        let held = vec![
            Holding::ViewChanges { count: 1 },
            Holding::ViewCommits { ahead: 2 },
        ];
        assert_eq!(decide_old(&Old::View(held.clone())), OldAct::Hold(held));
    }
}
