//! Each kept repository's view under the repository root: made where it is
//! missing, never over a folder that is there, only ever detached, and
//! moved while it holds no work of the user's, whoever put it where it is
//! and whatever guards the clone's own default branch, which the runner
//! never moves.
//! Under an old root, an owner's folder that holds a workspace from
//! before is left with it as it was.

mod common;

use boomdrive::pass::Outcome;
use common::{keeping, Scratch};
use serde_json::json;
use std::path::{Path, PathBuf};

/// The names of the entries in `dir`, sorted; none where it is missing.
fn entries(dir: &Path) -> Vec<String> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = read
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// `agentplot/flume`'s view under the default repository root.
fn view(scratch: &Scratch) -> PathBuf {
    scratch.home.join("Code/agentplot/flume")
}

/// The commit HEAD is at in `dir`.
fn head(scratch: &Scratch, dir: &Path) -> String {
    scratch.git(dir, &["rev-parse", "HEAD"])
}

/// Whether HEAD in `dir` is detached, naming no branch.
fn detached(scratch: &Scratch, dir: &Path) -> bool {
    !scratch.holds(dir, &["symbolic-ref", "--quiet", "HEAD"])
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("the file")
}

/// The line a pass says when it makes `path`'s view at `commit`.
fn made(path: &Path, default: &str, commit: &str) -> String {
    format!(
        "agentplot/flume: view made at {}, at origin/{default} {}",
        path.display(),
        &commit[..7]
    )
}

/// The lines a pass says when origin's `main` moved to `commit`: the
/// view's move, where `view`, and nothing of the clone's own `main`,
/// which the runner never moves.
fn moved(commit: &str, view: bool) -> Vec<String> {
    let mut lines = Vec::new();
    if view {
        lines.push(format!(
            "agentplot/flume: view moved to origin/main at {}",
            &commit[..7]
        ));
    }
    lines
}

/// The one line a pass says of `path`'s view of `agentplot/flume`, left
/// at `commit`, `count` commits behind `origin/main`: a left view's line
/// names its commit and how far behind origin it is.
fn left(path: &Path, commit: &str, count: u64) -> String {
    let count = match count {
        1 => "1 commit".to_string(),
        count => format!("{count} commits"),
    };
    format!(
        "agentplot/flume: view left at {}, at {}, {count} behind origin/main",
        path.display(),
        &commit[..7]
    )
}

#[test]
fn the_first_view() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");

    let (outcome, lines) = scratch.pass(&keeping(&["agentplot/flume"]));

    let view = view(&scratch);
    let tip = origin.tip("main");
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [
            "agentplot/flume: cloned from https://github.com/agentplot/flume.git".to_string(),
            made(&view, "main", &tip),
        ]
    );
    assert_eq!(head(&scratch, &view), tip);
    assert!(detached(&scratch, &view), "the view is on a branch");
    assert_eq!(
        scratch.git(
            &view,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"]
        ),
        scratch.clone_of("agentplot/flume").to_string_lossy()
    );
    assert_eq!(read(&view.join("README")), "a scratch repository\n");
    let bare = scratch.clone_of("agentplot/flume");
    assert_eq!(
        scratch.git(&bare, &["config", "boomdrive.view"]),
        view.to_string_lossy()
    );
    assert_eq!(
        scratch.git(&bare, &["rev-parse", "refs/boomdrive/view"]),
        tip
    );
}

#[test]
fn a_view_the_user_deleted() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    std::fs::remove_dir_all(scratch.home.join("Code")).expect("the repository root removed");

    let (outcome, lines) = scratch.pass(&config);

    let view = view(&scratch);
    let tip = origin.tip("main");
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [made(&view, "main", &tip)]);
    assert_eq!(head(&scratch, &view), tip);
    assert!(detached(&scratch, &view), "the view is on a branch");
    assert_eq!(read(&view.join("README")), "a scratch repository\n");
}

