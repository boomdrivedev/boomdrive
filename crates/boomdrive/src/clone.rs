//! A repository's clone: a bare repository in the runner's data
//! directory, in the bare-container layout Flume reads, carrying the
//! runner's record of it. It is made whole or not at all, fetched over
//! https and never by ssh, and its HEAD names origin's default branch.
//! Every branch is read at origin's tracking ref: the runner moves no
//! branch of the clone, whose own ref of a branch sluice keeps is sluice's
//! copy. git's own collection is off in it, `gc.auto` at `0` and
//! `maintenance.auto` at `false` in its own config, so no fetch, commit or
//! tool's call there starts one: the runner alone packs and prunes it
//! (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).

use crate::config::Address;
use crate::git::{self, At, Credential, Git, Words};
use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The key in a clone's own git config that records the address it was
/// made for, as written then.
const ADDRESS: &str = "boomdrive.address";

/// The key in a clone's own git config that records the drive the
/// configuration last named its repository under.
const DRIVE: &str = "boomdrive.drive";

/// The keys of a clone's own config that turn git's own collection off,
/// each with the type git reads it by and the value that turns it off:
/// `gc.auto` at `0` makes `git gc --auto` do nothing, and
/// `maintenance.auto` at `false` makes the `git maintenance run --auto` a
/// fetch or a commit runs after its work do nothing.
const COLLECTION_OFF: [(&str, &str, &str); 2] = [
    ("gc.auto", "int", "0"),
    ("maintenance.auto", "bool", "false"),
];

/// A clone of the runner's, as `find` finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The address it records, as written then.
    pub address: Address,
    /// Its container, `<data>/repositories/<owner>/<name>`.
    pub container: PathBuf,
    /// The drive it records, where it records one: the drive the
    /// configuration named its repository under when the runner last kept
    /// it.
    pub drive: Option<String>,
}

/// Where every clone is kept: `<data>/repositories`.
pub fn repositories(data: &Path) -> PathBuf {
    data.join("repositories")
}

/// The container of `address`'s clone, `<data>/repositories/<owner>/<name>`:
/// the directory `flume launch --repository` names.
pub fn container(data: &Path, address: &Address) -> PathBuf {
    repositories(data)
        .join(address.owner())
        .join(address.name())
}

/// The bare repository in `container`, `<container>/<name>.git`, by the
/// container's own folder name.
pub fn bare(container: &Path) -> PathBuf {
    let mut name = container.file_name().unwrap_or_default().to_os_string();
    name.push(".git");
    container.join(name)
}

/// The folder `address`'s clone is made in before it is renamed into
/// place, `<data>/repositories/<owner>/.<name>.partial`.
fn partial(data: &Path, address: &Address) -> PathBuf {
    repositories(data)
        .join(address.owner())
        .join(format!(".{}.partial", address.name()))
}

/// Whether `name` is a folder the runner makes clones in: `.<name>.partial`.
pub fn is_partial(name: &OsStr) -> bool {
    name.to_str().is_some_and(|name| {
        name.strip_prefix('.')
            .and_then(|name| name.strip_suffix(".partial"))
            .is_some_and(|name| !name.is_empty())
    })
}

/// origin's URL: GitHub's https address, which the host's git may
/// rewrite.
pub fn url(address: &Address) -> String {
    format!("https://github.com/{address}.git")
}

/// Why a clone was not made or fetched, or its origin not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The host's git would reach origin by ssh, at this URL, so nothing
    /// was fetched or read.
    Ssh(String),
    /// A git call failed, in git's words.
    Git(Words),
    /// The file system refused, in its words.
    Io(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Ssh(url) => write!(f, "git would fetch it by ssh, from {url}"),
            Failure::Git(words) => write!(f, "{words}"),
            Failure::Io(words) => f.write_str(words),
        }
    }
}

impl From<Words> for Failure {
    fn from(words: Words) -> Failure {
        Failure::Git(words)
    }
}

/// The runner's clones in `data`, each by the address it records, with
/// its container and the drive it records. A folder of
/// `repositories/<owner>/` is the runner's clone only when its bare
/// repository records an address and that address is the folder's own,
/// ignoring case; any other folder is not the runner's, a partial one
/// among them, and one that records its address under another name.
pub fn find(git: &Git, data: &Path) -> io::Result<Vec<Found>> {
    let mut clones = Vec::new();
    for owner in folders(&repositories(data))? {
        for container in folders(&owner)? {
            if let Some((address, drive)) = records(git, &container) {
                clones.push(Found {
                    address,
                    container,
                    drive,
                });
            }
        }
    }
    Ok(clones)
}