#[test]
fn a_folder_of_the_users() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    let view = view(&scratch);
    std::fs::create_dir_all(&view).expect("a folder of the user's");
    std::fs::write(view.join("notes"), "mine\n").expect("a file of the user's");
    let left = format!(
        "agentplot/flume: left: {} is not a worktree of the clone, so no view is made",
        view.display()
    );

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [
            "agentplot/flume: cloned from https://github.com/agentplot/flume.git".to_string(),
            left.clone(),
        ]
    );

    let commit = origin.commit("main", "README", "two\n");
    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    let mut said = moved(&commit, false);
    said.push(left);
    assert_eq!(lines, said);
    assert_eq!(entries(&view), ["notes"]);
    assert_eq!(read(&view.join("notes")), "mine\n");
    let bare = scratch.clone_of("agentplot/flume");
    assert_eq!(
        scratch.git(&bare, &["rev-parse", "refs/remotes/origin/main"]),
        commit
    );
    assert_eq!(
        scratch.git(&bare, &["worktree", "list", "--porcelain"]),
        format!("worktree {}\nbare", bare.display()),
        "a view was made elsewhere"
    );
}

#[test]
fn made_and_moved_detached() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    let view = view(&scratch);

    scratch.pass(&config);
    assert!(detached(&scratch, &view), "the view is made on a branch");
    assert_eq!(scratch.git(&view, &["branch", "--show-current"]), "");

    let commit = origin.commit("main", "README", "two\n");
    let (_, lines) = scratch.pass(&config);
    assert_eq!(lines, moved(&commit, true));
    assert_eq!(head(&scratch, &view), commit);
    assert!(detached(&scratch, &view), "the view is moved onto a branch");
    assert_eq!(scratch.git(&view, &["branch", "--show-current"]), "");
}

#[test]
fn origin_moves_on() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let commit = origin.commit("main", "README", "two\n");

    let (outcome, lines) = scratch.pass(&config);

    let view = view(&scratch);
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, moved(&commit, true));
    assert_eq!(head(&scratch, &view), commit);
    assert!(detached(&scratch, &view), "the view is on a branch");
    assert_eq!(read(&view.join("README")), "two\n");
    assert_eq!(
        scratch.git(
            &scratch.clone_of("agentplot/flume"),
            &["rev-parse", "refs/boomdrive/view"]
        ),
        commit
    );

    let (outcome, lines) = scratch.pass(&config);
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new(), "a view at origin's is moved");
}

/// The user moved it: a view the user detached at an older commit of
/// origin's is moved to origin's tip at the next pass, origin not having
/// moved, and again once it has.
#[test]
fn the_user_moved_it() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let c2 = origin.commit("main", "README", "two\n");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);

    scratch.git(&view, &["switch", "--quiet", "--detach", "HEAD~1"]);
    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, moved(&c2, true));
    assert_eq!(head(&scratch, &view), c2);

    scratch.git(&view, &["switch", "--quiet", "--detach", "HEAD~1"]);
    let c3 = origin.commit("main", "README", "three\n");
    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, moved(&c3, true));
    assert_eq!(head(&scratch, &view), c3);
    assert!(detached(&scratch, &view), "the view is on a branch");
}

/// Origin's main rewritten: a view where the runner put it, at a commit
/// that origin's `main` no longer holds, is moved to the new tip.
#[test]
fn origins_main_rewritten() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let first = origin.tip("main");
    let gone = origin.commit("main", "README", "two\n");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    assert_eq!(head(&scratch, &view), gone);
    let bare = scratch.forge.join("agentplot/flume.git");
    scratch.git(&bare, &["update-ref", "refs/heads/main", &first]);
    let tip = origin.commit("main", "README", "rewritten\n");
    assert!(!scratch.holds(&bare, &["merge-base", "--is-ancestor", &gone, &tip]));

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, moved(&tip, true));
    assert_eq!(head(&scratch, &view), tip);
    assert_eq!(read(&view.join("README")), "rewritten\n");
}

/// At a commit of the user's own: a clean, detached view at a commit that
/// origin's `main` does not hold is named left once and stays there.
#[test]
fn at_a_commit_of_the_users_own() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    let mine = commit_in_view(&scratch, &view, "notes", "mine\n");

    for (text, said) in [("two\n", vec![left(&view, &mine, 1)]), ("three\n", vec![])] {
        origin.commit("main", "README", text);
        let (outcome, lines) = scratch.pass(&config);

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, said);
        assert_eq!(head(&scratch, &view), mine);
        assert!(detached(&scratch, &view), "the view is on a branch");
        assert_eq!(read(&view.join("notes")), "mine\n");
    }
}

/// The scratch host's view of an origin of five commits, clean and
/// detached at one of them after the user ran `commands` there; the view
/// is named left where it stands, `count` behind, and the pass does not
/// fail. Gives the view.
fn left_under_way(scratch: &Scratch, commands: &[&[&str]], count: u64) -> PathBuf {
    let origin = scratch.origin("agentplot/flume");
    for text in ["two\n", "three\n", "four\n", "five\n"] {
        origin.commit("main", "README", text);
    }
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(scratch);
    for command in commands {
        scratch.git(&view, command);
    }
    let at = head(scratch, &view);
    assert!(detached(scratch, &view), "the view is on a branch");
    assert_eq!(scratch.git(&view, &["status", "--porcelain"]), "");
    assert!(scratch.holds(
        &view,
        &["merge-base", "--is-ancestor", "HEAD", "origin/main"]
    ));

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept, "{lines:#?}");
    assert_eq!(lines, [left(&view, &at, count)]);
    assert_eq!(head(scratch, &view), at);
    view
}

/// A bisect under way, in which `git switch` only warns: the view stays
/// at the commit the bisect chose, and the bisect goes on.
#[test]
fn a_bisect_under_way() {
    let scratch = Scratch::new();

    let view = left_under_way(&scratch, &[&["bisect", "start", "HEAD", "HEAD~4"]], 2);

    scratch.git(&view, &["bisect", "good"]);
}

/// A rebase under way, in which `git switch` refuses: the view stays
/// where the rebase stopped, and the rebase goes on.
#[test]
fn a_rebase_under_way() {
    let scratch = Scratch::new();

    let view = left_under_way(
        &scratch,
        &[
            &["switch", "--quiet", "--detach", "HEAD~1"],
            &[
                "-c",
                "sequence.editor=sed -i.before -e 1s/^pick/edit/",
                "rebase",
                "--quiet",
                "--interactive",
                "HEAD~2",
            ],
        ],
        2,
    );

    scratch.git(&view, &["rebase", "--continue"]);
}

/// A cherry-pick under way, which `git switch` refuses as it does in a
/// rebase: the view stays, and the pass does not fail.
#[test]
fn a_cherry_pick_under_way() {
    let scratch = Scratch::new();

    let view = left_under_way(
        &scratch,
        &[
            &["switch", "--quiet", "--detach", "HEAD~1"],
            &["update-ref", "CHERRY_PICK_HEAD", "HEAD"],
        ],
        1,
    );

    scratch.git(&view, &["cherry-pick", "--quit"]);
}

#[test]
fn an_uncommitted_change() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    let put = head(&scratch, &view);
    std::fs::write(view.join("README"), "mine\n").expect("a change in the view");
    origin.commit("main", "README", "two\n");

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [left(&view, &put, 1)]);
    assert_eq!(head(&scratch, &view), put);
    assert_eq!(read(&view.join("README")), "mine\n");

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new(), "a left view is named again");
    assert_eq!(head(&scratch, &view), put);
    assert_eq!(read(&view.join("README")), "mine\n");
}

#[test]
fn on_a_branch() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    let put = head(&scratch, &view);
    scratch.git(&view, &["switch", "--quiet", "--create", "mine"]);

    for (text, said) in [("two\n", vec![left(&view, &put, 1)]), ("three\n", vec![])] {
        origin.commit("main", "README", text);
        let (outcome, lines) = scratch.pass(&config);

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, said);
        assert_eq!(
            scratch.git(&view, &["symbolic-ref", "HEAD"]),
            "refs/heads/mine"
        );
        assert_eq!(head(&scratch, &view), put);
    }
}

#[test]
fn an_untracked_file() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    std::fs::write(view.join("notes"), "mine\n").expect("an untracked file");
    let commit = origin.commit("main", "README", "two\n");

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, moved(&commit, true));
    assert_eq!(head(&scratch, &view), commit);
    assert_eq!(read(&view.join("README")), "two\n");
    assert_eq!(read(&view.join("notes")), "mine\n");
}