/// The folders in `dir`, by name, none where `dir` is missing. A link is
/// not followed.
fn folders(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut folders = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            folders.push(entry.path());
        }
    }
    folders.sort();
    Ok(folders)
}

/// The address `container` records as the runner's clone, where it is
/// one: its bare repository's `boomdrive.address`, naming the container's
/// own owner and name.
pub fn recorded(git: &Git, container: &Path) -> Option<Address> {
    records(git, container).map(|(address, _)| address)
}

/// The address the bare repository in `container` records under
/// `boomdrive.address`, where it parses and is not the container's own
/// owner and name, ignoring case: the folder holds a clone the runner
/// made of another repository, such as one that moved on GitHub. None
/// where it records none, or the call fails
/// (the-runner-reports-each-repository-it-leaves-and-why).
pub fn clone_of(git: &Git, container: &Path) -> Option<Address> {
    let read = read_records(git, container)?;
    (!read.own).then_some(read.address)
}

/// The runner's records of the clone in `container`, where it is one:
/// the address `recorded` gives, with the drive its bare repository's
/// `boomdrive.drive` names, where it names one.
fn records(git: &Git, container: &Path) -> Option<(Address, Option<String>)> {
    let read = read_records(git, container)?;
    read.own.then_some((read.address, read.drive))
}

/// What the bare repository in `container` records in its `boomdrive`
/// section, read in one call.
struct Records {
    /// The address it records, as written then.
    address: Address,
    /// The drive it records, where it records one.
    drive: Option<String>,
    /// Whether the address is the container's own owner and name,
    /// ignoring case.
    own: bool,
}

/// The [`Records`] of the bare repository in `container`, read in one
/// call, of the `boomdrive` section: none where it records no address
/// that parses, or the call fails.
fn read_records(git: &Git, container: &Path) -> Option<Records> {
    let said = git
        .ask(
            At::GitDir(&bare(container)),
            ["config", "--local", "-z", "--get-regexp", r"^boomdrive\."],
        )
        .ok()??;
    let value = |key: &str| {
        said.split('\0')
            .filter_map(|entry| entry.split_once('\n'))
            .filter(|(named, _)| *named == key)
            .map(|(_, value)| value)
            .next_back()
    };
    let address = Address::parse(value(ADDRESS)?.trim()).ok()?;
    let is = |part: Option<&OsStr>, written: &str| {
        part.and_then(OsStr::to_str)
            .is_some_and(|part| part.eq_ignore_ascii_case(written))
    };
    let owner = container.parent().and_then(Path::file_name);
    let drive = value(DRIVE).map(str::to_string);
    let own = is(container.file_name(), address.name()) && is(owner, address.owner());
    Some(Records {
        address,
        drive,
        own,
    })
}

/// Records in `bare` that the configuration names its repository under
/// `drive`.
pub fn record_drive(git: &Git, bare: &Path, drive: &str) -> Result<(), Words> {
    git.run(At::GitDir(bare), ["config", "--local", DRIVE, drive])?;
    Ok(())
}

/// Turns git's own collection off in `bare`, a clone the runner made
/// before: each key that turns it off is read from the clone's own config
/// by its type, `--type=int` or `--type=bool`, and written by `git config
/// --local` only where it is missing or reads otherwise, so `no` reads as
/// `false` and a clone already off is not written, its `config.lock` not
/// taken. A value git cannot read by its type reads otherwise. Gives git's
/// words where a write fails.
pub fn turn_collection_off(git: &Git, bare: &Path) -> Result<(), Words> {
    let at = At::GitDir(bare);
    for (key, kind, off) in COLLECTION_OFF {
        let read = git.ask(
            at,
            ["config", "--local", &format!("--type={kind}"), "--get", key],
        );
        if matches!(read, Ok(Some(said)) if said.trim() == off) {
            continue;
        }
        git.run(at, ["config", "--local", key, off])?;
    }
    Ok(())
}