#[test]
fn the_clone_is_not_under_the_repository_root() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");

    scratch.pass(&keeping(&["agentplot/flume"]));

    let root = scratch.home.join("Code");
    let view = view(&scratch);
    assert_eq!(entries(&root), ["agentplot"]);
    assert_eq!(entries(&root.join("agentplot")), ["flume"]);
    assert!(
        view.join(".git").is_file(),
        "the view holds a repository of its own"
    );
    assert_eq!(
        read(&view.join(".git")),
        format!(
            "gitdir: {}\n",
            scratch
                .clone_of("agentplot/flume")
                .join("worktrees/flume")
                .display()
        )
    );
    assert!(scratch
        .container("agentplot/flume")
        .starts_with(scratch.data()));
    assert!(!scratch.data().starts_with(&root));
}

#[test]
fn origins_default_is_not_main() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let trunk = origin.commit("trunk", "trunk", "one\n");
    origin.point_head("trunk");

    let (outcome, lines) = scratch.pass(&keeping(&["agentplot/flume"]));

    let view = view(&scratch);
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [
            "agentplot/flume: cloned from https://github.com/agentplot/flume.git".to_string(),
            made(&view, "trunk", &trunk),
        ]
    );
    assert_eq!(
        scratch.git(
            &scratch.clone_of("agentplot/flume"),
            &["symbolic-ref", "HEAD"]
        ),
        "refs/heads/trunk"
    );
    assert_eq!(head(&scratch, &view), trunk);
    assert!(detached(&scratch, &view), "the view is on a branch");
}

#[test]
fn an_empty_origin() {
    let scratch = Scratch::new();
    let origin = scratch.empty_origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);

    let (outcome, lines) = scratch.pass(&config);

    let view = view(&scratch);
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [
            "agentplot/flume: cloned from https://github.com/agentplot/flume.git",
            "agentplot/flume: origin names no default branch, so it has no view",
        ]
    );
    assert!(!scratch.home.join("Code").exists(), "a view was made");

    let (_, lines) = scratch.pass(&config);
    assert_eq!(
        lines,
        ["agentplot/flume: origin names no default branch, so it has no view"]
    );

    let commit = origin.commit("main", "README", "one\n");
    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [
            "agentplot/flume: HEAD names main, origin's default branch".to_string(),
            made(&view, "main", &commit),
        ]
    );
    assert_eq!(head(&scratch, &view), commit);
    assert!(detached(&scratch, &view), "the view is on a branch");
}

/// A configuration keeping `agentplot/flume` with the repository root
/// `~/src`.
fn in_src() -> String {
    format!(
        "repository_root = \"~/src\"\n{}",
        keeping(&["agentplot/flume"])
    )
}

/// `agentplot/flume`'s view under the repository root `~/src`.
fn src_view(scratch: &Scratch) -> PathBuf {
    scratch.home.join("src/agentplot/flume")
}

/// The worktrees of `agentplot/flume`'s clone other than itself.
fn worktrees(scratch: &Scratch) -> Vec<String> {
    let bare = scratch.clone_of("agentplot/flume");
    scratch
        .git(&bare, &["worktree", "list", "--porcelain"])
        .lines()
        .filter_map(|line| line.strip_prefix("worktree "))
        .filter(|path| Path::new(path) != bare)
        .map(str::to_string)
        .collect()
}

#[test]
fn a_new_root_the_old_view_clean() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    scratch.pass(&keeping(&["agentplot/flume"]));
    let old = view(&scratch);

    let (outcome, lines) = scratch.pass(&in_src());

    let new = src_view(&scratch);
    let tip = origin.tip("main");
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [
            format!("agentplot/flume: view removed from {}", old.display()),
            made(&new, "main", &tip),
        ]
    );
    assert!(!old.exists(), "the old view is left");
    assert_eq!(entries(&scratch.home.join("Code")), [] as [&str; 0]);
    assert_eq!(head(&scratch, &new), tip);
    assert!(detached(&scratch, &new), "the view is on a branch");
    assert_eq!(worktrees(&scratch), [new.to_string_lossy()]);
    assert_eq!(
        scratch.git(
            &scratch.clone_of("agentplot/flume"),
            &["config", "boomdrive.view"]
        ),
        new.to_string_lossy()
    );

    let (outcome, lines) = scratch.pass(&in_src());
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
}

/// The runner's clone, whose `main` is guarded as sluice guards a branch
/// it keeps and lags origin's, under a repository root that has changed:
/// the old view is removed and the new one made at origin's tip, and
/// nothing is written to the guarded branch.
#[test]
fn a_new_root_while_sluice_keeps_the_default_branch() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    scratch.pass(&keeping(&["agentplot/flume"]));
    let old = view(&scratch);
    let bare = scratch.clone_of("agentplot/flume");
    let put = scratch.git(&bare, &["rev-parse", "refs/boomdrive/view"]);
    let refused = scratch.guard(&bare, "main", false);
    let tip = origin.commit("main", "README", "two\n");

    let (outcome, lines) = scratch.pass(&in_src());

    let new = src_view(&scratch);
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [
            format!("agentplot/flume: view removed from {}", old.display()),
            made(&new, "main", &tip),
        ]
    );
    assert!(!old.exists(), "the old view is left");
    assert_eq!(head(&scratch, &new), tip);
    assert_eq!(worktrees(&scratch), [new.to_string_lossy()]);
    assert_eq!(scratch.git(&bare, &["rev-parse", "main"]), put);
    assert_eq!(
        std::fs::read_to_string(&refused).expect("the guard's file"),
        "",
        "the runner wrote to the guarded branch"
    );
}

#[test]
fn a_new_root_the_old_view_holding_work() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    scratch.pass(&keeping(&["agentplot/flume"]));
    let old = view(&scratch);
    let put = head(&scratch, &old);
    std::fs::write(old.join("README"), "mine\n").expect("a change in the view");
    let new = src_view(&scratch);
    let left = format!(
        "agentplot/flume: view left at {}, so none is made at {}: \
         held by the view's changes in 1 file",
        old.display(),
        new.display()
    );

    for _ in 0..2 {
        let (outcome, lines) = scratch.pass(&in_src());

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, std::slice::from_ref(&left));
        assert_eq!(head(&scratch, &old), put);
        assert_eq!(read(&old.join("README")), "mine\n");
        assert!(!new.exists(), "a view is made at the new root");
        assert!(!scratch.home.join("src").exists());
    }
}

#[test]
fn a_new_root_the_old_folder_replaced() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    scratch.pass(&keeping(&["agentplot/flume"]));
    let old = view(&scratch);
    std::fs::remove_dir_all(&old).expect("the old view removed");
    std::fs::create_dir_all(&old).expect("a folder of the user's");
    std::fs::write(old.join("notes"), "mine\n").expect("a file of the user's");

    let (outcome, lines) = scratch.pass(&in_src());

    let new = src_view(&scratch);
    let tip = origin.tip("main");
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [made(&new, "main", &tip)]);
    assert_eq!(entries(&old), ["notes"]);
    assert_eq!(read(&old.join("notes")), "mine\n");
    assert_eq!(head(&scratch, &new), tip);
    assert!(detached(&scratch, &new), "the view is on a branch");
    assert_eq!(
        scratch.git(
            &scratch.clone_of("agentplot/flume"),
            &["config", "boomdrive.view"]
        ),
        new.to_string_lossy()
    );

    let (outcome, lines) = scratch.pass(&in_src());
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
}

/// A new root, an owner's workspace from before: the old view is removed
/// and its owner's folder, holding a workspace an earlier runner kept
/// there, is left with it as it was.
#[test]
fn a_new_root_an_owners_workspace_from_before() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let asking = |root: &str| {
        format!(
            "code_workspaces = true\nrepository_root = \"{root}\"\n{}",
            keeping(&["agentplot/flume"])
        )
    };
    scratch.pass(&asking("~/Code"));
    let old = view(&scratch);
    let owner = scratch.home.join("Code/agentplot");
    let file = owner.join("agentplot.code-workspace");
    let before = "{\n\t\"folders\": [{\"path\": \"flume\"}],\n\t\"settings\": {}\n}\n";
    std::fs::write(&file, before).expect("an owner's workspace from before");
    assert_eq!(entries(&owner), ["agentplot.code-workspace", "flume"]);

    let (outcome, lines) = scratch.pass(&asking("~/src"));

    let new = src_view(&scratch);
    let tip = origin.tip("main");
    let new_file = scratch.home.join("src/home.code-workspace");
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [
            format!("agentplot/flume: view removed from {}", old.display()),
            made(&new, "main", &tip),
            format!(
                "boomdrive: workspace written at {}: agentplot/flume",
                new_file.display()
            ),
        ]
    );
    assert_eq!(entries(&owner), ["agentplot.code-workspace"]);
    assert_eq!(read(&file), before);
    assert_eq!(
        entries(&scratch.home.join("Code")),
        ["agentplot", "home.code-workspace"]
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&read(&new_file)).expect("JSON"),
        json!({"folders": [{"path": "agentplot/flume"}], "settings": {}})
    );
    assert!(new.is_dir());

    let (outcome, lines) = scratch.pass(&asking("~/src"));
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
}