/// Makes `address`'s clone in `data` and gives its container. git's own
/// collection is off in it from before its first fetch. It is made in
/// `.<name>.partial` beside the container, any such folder left by an
/// earlier run removed first, and renamed into place once its first fetch
/// is in. A step that fails removes the partial folder, and the owner's
/// folder where that leaves it empty, so a failed clone leaves nothing in
/// the data directory. Its first fetch is given `credential`.
pub fn make(
    git: &Git,
    data: &Path,
    address: &Address,
    credential: &Credential,
) -> Result<PathBuf, Failure> {
    let container = container(data, address);
    let partial = partial(data, address);
    if recorded(git, &partial).is_some() {
        return Err(Failure::Io(format!(
            "{} is another repository's clone",
            partial.display()
        )));
    }
    if partial.symlink_metadata().is_ok() {
        fs::remove_dir_all(&partial).map_err(|error| io_failure(&partial, error))?;
    }
    let made = make_in(git, &partial, &container, address, credential);
    if made.is_err() {
        let _ = fs::remove_dir_all(&partial);
        if let Some(owner) = partial.parent() {
            let _ = fs::remove_dir(owner);
        }
    }
    made.map(|()| container)
}

/// The clone made in `partial`, a bare repository with its own keys, its
/// first fetch and its HEAD at origin's default, then renamed to
/// `container`: the clone's own keys, git's own collection turned off
/// among them, are set before its first fetch.
fn make_in(
    git: &Git,
    partial: &Path,
    container: &Path,
    address: &Address,
    credential: &Credential,
) -> Result<(), Failure> {
    fs::create_dir_all(partial).map_err(|error| io_failure(partial, error))?;
    let name = format!("{}.git", address.name());
    git.run(At::Dir(partial), ["init", "--quiet", "--bare", &name])?;
    let bare = partial.join(&name);
    for (key, value) in [
        ("remote.origin.url", url(address)),
        (
            "remote.origin.fetch",
            "+refs/heads/*:refs/remotes/origin/*".to_string(),
        ),
        ("remote.origin.followRemoteHEAD", "always".to_string()),
        (ADDRESS, address.to_string()),
    ]
    .into_iter()
    .chain(
        COLLECTION_OFF
            .into_iter()
            .map(|(key, _, value)| (key, value.to_string())),
    ) {
        git.run(At::GitDir(&bare), ["config", key, &value])?;
    }
    fetch(git, &bare, credential)?;
    if let Some(default) = default_of(git, &bare)? {
        settle_head(git, &bare, &default)?;
    }
    let gitfile = partial.join(".git");
    fs::write(&gitfile, format!("gitdir: ./{name}\n"))
        .map_err(|error| io_failure(&gitfile, error))?;
    if container.symlink_metadata().is_ok() {
        return Err(Failure::Io(format!(
            "{} appeared while the clone was made",
            container.display()
        )));
    }
    fs::rename(partial, container).map_err(|error| io_failure(container, error))
}

fn io_failure(path: &Path, error: io::Error) -> Failure {
    Failure::Io(format!("{}: {error}", path.display()))
}

/// Fetches `bare` from origin: `fetch --prune --quiet origin`, which
/// prunes the branches origin deleted and, by
/// `remote.origin.followRemoteHEAD`, keeps `origin/HEAD` at origin's
/// default. No fetch is run where the host's git would reach origin by
/// ssh. The fetch is a call to a remote, stopped at its git's limit with
/// everything it started, and fails then naming its command, `origin` and
/// the limit. It is given `credential`: the host's own helpers, the App's
/// token alone, or no credential.
pub fn fetch(git: &Git, bare: &Path, credential: &Credential) -> Result<(), Failure> {
    not_by_ssh(git, bare)?;
    git.call_remote(
        At::GitDir(bare),
        "origin",
        ["fetch", "--prune", "--quiet", "origin"],
        credential,
    )?;
    Ok(())
}

/// Refused where the host's git would reach `bare`'s origin by ssh.
fn not_by_ssh(git: &Git, bare: &Path) -> Result<(), Failure> {
    let url = git.run(At::GitDir(bare), ["ls-remote", "--get-url", "origin"])?;
    let url = url.trim();
    if git::is_ssh(url) {
        return Err(Failure::Ssh(url.to_string()));
    }
    Ok(())
}