/// Commits `text` at `file` in the view at `view`, on whatever its HEAD
/// names, as the user would, and gives the commit.
fn commit_in_view(scratch: &Scratch, view: &Path, file: &str, text: &str) -> String {
    std::fs::write(view.join(file), text).expect("a file of the user's");
    scratch.git(view, &["add", file]);
    scratch.git(view, &["commit", "--quiet", "-m", "the user's"]);
    head(scratch, view)
}

/// On a branch of the user's: the view on `mine` at the user's commit is
/// named left two commits behind, and stays on `mine` with that commit.
#[test]
fn on_a_branch_of_the_users() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    scratch.git(&view, &["switch", "--quiet", "--create", "mine"]);
    let mine = commit_in_view(&scratch, &view, "notes", "mine\n");
    origin.commit("main", "README", "two\n");
    origin.commit("main", "README", "three\n");

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [left(&view, &mine, 2)]);
    assert_eq!(
        scratch.git(&view, &["symbolic-ref", "HEAD"]),
        "refs/heads/mine"
    );
    assert_eq!(head(&scratch, &view), mine);
    assert_eq!(read(&view.join("notes")), "mine\n");
    assert_eq!(read(&view.join("README")), "a scratch repository\n");
}

/// Never recorded as the runner's: with no commit recorded, the view at a
/// commit of origin's is moved to origin's tip, and recorded there.
#[test]
fn never_recorded_as_the_runners() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    let bare = scratch.clone_of("agentplot/flume");
    scratch.git(&bare, &["update-ref", "-d", "refs/boomdrive/view"]);
    let tip = origin.commit("main", "README", "two\n");

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, moved(&tip, true));
    assert_eq!(head(&scratch, &view), tip);
    assert!(detached(&scratch, &view), "the view is on a branch");
    assert_eq!(
        scratch.git(&bare, &["rev-parse", "refs/boomdrive/view"]),
        tip
    );
}

/// Left with an uncommitted change: the view held where the runner put it
/// by a tracked change is named one commit behind, and the change is as
/// it was.
#[test]
fn left_with_an_uncommitted_change() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    let put = head(&scratch, &view);
    std::fs::write(view.join("README"), "mine\n").expect("a change in the view");
    origin.commit("main", "README", "two\n");

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [left(&view, &put, 1)]);
    assert_eq!(head(&scratch, &view), put);
    assert!(detached(&scratch, &view), "the view is on a branch");
    assert_eq!(read(&view.join("README")), "mine\n");
}

/// A view at origin's tip is not left: a branch of the user's at origin's
/// tip is said nothing of.
#[test]
fn a_view_at_origins_tip_is_not_left() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    let put = head(&scratch, &view);
    scratch.git(&view, &["switch", "--quiet", "--create", "mine"]);

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
    assert_eq!(
        scratch.git(&view, &["symbolic-ref", "HEAD"]),
        "refs/heads/mine"
    );
    assert_eq!(head(&scratch, &view), put);
}

/// Behind origin: the view the runner put at origin's tip `c2`, put by the
/// user on a branch at `c1`, is named in exactly its line and stays on the
/// branch at `c1`.
#[test]
fn behind_origin() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let c1 = origin.tip("main");
    origin.commit("main", "README", "two\n");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    scratch.git(&view, &["switch", "--quiet", "--create", "mine", "HEAD~1"]);

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [format!(
            "agentplot/flume: view left at {}, at {}, 1 commit behind origin/main",
            view.display(),
            &c1[..7]
        )]
    );
    assert_eq!(head(&scratch, &view), c1);
    assert_eq!(
        scratch.git(&view, &["symbolic-ref", "HEAD"]),
        "refs/heads/mine"
    );
    assert_eq!(read(&view.join("README")), "a scratch repository\n");
}

/// Ahead of origin: a commit of the user's on origin's tip is named
/// `0 commits behind origin/main`.
#[test]
fn ahead_of_origin() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    scratch.git(&view, &["switch", "--quiet", "--create", "mine"]);
    let mine = commit_in_view(&scratch, &view, "notes", "mine\n");

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        [format!(
            "agentplot/flume: view left at {}, at {}, 0 commits behind origin/main",
            view.display(),
            &mine[..7]
        )]
    );
    assert_eq!(
        scratch.git(&view, &["symbolic-ref", "HEAD"]),
        "refs/heads/mine"
    );
    assert_eq!(head(&scratch, &view), mine);
    assert_eq!(read(&view.join("notes")), "mine\n");
}

/// Origin moves on past a left view: a view named left on the user's
/// branch at `c1` is said nothing of at the next two passes, origin
/// gaining a commit before each.
#[test]
fn origin_moves_on_past_a_left_view() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let c1 = origin.tip("main");
    origin.commit("main", "README", "two\n");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    scratch.git(&view, &["switch", "--quiet", "--create", "mine", "HEAD~1"]);
    let (_, lines) = scratch.pass(&config);
    assert_eq!(lines, [left(&view, &c1, 1)]);

    for text in ["three\n", "four\n"] {
        origin.commit("main", "README", text);
        let (outcome, lines) = scratch.pass(&config);

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, Vec::<String>::new(), "a left view is named again");
        assert_eq!(head(&scratch, &view), c1);
        assert_eq!(read(&view.join("README")), "a scratch repository\n");
    }
}

/// Moved again by the user: a view named left at the user's commit `u1`,
/// in which the user then commits `u2`, is named left at `u2` once.
#[test]
fn moved_again_by_the_user() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    let u1 = commit_in_view(&scratch, &view, "notes", "one\n");
    origin.commit("main", "README", "two\n");
    let (_, lines) = scratch.pass(&config);
    assert_eq!(lines, [left(&view, &u1, 1)]);
    let u2 = commit_in_view(&scratch, &view, "notes", "two\n");

    for said in [vec![left(&view, &u2, 1)], vec![]] {
        let (outcome, lines) = scratch.pass(&config);

        assert_eq!(outcome, Outcome::Kept);
        assert_eq!(lines, said);
        assert_eq!(head(&scratch, &view), u2);
        assert!(detached(&scratch, &view), "the view is on a branch");
    }
}

/// Moved again by the runner: a view named left on the user's branch at
/// `c0`, then detached there by the user, is moved to origin's `c2` with
/// the move's line alone; on the branch again, it is named left again.
#[test]
fn moved_again_by_the_runner() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let c0 = origin.tip("main");
    origin.commit("main", "README", "two\n");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    scratch.git(&view, &["switch", "--quiet", "--create", "mine", &c0]);
    let (_, lines) = scratch.pass(&config);
    assert_eq!(lines, [left(&view, &c0, 1)]);
    let c2 = origin.commit("main", "README", "three\n");
    scratch.git(&view, &["switch", "--quiet", "--detach"]);

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, moved(&c2, true));
    assert_eq!(head(&scratch, &view), c2);

    scratch.git(&view, &["switch", "--quiet", "mine"]);
    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [left(&view, &c0, 2)]);
    assert_eq!(head(&scratch, &view), c0);
}

/// Put at origin's tip by the user: a view named left on the user's
/// branch, then put by the user at `origin/main`, newer than the runner
/// last put it, is said nothing of; once origin moves on, it is moved.
#[test]
fn put_at_origins_tip_by_the_user() {
    let scratch = Scratch::new();
    let origin = scratch.origin("agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    let view = view(&scratch);
    scratch.git(&view, &["switch", "--quiet", "--create", "mine"]);
    let mine = commit_in_view(&scratch, &view, "notes", "mine\n");
    let tip = origin.commit("main", "README", "two\n");
    let (_, lines) = scratch.pass(&config);
    assert_eq!(lines, [left(&view, &mine, 1)]);
    scratch.git(&view, &["switch", "--quiet", "--detach", "origin/main"]);
    assert_eq!(head(&scratch, &view), tip);

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
    assert_eq!(head(&scratch, &view), tip);

    let next = origin.commit("main", "README", "three\n");
    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, moved(&next, true));
    assert_eq!(head(&scratch, &view), next);
    assert!(detached(&scratch, &view), "the view is on a branch");
    assert_eq!(read(&view.join("README")), "three\n");
}