/// origin's default branch, as the last fetch left `origin/HEAD` naming
/// it: none where origin names none, or names a branch the fetch did not
/// bring.
pub fn default_of(git: &Git, bare: &Path) -> Result<Option<String>, Words> {
    let Some(head) = git.ask(
        At::GitDir(bare),
        ["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"],
    )?
    else {
        return Ok(None);
    };
    let Some(branch) = head.trim().strip_prefix("refs/remotes/origin/") else {
        return Ok(None);
    };
    let brought = git
        .ask(
            At::GitDir(bare),
            [
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("refs/remotes/origin/{branch}^{{commit}}"),
            ],
        )?
        .is_some();
    Ok(brought.then(|| branch.to_string()))
}

/// Points the clone's HEAD at `default`, origin's default branch, where it
/// names another, and creates that branch at origin's tip where the clone
/// lacks it, so HEAD names a commit. A branch the clone has is never
/// moved: a creation is the one write sluice's protection passes. Says
/// whether it did either.
pub fn settle_head(git: &Git, bare: &Path, default: &str) -> Result<bool, Words> {
    let branch = format!("refs/heads/{default}");
    let at = At::GitDir(bare);
    let lacked = git
        .ask(at, ["rev-parse", "--verify", "--quiet", &branch])?
        .is_none();
    if lacked {
        let tip = format!("refs/remotes/origin/{default}");
        git.run(at, ["update-ref", &branch, &tip, ""])?;
    }
    let head = git.ask(at, ["symbolic-ref", "--quiet", "HEAD"])?;
    let pointed = head.as_deref().map(str::trim) != Some(branch.as_str());
    if pointed {
        git.run(at, ["symbolic-ref", "HEAD", &branch])?;
    }
    Ok(lacked || pointed)
}

/// The most loose objects a clone holds before a keeping pass packs it:
/// git's own default for `gc.auto`, the bound at which git's collection
/// would have started.
pub const LOOSE_BOUND: u64 = 6_700;

/// The most packs a clone holds before a keeping pass packs it: git's own
/// default for `gc.autoPackLimit`, the bound at which git's collection
/// would have started.
pub const PACK_BOUND: u64 = 50;

/// What a clone holds, as `git count-objects -v` counts it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    /// Its loose objects, `count`.
    pub loose: u64,
    /// Its packs, `packs`.
    pub packs: u64,
}

/// What the clone `bare` holds, read from `git count-objects -v`'s `count`
/// and `packs`.
pub fn counts(git: &Git, bare: &Path) -> Result<Counts, Words> {
    let said = git.run(At::GitDir(bare), ["count-objects", "-v"])?;
    read_counts(&said).ok_or_else(|| {
        Words(format!(
            "git count-objects -v gave no count or packs: {said}"
        ))
    })
}

/// The counts `count-objects -v` gives in `said`, one `<key>: <value>` a
/// line, where it gives both.
fn read_counts(said: &str) -> Option<Counts> {
    let value = |key: &str| {
        said.lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(named, _)| named.trim() == key)
            .and_then(|(_, value)| value.trim().parse().ok())
    };
    Some(Counts {
        loose: value("count")?,
        packs: value("packs")?,
    })
}

/// Whether a clone holding `counts` has come to its occasion, and a
/// keeping pass packs it: more than [`LOOSE_BOUND`] loose objects or more
/// than [`PACK_BOUND`] packs.
pub fn is_occasion(counts: Counts) -> bool {
    counts.loose > LOOSE_BOUND || counts.packs > PACK_BOUND
}

/// How long an object nothing of a clone reaches is kept after it was
/// written: git's own `gc.pruneExpire`, two weeks.
const CUTOFF: &str = "2.weeks.ago";

/// Packs the clone `bare` whole, at its occasion, by three of git's
/// commands, none a call to a remote, so each runs to its end:
/// `git repack -q -d -l --cruft --cruft-expiration=2.weeks.ago`, which
/// puts what the clone reaches, by every ref, ref's log, and worktree's
/// HEAD and index, into one pack, and what it does not reach but was
/// written within two weeks into a cruft pack; `git prune
/// --expire=2.weeks.ago`, which drops the loose objects nothing reaches
/// that were written before; and `git commit-graph write --reachable`.
/// None packs a ref, expires a ref's log or prunes a worktree. The first
/// that fails ends the pack with git's words, and no later one runs.
pub fn pack(git: &Git, bare: &Path) -> Result<(), Words> {
    let at = At::GitDir(bare);
    let cruft_expiration = format!("--cruft-expiration={CUTOFF}");
    git.run(
        at,
        ["repack", "-q", "-d", "-l", "--cruft", &cruft_expiration],
    )?;
    git.run(at, ["prune", &format!("--expire={CUTOFF}")])?;
    git.run(at, ["commit-graph", "write", "--reachable"])?;
    Ok(())
}

/// A worktree of a clone, as `worktree list --porcelain` names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worktree {
    /// Its folder.
    pub path: PathBuf,
    /// The branch it has checked out, `refs/heads/…`, where it is on one.
    pub branch: Option<String>,
    /// Whether it is the bare repository itself.
    pub bare: bool,
}

/// The worktrees of `bare`, the bare repository itself first.
pub fn worktrees(git: &Git, bare: &Path) -> Result<Vec<Worktree>, Words> {
    let listed = git.run(At::GitDir(bare), ["worktree", "list", "--porcelain", "-z"])?;
    Ok(read_worktrees(&listed))
}

/// The worktrees `worktree list --porcelain -z` lists in `listed`: each
/// field ends in NUL, and each worktree in an empty field.
fn read_worktrees(listed: &str) -> Vec<Worktree> {
    let mut worktrees = Vec::new();
    let mut fields = listed.split('\0').peekable();
    while fields.peek().is_some() {
        let mut worktree: Option<Worktree> = None;
        for field in fields.by_ref() {
            if field.is_empty() {
                break;
            }
            let (key, value) = field.split_once(' ').unwrap_or((field, ""));
            match (key, worktree.as_mut()) {
                ("worktree", _) => {
                    worktree = Some(Worktree {
                        path: PathBuf::from(value),
                        branch: None,
                        bare: false,
                    })
                }
                ("branch", Some(worktree)) => worktree.branch = Some(value.to_string()),
                ("bare", Some(worktree)) => worktree.bare = true,
                _ => {}
            }
        }
        worktrees.extend(worktree);
    }
    worktrees
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    #[test]
    fn a_clones_paths() {
        let data = Path::new("/d/boomdrive");
        let flume = address("agentplot/flume");
        let container = container(data, &flume);
        assert_eq!(
            container,
            Path::new("/d/boomdrive/repositories/agentplot/flume")
        );
        assert_eq!(
            bare(&container),
            Path::new("/d/boomdrive/repositories/agentplot/flume/flume.git")
        );
        assert_eq!(
            partial(data, &flume),
            Path::new("/d/boomdrive/repositories/agentplot/.flume.partial")
        );
        assert_eq!(url(&flume), "https://github.com/agentplot/flume.git");
    }

    #[test]
    fn partial_folders() {
        assert!(is_partial(OsStr::new(".flume.partial")));
        assert!(is_partial(OsStr::new("..github.partial")));
        for name in ["flume", ".partial", "..partial", ".github", "flume.partial"] {
            assert!(!is_partial(OsStr::new(name)), "{name}");
        }
    }

    #[test]
    fn an_occasion_comes_past_either_bound() {
        let held = |loose, packs| Counts { loose, packs };
        assert!(!is_occasion(held(0, 0)));
        assert!(!is_occasion(held(6_700, 50)));
        assert!(is_occasion(held(6_701, 0)));
        assert!(is_occasion(held(6_701, 50)));
        assert!(is_occasion(held(0, 51)));
        assert!(is_occasion(held(6_700, 51)));
        assert_eq!(
            read_counts(
                "count: 7003\nsize: 28012\nin-pack: 3\npacks: 1\nsize-pack: 1\n\
                 prune-packable: 0\ngarbage: 0\nsize-garbage: 0\n"
            ),
            Some(held(7_003, 1))
        );
        assert_eq!(read_counts("count: 1\n"), None);
    }

    #[test]
    fn worktrees_listed() {
        let listed = "worktree /d/r.git\0bare\0\0\
                      worktree /w/one\0HEAD 1a2b\0branch refs/heads/main\0\0\
                      worktree /w/two\0HEAD 3c4d\0detached\0prunable gone\0\0";
        assert_eq!(
            read_worktrees(listed),
            [
                Worktree {
                    path: PathBuf::from("/d/r.git"),
                    branch: None,
                    bare: true,
                },
                Worktree {
                    path: PathBuf::from("/w/one"),
                    branch: Some("refs/heads/main".to_string()),
                    bare: false,
                },
                Worktree {
                    path: PathBuf::from("/w/two"),
                    branch: None,
                    bare: false,
                },
            ]
        );
        assert_eq!(read_worktrees(""), []);
    }
}
