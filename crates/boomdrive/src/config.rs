//! The runner's configuration, read at every pass: TOML naming the
//! accounts a host serves, each account's drives and each drive's
//! repositories by their GitHub address, the root their views are kept
//! under, how often they are fetched, whether each drive has a VS Code
//! workspace, and the control planes whose work it carries, each account
//! naming its own
//! (`each-account-takes-its-work-from-the-control-plane-it-names`), each
//! key named for what it holds. A refusal names the file, the line and the
//! key or entry. It is built from what is wrong and never from the file's
//! text around it, a value put there by mistake among it
//! (`no-credential-in-the-repository`).
//!
//! The configuration has two layers, in Flume's words: the managed layer,
//! the file `--config` names or `config.toml`, and the local layer,
//! `config.local.toml` in the runner's own configuration directory, read
//! over it. The local layer sets only each drive's `repositories`, which
//! add to the managed layer's, each drive's `cloud_id`, on a drive the
//! managed layer names under the same account, replacing the managed
//! layer's, and in a control plane's table the keys its implementation
//! lists, each replacing the managed layer's whole; a key
//! the managed layer's `pin` holds is passed over. A local file that sets
//! any other key, is not TOML, or holds a value the runner's reading or
//! the implementation's refuses, is not taken at all, and the managed
//! layer is read alone.
//!
//! `[forge]` names the Boomdrive App whose key the runner holds, on a
//! host whose control plane does not hold it: `app_id`, the App's id, and
//! `key_file`, the path of its private key, absolute or beneath `~/` and
//! outside the Nix store, which every user reads. The file holds where
//! the key is kept and never the key, which is read at each mint and not
//! with the configuration. Beside a control plane that holds the App,
//! `[forge]` is refused, and the local layer may not set it.

use crate::planes;
use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::Duration;
use toml::de::{DeString, DeTable, DeValue};
use toml::{Spanned, Table, Value};

/// The configuration as a pass reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The root each repository's view is kept under, at
    /// `<repository_root>/<owner>/<name>`.
    pub repository_root: PathBuf,
    /// How often every repository is fetched.
    pub fetch_interval: Duration,
    /// Whether each drive has a VS Code workspace at the repository
    /// root, `<repository_root>/<drive>.code-workspace`: false where the
    /// file names none.
    pub code_workspaces: bool,
    /// Each account the host serves, in the file's order, its drives
    /// holding the repositories it keeps.
    pub accounts: Vec<Account>,
    /// `[control_plane]`, where the file holds it: the table of each
    /// control plane an account names. Read at every pass, it is taken
    /// when the runner starts.
    pub control_plane: Option<ControlPlaneTable>,
    /// `[forge]`, the Boomdrive App whose key the runner holds, where the
    /// file names it: none where it does not, and every fetch goes
    /// through the host's own credential helper.
    pub forge: Option<ForgeApp>,
    /// `inboxes`: each inbox this host keeps, by the name millpond's host
    /// configuration gives it, whose `millpond tick` each pass runs once
    /// at its end: none where the file names none.
    pub inboxes: Vec<String>,
    /// How the local layer was read: none where there is no local file.
    pub local: LocalLayer,
    /// The drives that only the host's attachments give, each a drive in
    /// the cloud that no drive of the accounts names, kept for the
    /// repositories registered to it, after every drive of the accounts,
    /// in order of its id: none where the files are read alone
    /// (`a-connected-host-clones-each-repository-registered-to-its-drives`).
    pub attached_drives: Vec<Drive>,
    /// How the registered layer was read over the files: `Unread` where
    /// the files are read alone.
    pub registered: RegisteredLayer,
}

/// How the registered layer, the repositories that the host's
/// attachments register to each drive, was read over the configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisteredLayer {
    /// The files were read alone, with no registered layer over them.
    Unread,
    /// Every `host.toml` of the accounts folder was read.
    Read,
    /// The layer was read, but each of `files` did not read, each with
    /// why: what it registers may be missing, so nothing is let go.
    NotRead { files: Vec<(PathBuf, String)> },
}

/// How the local layer was read, in the words of Flume's own reading of
/// its layers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalLayer {
    /// There is no local file: the managed layer is read alone.
    NoFile,
    /// The local layer was read over the managed one, each key the
    /// managed layer's `pin` holds passed over.
    Taken { passed_over: Vec<PinnedKey> },
    /// The local file was not taken, and the managed layer is read
    /// alone: it sets each of `keys`, which the local layer may not set,
    /// each by its dotted path, or it holds `fault`, which names the file.
    NotTaken {
        keys: Vec<String>,
        fault: Option<String>,
    },
}

/// A key the local layer sets that the managed layer's `pin` holds, passed
/// over: the key by its dotted path, and the pin holding it as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedKey {
    pub key: String,
    pub pin: String,
}

impl Config {
    /// Each repository the host keeps, every drive's in the order of
    /// [`Config::drives`], each drive's [`Drive::kept`] in turn.
    pub fn repositories(&self) -> impl Iterator<Item = &Address> {
        self.drives().flat_map(Drive::kept)
    }

    /// Each drive of every account, in the file's order: the drives of
    /// the configuration alone.
    pub fn configured_drives(&self) -> impl Iterator<Item = &Drive> {
        self.accounts.iter().flat_map(|account| &account.drives)
    }

    /// Each drive the host keeps: the configuration's, in the file's
    /// order, then those only the attachments give.
    pub fn drives(&self) -> impl Iterator<Item = &Drive> {
        self.configured_drives().chain(&self.attached_drives)
    }

    /// The drive that keeps `address`, compared without case as an
    /// address is.
    pub fn drive_of(&self, address: &Address) -> Option<&Drive> {
        self.drives()
            .find(|drive| drive.kept().any(|kept| kept == address))
    }
}

/// An account the host serves, `[accounts.<name>]`: what a runner enrolls
/// with a control plane, and its drives.
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    /// The account's name, as the file's key writes it.
    pub name: String,
    /// `control_plane`: the word of the implementation whose control plane
    /// serves the account, whose table `[control_plane]` holds; none where
    /// no control plane serves it
    /// (`each-account-takes-its-work-from-the-control-plane-it-names`).
    pub control_plane: Option<String>,
    /// Each of the account's drives, in the file's order.
    pub drives: Vec<Drive>,
}

/// One account's body of work, `[accounts.<account>.drives.<name>]`: the
/// repositories it keeps, and the drive in the cloud it names. Its stream
/// and its branch of the account's crew state are other tools'
/// configuration, never the runner's.
#[derive(Clone, Debug, PartialEq)]
pub struct Drive {
    /// The drive's name, as the file's key writes it.
    pub name: String,
    /// Each repository the drive keeps, in the file's order.
    pub repositories: Vec<Address>,
    /// `cloud_id`: the id of the drive's drive in the cloud, as
    /// `host.toml` names it, a string that is not empty; none where the
    /// drive names no drive in the cloud. Each launch in one of its
    /// repositories names it where an attachment of the host names it
    /// (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).
    pub cloud_id: Option<String>,
    /// Each repository it keeps for the registered layer beyond its own
    /// `repositories`, in order of address: none where the files are read
    /// alone.
    pub registered: Vec<Address>,
    /// The id of the drive in the cloud it takes from the registered layer,
    /// where it names no `cloud_id`: the one that registers more of its own
    /// repositories than every other. None where the files are read alone.
    pub registered_cloud_id: Option<String>,
    /// The ids of the drives in the cloud that tie for it, in order, where
    /// it names no `cloud_id` and two or more register as many of its own
    /// repositories, and none registers more: it then takes none. Empty
    /// where the files are read alone.
    pub tied: Vec<String>,
}

impl Drive {
    /// The drive in the cloud the drive names: its `cloud_id`, else the one
    /// it takes from the registered layer; none where it names none and
    /// takes none
    /// (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).
    pub fn cloud(&self) -> Option<&str> {
        self.cloud_id
            .as_deref()
            .or(self.registered_cloud_id.as_deref())
    }

    /// Each repository the drive keeps: its own `repositories`, then those
    /// it keeps for the registered layer.
    pub fn kept(&self) -> impl Iterator<Item = &Address> {
        self.repositories.iter().chain(&self.registered)
    }
}

/// `[control_plane]`: how often each part makes a control pass, and the
/// table of each control plane an account names, each handed whole to its
/// implementation.
#[derive(Clone, Debug, PartialEq)]
pub struct ControlPlaneTable {
    /// How often a control pass is made.
    pub poll_interval: Duration,
    /// Each implementation's own table, `[control_plane.<type>]`, by its
    /// word, in the file's order, its keys the implementation's own, which
    /// no code outside it names.
    pub implementations: Vec<(String, Table)>,
}

impl ControlPlaneTable {
    /// The table of the implementation whose word is `word`, none where
    /// the file holds none.
    pub fn table(&self, word: &str) -> Option<&Table> {
        self.implementations
            .iter()
            .find(|(named, _)| named == word)
            .map(|(_, table)| table)
    }

    /// The table of the implementation whose word is `word`, to set.
    fn table_mut(&mut self, word: &str) -> Option<&mut Table> {
        self.implementations
            .iter_mut()
            .find(|(named, _)| named == word)
            .map(|(_, table)| table)
    }
}

/// `[forge]`: the Boomdrive App the runner holds the key of, and mints
/// every tool's forge token from, on a host whose control plane does not
/// hold the App.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ForgeApp {
    /// `app_id`: the App's id, which a mint's JWT names.
    pub app_id: u64,
    /// `key_file`: where the App's private key is kept on the host,
    /// outside the Nix store, `~/` expanded against the home. It is read
    /// at each mint, never with the configuration.
    pub key_file: PathBuf,
}

/// The keys `[forge]` holds, each required.
const FORGE_KEYS: [&str; 2] = ["app_id", "key_file"];

/// The Nix store, which every user of the host reads.
const NIX_STORE: &str = "/nix/store";

/// The keys of `HELD_ELSEWHERE` that name what is each host's Flume
/// configuration, refused with its words in an account or a drive too.
const FLUMES: [&str; 5] = ["stream", "streams", "kind", "kinds", "kinds_file"];

/// The fetch interval where the file names none.
const FETCH_INTERVAL: Duration = Duration::from_secs(2 * 60);

/// The poll interval where `[control_plane]` names none.
const POLL_INTERVAL: Duration = Duration::from_secs(60);

/// Keys the runner does not read that a host's file may hold at its top,
/// each with what its refusal adds: the key that holds it now, or whose
/// configuration it is.
const HELD_ELSEWHERE: [(&str, &str); 8] = [
    ("views", "`repository_root` holds it now"),
    ("fetch_every", "`fetch_interval` holds it now"),
    (
        "repositories",
        "`accounts` holds it now, each repository named under its drive",
    ),
    ("stream", "streams are Flume's host configuration"),
    ("streams", "streams are Flume's host configuration"),
    ("kind", "kinds are Flume's host configuration"),
    ("kinds", "kinds are Flume's host configuration"),
    ("kinds_file", "kinds are Flume's host configuration"),
];

/// A repository's GitHub address, `owner/name`, kept as written and
/// compared without case, as GitHub compares it.
#[derive(Clone, Debug)]
pub struct Address {
    owner: String,
    name: String,
}

impl Address {
    /// The address `text` writes, or the rule it breaks.
    pub fn parse(text: &str) -> Result<Address, &'static str> {
        let (owner, name) = text.split_once('/').ok_or("an address is `owner/name`")?;
        let inner_hyphens = !owner.starts_with('-') && !owner.ends_with('-');
        if owner.is_empty()
            || !inner_hyphens
            || !owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err("an owner is letters, digits and inner hyphens");
        }
        if name.is_empty()
            || name == "."
            || name == ".."
            || name.to_ascii_lowercase().ends_with(".git")
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err("a name is letters, digits, `-`, `_` and `.`, \
                        and is not `.` or `..` and does not end in `.git`");
        }
        Ok(Address {
            owner: owner.to_string(),
            name: name.to_string(),
        })
    }

    /// The owner, as written.
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The repository's name, as written.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl PartialEq for Address {
    fn eq(&self, other: &Address) -> bool {
        self.owner.eq_ignore_ascii_case(&other.owner) && self.name.eq_ignore_ascii_case(&other.name)
    }
}

impl Eq for Address {}

impl Hash for Address {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.owner.to_ascii_lowercase().hash(state);
        self.name.to_ascii_lowercase().hash(state);
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

/// How often something is done: `<n>s`, `<n>m` or `<n>h`, with `n` above
/// zero, the form flume's `--stall-after` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval(Duration);

impl Interval {
    /// The interval `text` writes, or none where it is not one.
    pub fn parse(text: &str) -> Option<Interval> {
        let (count, unit) = [("s", 1), ("m", 60), ("h", 60 * 60)]
            .into_iter()
            .find_map(|(suffix, unit)| Some((text.strip_suffix(suffix)?, unit)))?;
        if count.is_empty() || !count.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let seconds = count.parse::<u64>().ok()?.checked_mul(unit)?;
        (seconds > 0).then(|| Interval(Duration::from_secs(seconds)))
    }

    /// The interval as a duration.
    pub fn duration(self) -> Duration {
        self.0
    }
}

/// The file as written, each value with where it stands. A key not named
/// here is refused, so a misspelt key never silently does nothing and the
/// file has no place for a credential.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    repository_root: Option<Spanned<Value>>,
    fetch_interval: Option<Spanned<Value>>,
    code_workspaces: Option<Spanned<Value>>,
    /// Read from the document's own tree, which keeps where each key of
    /// it stands (`accounts`).
    accounts: Option<IgnoredAny>,
    /// Read from the document's own tree, as `accounts` is (`forge`).
    forge: Option<IgnoredAny>,
    inboxes: Option<Spanned<Value>>,
    #[serde(default, deserialize_with = "table")]
    control_plane: Option<Keys>,
    #[serde(default, deserialize_with = "pin_list")]
    pin: Option<Spanned<Entries>>,
}

/// A list as written, each entry with where it stands.
type Entries = Vec<Spanned<Value>>;

/// A table as written, each key and value with where it stands.
type Keys = BTreeMap<Spanned<String>, Spanned<Value>>;

/// `control_plane`, refused by its key where it is not a table.
fn table<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Keys>, D::Error> {
    Option::deserialize(deserializer)
        .map_err(|_| serde::de::Error::custom("`control_plane` is not a table"))
}

/// `pin`, refused by its key where it is not a list.
fn pin_list<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Spanned<Entries>>, D::Error> {
    Option::deserialize(deserializer)
        .map_err(|_| serde::de::Error::custom("`pin` is not a list of dotted keys"))
}

/// A pin of the managed layer's: its words as written, and the path of
/// keys they name.
struct Pin {
    written: String,
    path: Vec<String>,
}

/// A file's text, for its refusals: each names the file, and the line
/// where it has one.
struct Source<'a> {
    text: &'a str,
    file: &'a Path,
}

impl Source<'_> {
    /// The line the byte `at` stands on.
    fn line(&self, at: usize) -> usize {
        self.text.as_bytes()[..at.min(self.text.len())]
            .iter()
            .filter(|&&b| b == b'\n')
            .count()
            + 1
    }

    /// `words`, of what stands at `at`.
    fn refuse(&self, at: usize, words: String) -> String {
        format!("{}:{}: {words}", self.file.display(), self.line(at))
    }

    /// TOML's `error`, by its message and never the text it quotes.
    fn broken(&self, error: toml::de::Error) -> String {
        match error.span() {
            Some(span) => self.refuse(span.start, error.message().to_string()),
            None => format!("{}: {}", self.file.display(), error.message()),
        }
    }
}

/// Reads the configuration file `file` alone, with `~` as `home`: the
/// managed layer with no local one over it, as the modules' files are
/// read. A file that cannot be read is refused, naming it.
pub fn read(file: &Path, home: &Path) -> Result<Config, String> {
    let text =
        std::fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()))?;
    parse(&text, file, home)
}

/// Reads the configuration in `text`, the file `file`'s, with `~` as
/// `home`, as the managed layer with no local one over it.
pub fn parse(text: &str, file: &Path, home: &Path) -> Result<Config, String> {
    parse_managed(text, file, home).map(|(config, _)| config)
}

/// The local layer's file, `config.local.toml`, in the directory of the
/// default configuration file, whatever `--config` names:
/// `$XDG_CONFIG_HOME/boomdrive/`, else `~/.config/boomdrive/`.
pub fn local_path(env: &Env) -> PathBuf {
    config_path(None, env).with_file_name("config.local.toml")
}

/// Reads the managed layer, the file `managed`, and the local layer, the
/// file `local`, over it, with `~` as `home`. A managed file that cannot
/// be read is refused, naming it; a local file that does not exist is no
/// local layer, and one that cannot be read is not taken.
pub fn read_layers(managed: &Path, local: &Path, home: &Path) -> Result<Config, String> {
    let text = std::fs::read_to_string(managed)
        .map_err(|error| format!("{}: {error}", managed.display()))?;
    match std::fs::read_to_string(local) {
        Ok(over) => parse_layers(&text, managed, Some(&over), local, home),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            parse_layers(&text, managed, None, local, home)
        }
        Err(error) => {
            let alone = parse(&text, managed, home)?;
            Ok(not_taken(
                alone,
                vec![],
                Some(format!("{}: {error}", local.display())),
            ))
        }
    }
}

/// Reads the managed layer in `managed`, the file `managed_file`'s, and
/// the local layer in `local`, the file `local_file`'s, over it, none
/// where there is no local file, with `~` as `home`. A fault of the
/// managed layer, a pin of nothing among it, refuses the configuration; a
/// local layer at fault is not taken, and the managed layer is read alone.
pub fn parse_layers(
    managed: &str,
    managed_file: &Path,
    local: Option<&str>,
    local_file: &Path,
    home: &Path,
) -> Result<Config, String> {
    let (alone, pins) = parse_managed(managed, managed_file, home)?;
    Ok(match local {
        None => alone,
        Some(local) => over(alone, &pins, local, local_file),
    })
}

/// `alone`, the managed layer's configuration, its local layer not taken
/// for `keys` or `fault`.
fn not_taken(alone: Config, keys: Vec<String>, fault: Option<String>) -> Config {
    Config {
        local: LocalLayer::NotTaken { keys, fault },
        ..alone
    }
}

/// The configuration `alone`, the managed layer's, whose pins are `pins`,
/// with the local layer `text`, the file `file`'s, read over it: not taken
/// where it is not TOML, sets a key it may not, or holds a value the
/// runner's reading or the implementation's refuses; else each unit a pin
/// holds passed over, each drive's repositories added to the managed
/// layer's, each drive's `cloud_id` set on the managed layer's drive of
/// that name under that account
/// (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`) and
/// each unit of a control plane's table set in place.
fn over(alone: Config, pins: &[Pin], text: &str, file: &Path) -> Config {
    let source = Source { text, file };
    let table: Table = match toml::from_str(text) {
        Ok(table) => table,
        Err(error) => return not_taken(alone, vec![], Some(source.broken(error))),
    };
    let found = LocalUnits::of(&table, file);
    if !found.keys.is_empty() || found.fault.is_some() {
        return not_taken(alone, found.keys, found.fault);
    }

    let mut merged = alone.clone();
    let mut passed_over = Vec::new();
    let mut drives_set: Vec<Vec<String>> = Vec::new();
    let mut cloud_ids_set: Vec<(Vec<String>, Value)> = Vec::new();
    let mut set_in: Vec<&'static planes::Entry> = Vec::new();
    for (path, value) in found.units {
        if let Some(pin) = pins.iter().find(|pin| path.starts_with(&pin.path)) {
            passed_over.push(PinnedKey {
                key: dotted(&path),
                pin: pin.written.clone(),
            });
            continue;
        }
        let refused = |words: String| format!("{}: `{}` {words}", file.display(), dotted(&path));
        match path.as_slice() {
            [accounts, .., key] if accounts == "accounts" && key == "cloud_id" => {
                cloud_ids_set.push((path, value));
            }
            [accounts, ..] if accounts == "accounts" => drives_set.push(path),
            [_, word, key] => {
                let Some(plane) = merged.control_plane.as_mut() else {
                    let fault = refused(
                        "is set, but the managed layer names no `[control_plane]`".to_string(),
                    );
                    return not_taken(alone, vec![], Some(fault));
                };
                let Some(own) = plane.table_mut(word) else {
                    let fault = refused(format!(
                        "is set, but the managed layer names no `[control_plane.{word}]`"
                    ));
                    return not_taken(alone, vec![], Some(fault));
                };
                own.insert(key.clone(), value);
                if let Some(entry) = planes::carried(word) {
                    if !set_in.iter().any(|set| set.word == entry.word) {
                        set_in.push(entry);
                    }
                }
            }
            _ => unreachable!("every unit is a key of the local layer's"),
        }
    }

    if !drives_set.is_empty() {
        if let Err(fault) = add_drives(&mut merged.accounts, &drives_set, &source) {
            return not_taken(alone, vec![], Some(fault));
        }
    }

    for (path, value) in &cloud_ids_set {
        if let Err(fault) = set_cloud_id(&mut merged.accounts, &alone.accounts, path, value, file) {
            return not_taken(alone, vec![], Some(fault));
        }
    }

    // The implementation's own reading of its table, as the local layer
    // leaves it: a fault the managed layer's table has alone is not the
    // local layer's, and the implementation names it at its opening.
    if let (Some(plane), Some(managed)) = (&merged.control_plane, &alone.control_plane) {
        for entry in set_in {
            let (Some(own), Some(managed)) = (plane.table(entry.word), managed.table(entry.word))
            else {
                continue;
            };
            if let Err(fault) = (entry.read)(own, file) {
                if (entry.read)(managed, file).err() != Some(fault.clone()) {
                    return not_taken(alone, vec![], Some(fault));
                }
            }
        }
    }

    Config {
        local: LocalLayer::Taken { passed_over },
        ..merged
    }
}

/// A segment of a key the local layer may set: a key as written, or the
/// name of an account or a drive, any key there, which the reading of the
/// merged accounts holds to its form.
#[derive(Clone, Copy)]
enum Segment {
    Key(&'static str),
    Name(&'static str),
}

impl Segment {
    /// Whether `segment` stands where this one does.
    fn holds(self, segment: &str) -> bool {
        match self {
            Segment::Key(key) => key == segment,
            Segment::Name(_) => true,
        }
    }

    /// The segment as a refusal lists it: a name as `<account>`.
    fn listed(self) -> String {
        match self {
            Segment::Key(key) => key.to_string(),
            Segment::Name(name) => format!("<{name}>"),
        }
    }
}

/// Each key the local layer may set, by its path: each drive's
/// `repositories`, `accounts.<account>.drives.<drive>.repositories`, each
/// drive's `cloud_id`, `accounts.<account>.drives.<drive>.cloud_id`
/// (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`), and
/// `control_plane.<type>.<key>` for each key each implementation this
/// binary carries lists.
fn local_keys() -> Vec<Vec<Segment>> {
    let drive_key = |key| {
        vec![
            Segment::Key("accounts"),
            Segment::Name("account"),
            Segment::Key("drives"),
            Segment::Name("drive"),
            Segment::Key(key),
        ]
    };
    let mut keys = vec![drive_key("repositories"), drive_key("cloud_id")];
    for entry in &planes::PLANES {
        for key in entry.local_keys {
            keys.push(vec![
                Segment::Key("control_plane"),
                Segment::Key(entry.word),
                Segment::Key(key),
            ]);
        }
    }
    keys
}

/// Whether `path` is a key the local layer may set.
fn is_local_key(path: &[String]) -> bool {
    local_keys().iter().any(|key| {
        key.len() == path.len()
            && key
                .iter()
                .zip(path)
                .all(|(word, segment)| word.holds(segment))
    })
}

/// Whether `path` is a table holding a key the local layer may set.
fn leads_to_local_key(path: &[String]) -> bool {
    local_keys().iter().any(|key| {
        key.len() > path.len()
            && key
                .iter()
                .zip(path)
                .all(|(word, segment)| word.holds(segment))
    })
}

/// `path` as a dotted key in TOML's spelling.
fn dotted(path: &[String]) -> String {
    path.iter()
        .map(|segment| quoted(segment))
        .collect::<Vec<_>>()
        .join(".")
}

/// A key as TOML spells it: bare where it can be, else quoted.
fn quoted(segment: &str) -> String {
    let bare = !segment.is_empty()
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if bare {
        segment.to_string()
    } else {
        format!("{segment:?}")
    }
}

/// What a local layer's table holds: each unit it sets, by its path; each
/// key it may not set, named once by its dotted path, the shortest holding
/// no key it may set; and its fault, a table holding a key it may set that
/// is no table.
#[derive(Default)]
struct LocalUnits {
    units: Vec<(Vec<String>, Value)>,
    keys: Vec<String>,
    fault: Option<String>,
}

impl LocalUnits {
    /// The units, keys and fault of the local layer's `table`, the file
    /// `file`'s.
    fn of(table: &Table, file: &Path) -> LocalUnits {
        let mut found = LocalUnits::default();
        found.walk(table, &mut vec![], file);
        found
    }

    /// Walks `table` at `path`, each table holding a key the local layer
    /// may set walked further.
    fn walk(&mut self, table: &Table, path: &mut Vec<String>, file: &Path) {
        for (name, value) in table {
            path.push(name.clone());
            match value {
                _ if is_local_key(path) => self.units.push((path.clone(), value.clone())),
                Value::Table(inner) if leads_to_local_key(path) => self.walk(inner, path, file),
                _ if leads_to_local_key(path) => {
                    self.fault.get_or_insert_with(|| {
                        format!("{}: `{}` is not a table", file.display(), dotted(path))
                    });
                }
                _ => {
                    let key = dotted(path);
                    if !self.keys.contains(&key) {
                        self.keys.push(key);
                    }
                }
            }
            path.pop();
        }
    }
}

/// The path the dotted key `key` names in TOML's spelling, read by parsing
/// `<key> = 0` as a document; none where that is not one key.
fn key_path(key: &str) -> Option<Vec<String>> {
    let mut table: Table = format!("{key} = 0").parse().ok()?;
    let mut path = vec![];
    loop {
        if table.len() != 1 {
            return None;
        }
        let (name, value) = table.into_iter().next()?;
        path.push(name);
        match value {
            Value::Table(inner) => table = inner,
            Value::Integer(0) => return Some(path),
            _ => return None,
        }
    }
}

/// The managed layer's pins as written in `entries`: each a dotted key
/// naming a key the local layer may set or a table holding one, and any
/// other refused, naming it.
fn pins(entries: &Entries, source: &Source<'_>) -> Result<Vec<Pin>, String> {
    let mut pins = Vec::new();
    for entry in entries {
        let at = entry.span().start;
        let Some(text) = entry.get_ref().as_str() else {
            return Err(source.refuse(
                at,
                "`pin` entry is not a string: a pin is a dotted key".to_string(),
            ));
        };
        let Some(path) = key_path(text) else {
            return Err(source.refuse(at, format!("`pin` entry {text:?} is not a dotted key")));
        };
        if !is_local_key(&path) && !leads_to_local_key(&path) {
            let listed: Vec<String> = local_keys()
                .iter()
                .map(|key| {
                    let words: Vec<String> = key.iter().map(|word| word.listed()).collect();
                    format!("`{}`", words.join("."))
                })
                .collect();
            return Err(source.refuse(
                at,
                format!(
                    "`pin` entry {text:?} names no key a local layer may set: those are {}, \
                     and a table holding one",
                    listed.join(", ")
                ),
            ));
        }
        pins.push(Pin {
            written: text.to_string(),
            path,
        });
    }
    Ok(pins)
}

/// Reads the managed layer in `text`, the file `file`'s, with `~` as
/// `home`: its configuration, and its pins.
fn parse_managed(text: &str, file: &Path, home: &Path) -> Result<(Config, Vec<Pin>), String> {
    let source = Source { text, file };
    let line = |at: usize| source.line(at);
    let refuse = |at: usize, words: String| source.refuse(at, words);
    let broken = |error: toml::de::Error| source.broken(error);

    // Each key held elsewhere is named at once, with where it is held, so
    // a file written for an earlier runner says all it must change.
    let keys: BTreeMap<Spanned<String>, IgnoredAny> = toml::from_str(text).map_err(broken)?;
    let mut held: Vec<(&Spanned<String>, &str)> = keys
        .keys()
        .filter_map(|key| {
            let (_, held) = HELD_ELSEWHERE
                .iter()
                .find(|(name, _)| key.get_ref() == name)?;
            Some((key, *held))
        })
        .collect();
    held.sort_by_key(|(key, _)| key.span().start);
    if let Some(((first, held_first), rest)) = held.split_first() {
        let mut words = format!("unknown field `{}`: {held_first}", first.get_ref());
        for (key, held) in rest {
            words += &format!(
                "; unknown field `{}`, on line {}: {held}",
                key.get_ref(),
                line(key.span().start)
            );
        }
        return Err(refuse(first.span().start, words));
    }

    let raw: File = toml::from_str(text).map_err(broken)?;

    let repository_root = match &raw.repository_root {
        None => home.join("Code"),
        Some(root) => root
            .get_ref()
            .as_str()
            .and_then(|root| root_path(root, home))
            .ok_or_else(|| {
                refuse(
                    root.span().start,
                    format!(
                        "`repository_root` is {}: a repository root is an absolute path or \
                         begins with `~/`",
                        named(root.get_ref())
                    ),
                )
            })?,
    };

    let fetch_interval = match &raw.fetch_interval {
        None => FETCH_INTERVAL,
        Some(interval) => interval
            .get_ref()
            .as_str()
            .and_then(Interval::parse)
            .map(Interval::duration)
            .ok_or_else(|| {
                refuse(
                    interval.span().start,
                    format!(
                        "`fetch_interval` is {}: an interval is `<n>s`, `<n>m` or `<n>h`, \
                         with n above zero",
                        named(interval.get_ref())
                    ),
                )
            })?,
    };

    let code_workspaces = match &raw.code_workspaces {
        None => false,
        Some(asked) => asked.get_ref().as_bool().ok_or_else(|| {
            refuse(
                asked.span().start,
                format!(
                    "`code_workspaces` is {}: it is `true` or `false`",
                    named(asked.get_ref())
                ),
            )
        })?,
    };

    if raw.accounts.is_none() {
        return Err(format!(
            "{}: `accounts` is required: the accounts this host serves, each naming its \
             drives and each drive its repositories, `accounts = {{}}` for none",
            file.display()
        ));
    }
    let document = DeTable::parse(text).map_err(broken)?;

    let (control_plane, tables_at) = match &raw.control_plane {
        None => (None, Vec::new()),
        Some(table) => {
            let at = keys
                .keys()
                .find(|key| key.get_ref() == "control_plane")
                .map_or(0, |key| key.span().start);
            let (plane, tables_at) = control_plane(table, at, &refuse)?;
            (Some(plane), tables_at)
        }
    };
    let held: Vec<&str> = tables_at.iter().map(|(word, _)| word.as_str()).collect();
    let accounts = accounts(document.get_ref(), &held, &refuse, &line)?;
    // Each control plane's table serves the accounts that name it, and a
    // table no account names serves none, which is refused, so no table
    // is written and read for nothing.
    if let Some((word, at)) = tables_at.iter().find(|(word, _)| {
        !accounts
            .iter()
            .any(|account| account.control_plane.as_deref() == Some(word.as_str()))
    }) {
        return Err(refuse(
            *at,
            format!(
                "`[control_plane.{word}]` serves no account: name it in each account it serves, \
                 `accounts.<account>.control_plane = {word:?}`"
            ),
        ));
    }

    let forge = match raw.forge {
        None => None,
        Some(_) => forge(document.get_ref(), &accounts, home, &refuse)?,
    };

    let inboxes = match &raw.inboxes {
        None => Vec::new(),
        Some(value) => inboxes(value, &refuse)?,
    };

    let pins = match &raw.pin {
        None => Vec::new(),
        Some(entries) => pins(entries.get_ref(), &source)?,
    };

    Ok((
        Config {
            repository_root,
            fetch_interval,
            code_workspaces,
            accounts,
            control_plane,
            forge,
            inboxes,
            local: LocalLayer::NoFile,
            attached_drives: Vec::new(),
            registered: RegisteredLayer::Unread,
        },
        pins,
    ))
}

/// A table of the document as written, each key and value with where it
/// stands.
type Tree<'i> = DeTable<'i>;

/// A table's keys with their values, in the order they stand in the file.
fn in_order<'t, 'i>(
    table: &'t Tree<'i>,
) -> Vec<(&'t Spanned<DeString<'i>>, &'t Spanned<DeValue<'i>>)> {
    let mut keys: Vec<_> = table.iter().collect();
    keys.sort_by_key(|(key, _)| key.span().start);
    keys
}

/// The table `value` holds, refused by `path`, its key standing at `at`,
/// where it holds something else.
fn table_at<'t, 'i>(
    value: &'t Spanned<DeValue<'i>>,
    path: &str,
    at: usize,
    refuse: &impl Fn(usize, String) -> String,
) -> Result<&'t Tree<'i>, String> {
    match value.get_ref() {
        DeValue::Table(table) => Ok(table),
        _ => Err(refuse(at, format!("`{path}` is not a table"))),
    }
}

/// The value of `name` in `table`, with its key, where it holds one.
fn entry<'t, 'i>(
    table: &'t Tree<'i>,
    name: &str,
) -> Option<(&'t Spanned<DeString<'i>>, &'t Spanned<DeValue<'i>>)> {
    table.iter().find(|(key, _)| key.get_ref() == name)
}

/// `accounts` as the document holds it, `document`: each account with its
/// drives and each drive with its repositories, every level required, in
/// the file's order. Each name is of the hosted label's form, a drive's
/// given once on the host, and a repository is named once on the host.
/// Each refusal is made by `refuse`, naming its key by its path, and
/// `line` gives the line a place stands on.
fn accounts(
    document: &Tree<'_>,
    held: &[&str],
    refuse: &impl Fn(usize, String) -> String,
    line: &impl Fn(usize) -> usize,
) -> Result<Vec<Account>, String> {
    let Some((key, value)) = entry(document, "accounts") else {
        return Ok(Vec::new());
    };
    let table = table_at(value, "accounts", key.span().start, refuse)?;
    // Each drive named so far, with its account and where it stands, and
    // each repository with its entry and its drive.
    let mut named: Vec<(&str, &str, usize)> = Vec::new();
    let mut kept: Vec<(Address, &Spanned<DeValue<'_>>, &str)> = Vec::new();
    let mut accounts = Vec::new();
    for (account_name, value) in in_order(table) {
        let at = account_name.span().start;
        let account_name = account_name.get_ref().as_ref();
        if !in_form(account_name) {
            return Err(refuse(
                at,
                format!("`accounts` names {account_name:?}: an account's {NAME_FORM}"),
            ));
        }
        let path = format!("accounts.{account_name}");
        let account = table_at(value, &path, at, refuse)?;
        only(
            account,
            &["drives", "control_plane"],
            &path,
            "an account holds only `drives` and `control_plane`",
            refuse,
        )?;
        let control_plane = match entry(account, "control_plane") {
            None => None,
            Some((_, word)) => Some(plane_named(word, &path, held, refuse)?),
        };
        let Some((drives_key, drives)) = entry(account, "drives") else {
            return Err(refuse(
                at,
                format!(
                    "`{path}.drives` is required: the account's drives, `drives = {{}}` for none"
                ),
            ));
        };
        let path = format!("{path}.drives");
        let drives = table_at(drives, &path, drives_key.span().start, refuse)?;
        let mut account_drives = Vec::new();
        for (drive_name, value) in in_order(drives) {
            let at = drive_name.span().start;
            let drive_name = drive_name.get_ref().as_ref();
            if !in_form(drive_name) {
                return Err(refuse(
                    at,
                    format!("`{path}` names {drive_name:?}: a drive's {NAME_FORM}"),
                ));
            }
            if let Some((_, first, first_at)) =
                named.iter().find(|(named, _, _)| *named == drive_name)
            {
                return Err(refuse(
                    at,
                    format!(
                        "the drive `{drive_name}` is named by the accounts `{first}`, on line \
                         {}, and `{account_name}`: a drive's name is given once on the host",
                        line(*first_at)
                    ),
                ));
            }
            named.push((drive_name, account_name, at));
            let path = format!("{path}.{drive_name}");
            let drive = table_at(value, &path, at, refuse)?;
            only(
                drive,
                &["repositories", "cloud_id"],
                &path,
                "a drive holds only `repositories` and `cloud_id`",
                refuse,
            )?;
            let cloud_id = cloud_id(drive, &path, refuse)?;
            let mut repositories = Vec::new();
            for (address, entry) in addresses(drive, &path, at, refuse)? {
                if let Some((_, first, first_drive)) =
                    kept.iter().find(|(kept, _, _)| *kept == address)
                {
                    return Err(refuse(
                        entry.span().start,
                        format!(
                            "the drive `{first_drive}`'s entry {:?}, on line {}, and the drive \
                             `{drive_name}`'s entry {:?} are one repository: a repository \
                             belongs to one drive, and GitHub compares addresses without case",
                            first.get_ref().as_str().unwrap_or_default(),
                            line(first.span().start),
                            entry.get_ref().as_str().unwrap_or_default(),
                        ),
                    ));
                }
                repositories.push(address.clone());
                kept.push((address, entry, drive_name));
            }
            account_drives.push(Drive {
                name: drive_name.to_string(),
                repositories,
                cloud_id,
                registered: Vec::new(),
                registered_cloud_id: None,
                tied: Vec::new(),
            });
        }
        accounts.push(Account {
            name: account_name.to_string(),
            control_plane,
            drives: account_drives,
        });
    }
    Ok(accounts)
}

/// The control plane an account names, `word`, at `path`: the word of an
/// implementation this binary carries whose table `[control_plane]`
/// holds, `held`; refused by `refuse` otherwise, naming what it may be.
fn plane_named(
    word: &Spanned<DeValue<'_>>,
    path: &str,
    held: &[&str],
    refuse: &impl Fn(usize, String) -> String,
) -> Result<String, String> {
    let at = word.span().start;
    let Some(word) = word.get_ref().as_str() else {
        return Err(refuse(
            at,
            format!("`{path}.control_plane` is not a string: it is the word of a control plane"),
        ));
    };
    if planes::carried(word).is_none() {
        return Err(refuse(
            at,
            format!(
                "`{path}.control_plane` is {word:?}, a control plane this binary does not \
                 carry: it carries {}",
                planes::words()
            ),
        ));
    }
    if !held.contains(&word) {
        return Err(refuse(
            at,
            format!(
                "`{path}.control_plane` is {word:?}, and `[control_plane]` holds no \
                 `[control_plane.{word}]`, its table"
            ),
        ));
    }
    Ok(word.to_string())
}

/// Adds to `accounts`, the managed layer's, the repositories of each drive
/// the local layer sets, `drives_set`, each by its path, the local layer's
/// text and file being `source`'s. A drive both layers name keeps the
/// managed layer's repositories, then each of the local layer's it does
/// not name; a drive or an account only the local layer names is declared
/// by it, after the managed layer's; each in the local file's order. The
/// local layer's fault, named against its file: a name out of form; a
/// drive it names twice, or under an account the managed layer does not
/// hold it under; an entry that is no address; a repository it names
/// twice, or in a drive the managed layer does not name it in.
fn add_drives(
    accounts: &mut Vec<Account>,
    drives_set: &[Vec<String>],
    source: &Source<'_>,
) -> Result<(), String> {
    let refuse = |at: usize, words: String| source.refuse(at, words);
    let line = |at: usize| source.line(at);
    let document = DeTable::parse(source.text).map_err(|error| source.broken(error))?;
    let Some((key, value)) = entry(document.get_ref(), "accounts") else {
        return Ok(());
    };
    let table = table_at(value, "accounts", key.span().start, &refuse)?;
    // Each drive the local layer sets, with its account and where it
    // stands, and each repository it names with its entry and its drive.
    let mut named: Vec<(&str, &str, usize)> = Vec::new();
    let mut kept: Vec<(Address, &Spanned<DeValue<'_>>, &str)> = Vec::new();
    for (account_key, value) in in_order(table) {
        let account_at = account_key.span().start;
        let account_name = account_key.get_ref().as_ref();
        let path = format!("accounts.{account_name}");
        let account = table_at(value, &path, account_at, &refuse)?;
        let Some((drives_key, drives)) = entry(account, "drives") else {
            continue;
        };
        let path = format!("{path}.drives");
        let drives = table_at(drives, &path, drives_key.span().start, &refuse)?;
        for (drive_key, value) in in_order(drives) {
            let at = drive_key.span().start;
            let drive_name = drive_key.get_ref().as_ref();
            let set = [
                "accounts",
                account_name,
                "drives",
                drive_name,
                "repositories",
            ];
            if !drives_set.iter().any(|unit| unit.iter().eq(set.iter())) {
                continue;
            }
            if !in_form(account_name) {
                return Err(refuse(
                    account_at,
                    format!("`accounts` names {account_name:?}: an account's {NAME_FORM}"),
                ));
            }
            if !in_form(drive_name) {
                return Err(refuse(
                    at,
                    format!("`{path}` names {drive_name:?}: a drive's {NAME_FORM}"),
                ));
            }
            if let Some((_, first, first_at)) =
                named.iter().find(|(named, _, _)| *named == drive_name)
            {
                return Err(refuse(
                    at,
                    format!(
                        "the drive `{drive_name}` is named by the accounts `{first}`, on line \
                         {}, and `{account_name}`: a drive's name is given once on the host",
                        line(*first_at)
                    ),
                ));
            }
            named.push((drive_name, account_name, at));
            if let Some(other) = accounts.iter().find(|account| {
                account.name != account_name
                    && account.drives.iter().any(|drive| drive.name == drive_name)
            }) {
                return Err(refuse(
                    at,
                    format!(
                        "the drive `{drive_name}` is the managed layer's account `{}`'s, and \
                         the local layer names it under `{account_name}`: a drive's name is \
                         given once on the host",
                        other.name
                    ),
                ));
            }
            let path = format!("{path}.{drive_name}");
            let drive = table_at(value, &path, at, &refuse)?;
            let entries = addresses(drive, &path, at, &refuse)?;

            let account_index = match accounts
                .iter()
                .position(|account| account.name == account_name)
            {
                Some(index) => index,
                None => {
                    accounts.push(Account {
                        name: account_name.to_string(),
                        control_plane: None,
                        drives: Vec::new(),
                    });
                    accounts.len() - 1
                }
            };
            let drive_index = match accounts[account_index]
                .drives
                .iter()
                .position(|drive| drive.name == drive_name)
            {
                Some(index) => index,
                None => {
                    accounts[account_index].drives.push(Drive {
                        name: drive_name.to_string(),
                        repositories: Vec::new(),
                        cloud_id: None,
                        registered: Vec::new(),
                        registered_cloud_id: None,
                        tied: Vec::new(),
                    });
                    accounts[account_index].drives.len() - 1
                }
            };
            for (address, entry) in entries {
                let written = entry.get_ref().as_str().unwrap_or_default();
                if let Some((_, first, first_drive)) =
                    kept.iter().find(|(kept, _, _)| *kept == address)
                {
                    return Err(refuse(
                        entry.span().start,
                        format!(
                            "the drive `{first_drive}`'s entry {:?}, on line {}, and the drive \
                             `{drive_name}`'s entry {written:?} are one repository: a \
                             repository belongs to one drive, and GitHub compares addresses \
                             without case",
                            first.get_ref().as_str().unwrap_or_default(),
                            line(first.span().start),
                        ),
                    ));
                }
                kept.push((address.clone(), entry, drive_name));
                let drive = &accounts[account_index].drives[drive_index];
                if drive.repositories.contains(&address) {
                    continue;
                }
                if let Some((other, managed)) = accounts
                    .iter()
                    .flat_map(|account| &account.drives)
                    .find_map(|other| {
                        let managed = other.repositories.iter().find(|kept| **kept == address)?;
                        Some((other, managed))
                    })
                {
                    return Err(refuse(
                        entry.span().start,
                        format!(
                            "the drive `{drive_name}`'s entry {written:?} is the managed layer's \
                             `{managed}` in the drive `{}`: a repository belongs to one drive, \
                             and GitHub compares addresses without case",
                            other.name
                        ),
                    ));
                }
                accounts[account_index].drives[drive_index]
                    .repositories
                    .push(address);
            }
        }
    }
    Ok(())
}

/// Sets on `merged`'s drive the `cloud_id` the local layer, the file
/// `file`, sets at `path`, `accounts.<account>.drives.<drive>.cloud_id`,
/// to `value`, replacing the managed layer's or naming one where it names
/// none. The drive is looked up in `managed`, the managed layer's accounts
/// alone, so a drive only the local layer declares takes none. The local
/// layer's fault, naming the key by its dotted path and the drive: no
/// drive of that name under that account in the managed layer, or a value
/// that is not a string that is not empty.
fn set_cloud_id(
    merged: &mut [Account],
    managed: &[Account],
    path: &[String],
    value: &Value,
    file: &Path,
) -> Result<(), String> {
    let [_, account_name, _, drive_name, _] = path else {
        unreachable!("a drive's cloud id is the fifth segment of its path");
    };
    let key = dotted(path);
    let named = managed
        .iter()
        .find(|account| account.name == *account_name)
        .is_some_and(|account| account.drives.iter().any(|drive| drive.name == *drive_name));
    if !named {
        return Err(format!(
            "{}: `{key}` is set, but the managed layer names no drive `{drive_name}` under the \
             account `{account_name}`: the local layer sets a drive's cloud id only on a drive \
             the managed layer names",
            file.display()
        ));
    }
    let id = match value.as_str() {
        Some(id) if !id.is_empty() => id.to_string(),
        Some(_) => {
            return Err(format!(
                "{}: `{key}` is empty, in the drive `{drive_name}`: {CLOUD_ID_FORM}",
                file.display()
            ))
        }
        None => {
            return Err(format!(
                "{}: `{key}` is not a string, in the drive `{drive_name}`: {CLOUD_ID_FORM}",
                file.display()
            ))
        }
    };
    let drive = merged
        .iter_mut()
        .filter(|account| account.name == *account_name)
        .flat_map(|account| account.drives.iter_mut())
        .find(|drive| drive.name == *drive_name)
        .expect("the merged accounts hold each drive of the managed layer's");
    drive.cloud_id = Some(id);
    Ok(())
}

/// The form of an account's and a drive's name, as a refusal says it:
/// the hosted table's form of a label.
pub const NAME_FORM: &str =
    "name is 1 to 32 lower-case letters, digits and `-`, starting with a letter";

/// Whether `name` is of `NAME_FORM`, an account's or a drive's, so a
/// drive's `<name>.code-workspace` is a plain file name at the repository
/// root.
pub fn in_form(name: &str) -> bool {
    name.len() <= 32
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Refuses the first key of `table`, at `path`, but `read`, naming its
/// path and never its value: a key naming a stream or a kind with whose
/// configuration it is, and any other with what the table holds, `holds`.
fn only(
    table: &Tree<'_>,
    read: &[&str],
    path: &str,
    holds: &str,
    refuse: &impl Fn(usize, String) -> String,
) -> Result<(), String> {
    let Some((key, _)) = in_order(table)
        .into_iter()
        .find(|(key, _)| !read.contains(&key.get_ref().as_ref()))
    else {
        return Ok(());
    };
    let name = key.get_ref();
    let words = HELD_ELSEWHERE
        .iter()
        .find(|(held, _)| FLUMES.contains(held) && held == name)
        .map_or(holds, |(_, words)| words);
    Err(refuse(
        key.span().start,
        format!("unknown field `{path}.{name}`: {words}"),
    ))
}

/// The repositories of the drive `drive`, whose key, at `path`, stands at
/// `at`, each an address with its entry, in the file's order.
fn addresses<'t, 'i>(
    drive: &'t Tree<'i>,
    path: &str,
    at: usize,
    refuse: &impl Fn(usize, String) -> String,
) -> Result<Vec<(Address, &'t Spanned<DeValue<'i>>)>, String> {
    let path = format!("{path}.repositories");
    let Some((key, list)) = entry(drive, "repositories") else {
        return Err(refuse(
            at,
            format!("`{path}` is required: the drive's repositories, `repositories = []` for none"),
        ));
    };
    let DeValue::Array(entries) = list.get_ref() else {
        return Err(refuse(key.span().start, format!("`{path}` is not a list")));
    };
    let mut addresses = Vec::new();
    for entry in entries.iter() {
        let at = entry.span().start;
        let Some(text) = entry.get_ref().as_str() else {
            return Err(refuse(
                at,
                format!("`{path}` entry is not a string: an address is `owner/name`"),
            ));
        };
        let address = Address::parse(text)
            .map_err(|rule| refuse(at, format!("`{path}` entry {text:?}: {rule}")))?;
        addresses.push((address, entry));
    }
    Ok(addresses)
}

/// The words of a refusal of a drive's `cloud_id`.
const CLOUD_ID_FORM: &str = "a drive's cloud id is the id `host.toml` names its drive in the \
                             cloud by, a string that is not empty";

/// The `cloud_id` of the drive `drive`, at `path`: a string that is not
/// empty, read as weir-attach reads a drive's id in `host.toml`, which
/// owns its form; none where the drive holds none. Anything else is
/// refused by `refuse`, naming its key by its path, and never its value
/// (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).
fn cloud_id(
    drive: &Tree<'_>,
    path: &str,
    refuse: &impl Fn(usize, String) -> String,
) -> Result<Option<String>, String> {
    let Some((_, value)) = entry(drive, "cloud_id") else {
        return Ok(None);
    };
    match value.get_ref().as_str() {
        Some(id) if !id.is_empty() => Ok(Some(id.to_string())),
        Some(_) => Err(refuse(
            value.span().start,
            format!("`{path}.cloud_id` is empty: {CLOUD_ID_FORM}"),
        )),
        None => Err(refuse(
            value.span().start,
            format!("`{path}.cloud_id` is not a string: {CLOUD_ID_FORM}"),
        )),
    }
}

/// `[forge]` as the document holds it, `document`: the Boomdrive App, by
/// its `app_id`, a positive integer, and its `key_file`, absolute or
/// beneath `~/` as `home`, and outside the Nix store, both required and
/// nothing else; none where the file names no `[forge]`. Where every
/// account of `accounts` names a control plane that holds the App, as the
/// implementation's entry says, it is refused. Each refusal is made by
/// `refuse`, naming its key by its path and never its value, and the key
/// file is not read.
fn forge(
    document: &Tree<'_>,
    accounts: &[Account],
    home: &Path,
    refuse: &impl Fn(usize, String) -> String,
) -> Result<Option<ForgeApp>, String> {
    let Some((key, value)) = entry(document, "forge") else {
        return Ok(None);
    };
    let at = key.span().start;
    let holding: Vec<&str> = accounts
        .iter()
        .map(|account| {
            account
                .control_plane
                .as_deref()
                .filter(|word| planes::carried(word).is_some_and(|e| e.holds_the_app.is_some()))
        })
        .collect::<Option<Vec<&str>>>()
        .unwrap_or_default();
    if let Some(word) = holding.first() {
        return Err(refuse(
            at,
            format!(
                "`forge` names the Boomdrive App's key, but the control plane `{word}` holds \
                 the App and mints this host's forge tokens, and every account names it: no \
                 App's key or id is on its host"
            ),
        ));
    }
    let table = table_at(value, "forge", at, refuse)?;
    if let Some((key, _)) = in_order(table)
        .into_iter()
        .find(|(key, _)| !FORGE_KEYS.contains(&key.get_ref().as_ref()))
    {
        return Err(refuse(
            key.span().start,
            format!(
                "unknown field `forge.{}`: `[forge]` holds only `app_id` and `key_file`, \
                 where the App's key is kept and never the key",
                key.get_ref()
            ),
        ));
    }
    let Some((_, app_id)) = entry(table, "app_id") else {
        return Err(refuse(
            at,
            "`forge.app_id` is required: the Boomdrive App's id".to_string(),
        ));
    };
    let Some((_, key_file)) = entry(table, "key_file") else {
        return Err(refuse(
            at,
            "`forge.key_file` is required: the path of the Boomdrive App's private key".to_string(),
        ));
    };
    let app_id = app_id
        .get_ref()
        .as_integer()
        .and_then(|id| u64::from_str_radix(id.as_str(), id.radix()).ok())
        .filter(|id| *id > 0)
        .ok_or_else(|| {
            refuse(
                app_id.span().start,
                "`forge.app_id` is not a positive integer: it is the Boomdrive App's id"
                    .to_string(),
            )
        })?;
    let at = key_file.span().start;
    let Some(written) = key_file.get_ref().as_str() else {
        return Err(refuse(
            at,
            "`forge.key_file` is not a string: it is the path of the App's private key".to_string(),
        ));
    };
    let Some(key_file) = root_path(written, home) else {
        return Err(refuse(
            at,
            "`forge.key_file` is not a path the runner reads: the App's key file is an \
             absolute path or begins with `~/`"
                .to_string(),
        ));
    };
    if key_file.starts_with(NIX_STORE) {
        return Err(refuse(
            at,
            "`forge.key_file` lies in the Nix store, which every user reads: name a path \
             outside it"
                .to_string(),
        ));
    }
    Ok(Some(ForgeApp { app_id, key_file }))
}

/// `[control_plane]` as written in `table`, whose key stands at `at`,
/// each refusal made by `refuse`: its `poll_interval`, and the table of
/// each implementation this binary carries that it holds, in the file's
/// order, with where each table's key stands. It holds nothing else, and
/// at least one table; `type`, the one control plane of before, is
/// refused, naming where each account's plane is named.
fn control_plane(
    table: &Keys,
    at: usize,
    refuse: &impl Fn(usize, String) -> String,
) -> Result<(ControlPlaneTable, Vec<(String, usize)>), String> {
    if let Some((key, _)) = table.iter().find(|(key, _)| key.get_ref() == "type") {
        return Err(refuse(
            key.span().start,
            "`type` in `[control_plane]` is gone: each account names its control plane, \
             `accounts.<account>.control_plane`, and `[control_plane]` holds the table of each"
                .to_string(),
        ));
    }

    let poll_interval = match table
        .iter()
        .find(|(key, _)| key.get_ref() == "poll_interval")
    {
        None => POLL_INTERVAL,
        Some((_, interval)) => interval
            .get_ref()
            .as_str()
            .and_then(Interval::parse)
            .map(Interval::duration)
            .ok_or_else(|| {
                refuse(
                    interval.span().start,
                    format!(
                        "`poll_interval` is {}: an interval is `<n>s`, `<n>m` or `<n>h`, \
                         with n above zero",
                        named(interval.get_ref())
                    ),
                )
            })?,
    };

    let mut keys: Vec<(&Spanned<String>, &Spanned<Value>)> = table
        .iter()
        .filter(|(key, _)| key.get_ref() != "poll_interval")
        .collect();
    keys.sort_by_key(|(key, _)| key.span().start);
    let mut implementations = Vec::new();
    let mut tables_at = Vec::new();
    for (key, value) in keys {
        let word = key.get_ref();
        if planes::carried(word).is_none() {
            return Err(refuse(
                key.span().start,
                format!(
                    "unknown field `{word}` in `[control_plane]`: it holds `poll_interval` and \
                     the table of each control plane an account names, of {}",
                    planes::words()
                ),
            ));
        }
        let Value::Table(own) = value.get_ref() else {
            return Err(refuse(
                key.span().start,
                format!(
                    "`{word}` in `[control_plane]` is not a table: it is \
                     `[control_plane.{word}]`, the implementation's own table"
                ),
            ));
        };
        implementations.push((word.clone(), own.clone()));
        tables_at.push((word.clone(), key.span().start));
    }
    if implementations.is_empty() {
        return Err(refuse(
            at,
            format!(
                "`[control_plane]` holds no control plane's table: it holds \
                 `[control_plane.<type>]` for each control plane an account names, of {}",
                planes::words()
            ),
        ));
    }

    Ok((
        ControlPlaneTable {
            poll_interval,
            implementations,
        },
        tables_at,
    ))
}

/// A repository root: an absolute path, or `~/…` beneath `home`. Nothing
/// else is expanded, so `$HOME/Code` is no root.
fn root_path(root: &str, home: &Path) -> Option<PathBuf> {
    match root.strip_prefix("~/") {
        Some(beneath) => Some(home.join(beneath)),
        None => Path::new(root).is_absolute().then(|| PathBuf::from(root)),
    }
}

/// A value as a refusal names it: a string as written, escaped, and
/// anything else by what it is not.
fn named(value: &Value) -> String {
    match value.as_str() {
        Some(text) => format!("{text:?}"),
        None => "not a string".to_string(),
    }
}

/// `inboxes` as written in `value`: a list of millpond's names of the
/// inboxes this host keeps, each a string that is not empty and named
/// once, refused by `refuse` otherwise.
fn inboxes(
    value: &Spanned<Value>,
    refuse: &impl Fn(usize, String) -> String,
) -> Result<Vec<String>, String> {
    let at = value.span().start;
    let words = "`inboxes` is a list of the names millpond's host configuration gives \
                 the inboxes this host keeps";
    let Some(list) = value.get_ref().as_array() else {
        return Err(refuse(at, words.to_string()));
    };
    let mut names: Vec<String> = Vec::new();
    for entry in list {
        match entry.as_str() {
            Some(name) if !name.is_empty() && !names.iter().any(|named| named == name) => {
                names.push(name.to_string());
            }
            Some(name) if !name.is_empty() => {
                return Err(refuse(at, format!("`inboxes` names {name:?} twice")));
            }
            _ => {
                return Err(refuse(
                    at,
                    format!("{words}, and holds {} among them", named_entry(entry)),
                ))
            }
        }
    }
    Ok(names)
}

/// An entry of a list as a refusal names it: its text, or what it is.
fn named_entry(value: &Value) -> String {
    match value.as_str() {
        Some("") => "an empty name".to_string(),
        Some(text) => format!("{text:?}"),
        None => format!("a {}", value.type_str()),
    }
}

/// A repository's view, `<repository_root>/<owner>/<name>`.
pub fn view_path(config: &Config, address: &Address) -> PathBuf {
    config
        .repository_root
        .join(address.owner())
        .join(address.name())
}

/// What the runner reads of its environment: the home, and the XDG base
/// directories as set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Env {
    /// `HOME`.
    pub home: PathBuf,
    /// `XDG_CONFIG_HOME`, where it is set.
    pub config_home: Option<PathBuf>,
    /// `XDG_DATA_HOME`, where it is set.
    pub data_home: Option<PathBuf>,
}

impl Env {
    /// The environment `var` gives, refused where `HOME` is unset or
    /// empty.
    pub fn read(var: impl Fn(&str) -> Option<OsString>) -> Result<Env, String> {
        let home = var("HOME")
            .filter(|home| !home.is_empty())
            .ok_or("HOME is not set")?;
        Ok(Env {
            home: home.into(),
            config_home: var("XDG_CONFIG_HOME").map(PathBuf::from),
            data_home: var("XDG_DATA_HOME").map(PathBuf::from),
        })
    }
}

/// The configuration file: the one `--config` names, else
/// `$XDG_CONFIG_HOME/boomdrive/config.toml`, else
/// `~/.config/boomdrive/config.toml`.
pub fn config_path(arg: Option<&Path>, env: &Env) -> PathBuf {
    match arg {
        Some(file) => file.to_path_buf(),
        None => xdg(env.config_home.as_deref(), &env.home, ".config")
            .join("boomdrive")
            .join("config.toml"),
    }
}

/// The runner's data directory, `$XDG_DATA_HOME/boomdrive`, else
/// `~/.local/share/boomdrive`, and no other, whatever else is beside it:
/// nothing on disk is read to choose it, so no folder of an earlier name
/// is looked for
/// (`no-name-from-before-the-rename-survives-in-the-runner-or-the-set`).
pub fn data_dir(env: &Env) -> PathBuf {
    xdg(env.data_home.as_deref(), &env.home, ".local/share").join("boomdrive")
}

/// An XDG base directory: the variable's, else `under` the home. One that
/// is empty or not absolute is taken as unset, as the XDG base directory
/// specification says.
fn xdg(dir: Option<&Path>, home: &Path, under: &str) -> PathBuf {
    match dir {
        Some(dir) if dir.is_absolute() => dir.to_path_buf(),
        _ => home.join(under),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "/c/config.toml";

    fn read(text: &str) -> Result<Config, String> {
        parse(text, Path::new(FILE), Path::new("/h"))
    }

    fn address(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    /// The inboxes a host keeps: `inboxes` names each by millpond's name
    /// for it, in the file's order, and a file that names none keeps none.
    #[test]
    fn the_inboxes_a_host_keeps() {
        let config = read("inboxes = [\"home\", \"work\"]\naccounts = {}\n").unwrap();
        assert_eq!(config.inboxes, ["home", "work"]);
        assert_eq!(read("accounts = {}\n").unwrap().inboxes, [] as [String; 0]);
    }

    /// An inbox named twice or not named: a name given twice, an empty
    /// name or one that is not a string is refused, naming the file and
    /// the line.
    #[test]
    fn an_inbox_named_twice_or_not_named() {
        assert_eq!(
            read("accounts = {}\ninboxes = [\"home\", \"home\"]\n").unwrap_err(),
            "/c/config.toml:2: `inboxes` names \"home\" twice"
        );
        assert_eq!(
            read("inboxes = [\"\"]\naccounts = {}\n").unwrap_err(),
            "/c/config.toml:1: `inboxes` is a list of the names millpond's host configuration \
             gives the inboxes this host keeps, and holds an empty name among them"
        );
        assert_eq!(
            read("inboxes = \"home\"\naccounts = {}\n").unwrap_err(),
            "/c/config.toml:1: `inboxes` is a list of the names millpond's host configuration \
             gives the inboxes this host keeps"
        );
    }

    /// `text`'s drives, each named with its account and its
    /// repositories as written, in the order kept.
    fn drives(text: &str) -> Vec<(String, String, Vec<String>)> {
        read(text)
            .unwrap()
            .accounts
            .iter()
            .flat_map(|account| {
                account.drives.iter().map(|drive| {
                    (
                        account.name.clone(),
                        drive.name.clone(),
                        drive.repositories.iter().map(Address::to_string).collect(),
                    )
                })
            })
            .collect()
    }

    /// One drive: it keeps its repositories, and is the drive of each.
    #[test]
    fn one_drive() {
        let text = "[accounts.own.drives.home]\nrepositories = [\"agentplot/flume\"]\n";
        assert_eq!(
            drives(text),
            [(
                "own".to_string(),
                "home".to_string(),
                vec!["agentplot/flume".to_string()]
            )]
        );
        let config = read(text).unwrap();
        let flume = address("agentplot/flume");
        assert_eq!(
            config.drive_of(&flume).map(|drive| drive.name.as_str()),
            Some("home")
        );
        assert_eq!(config.drive_of(&address("agentplot/sluice")), None);
    }

    /// Drives of two accounts: every drive's repositories are kept in the
    /// file's order, whatever the order of the accounts' and drives'
    /// names.
    #[test]
    fn drives_of_two_accounts() {
        let config = read(
            "[accounts.own.drives.home]\n\
             repositories = [\"agentplot/flume\", \"example/crew\"]\n\
             \n\
             [accounts.client.drives.garden]\n\
             repositories = [\"agentplot/sluice\"]\n",
        )
        .unwrap();
        assert_eq!(
            config
                .repositories()
                .map(Address::to_string)
                .collect::<Vec<_>>(),
            ["agentplot/flume", "example/crew", "agentplot/sluice"]
        );
        assert_eq!(
            config
                .accounts
                .iter()
                .map(|account| account.name.as_str())
                .collect::<Vec<_>>(),
            ["own", "client"]
        );
        assert_eq!(
            config
                .drive_of(&address("AgentPlot/Sluice"))
                .map(|drive| drive.name.as_str()),
            Some("garden")
        );
        assert_eq!(
            drives(
                "[accounts.own.drives.work]\nrepositories = []\n\
                 [accounts.own.drives.home]\nrepositories = []\n"
            )
            .into_iter()
            .map(|(_, drive, _)| drive)
            .collect::<Vec<_>>(),
            ["work", "home"]
        );
    }

    /// One drive in two accounts is refused: a drive's name is given once
    /// on the host.
    #[test]
    fn one_drive_in_two_accounts() {
        assert_eq!(
            read(
                "[accounts.own.drives.home]\nrepositories = []\n\n\
                 [accounts.client.drives.home]\nrepositories = []\n"
            ),
            Err(format!(
                "{FILE}:4: the drive `home` is named by the accounts `own`, on line 1, and \
                 `client`: a drive's name is given once on the host"
            ))
        );
    }

    /// A name out of form is refused, and each edge of the form is tried.
    #[test]
    fn a_name_out_of_form() {
        assert_eq!(
            read("[accounts.own.drives.Home]\nrepositories = []\n"),
            Err(format!(
                "{FILE}:1: `accounts.own.drives` names \"Home\": a drive's name is 1 to 32 \
                 lower-case letters, digits and `-`, starting with a letter"
            ))
        );
        assert_eq!(
            read("\n[accounts.my_own.drives.home]\nrepositories = []\n"),
            Err(format!(
                "{FILE}:2: `accounts` names \"my_own\": an account's name is 1 to 32 \
                 lower-case letters, digits and `-`, starting with a letter"
            ))
        );
        let longest = format!("a{}", "-".repeat(31));
        for good in ["a", "own", "a1-b2", longest.as_str()] {
            assert!(in_form(good), "{good}");
        }
        let too_long = format!("a{}", "b".repeat(32));
        for bad in [
            "",
            "1a",
            "-a",
            "Own",
            "a_b",
            "a.b",
            "a b",
            "\u{e9}t\u{e9}",
            too_long.as_str(),
        ] {
            assert!(!in_form(bad), "{bad}");
        }
    }

    /// An address with no owner is refused: an address is `owner/name`.
    #[test]
    fn an_address_with_no_owner() {
        assert_eq!(
            read("[accounts.own.drives.home]\nrepositories = [\"flume\"]\n"),
            Err(format!(
                "{FILE}:2: `accounts.own.drives.home.repositories` entry \"flume\": an address \
                 is `owner/name`"
            ))
        );
    }

    /// One repository named twice in a drive, in two spellings, is
    /// refused: GitHub compares addresses without case.
    #[test]
    fn one_repository_twice() {
        assert_eq!(
            read(
                "[accounts.own.drives.home]\nrepositories = [\n  \"agentplot/flume\",\n  \
                 \"AgentPlot/flume\",\n]\n"
            ),
            Err(format!(
                "{FILE}:4: the drive `home`'s entry \"agentplot/flume\", on line 3, and the \
                 drive `home`'s entry \"AgentPlot/flume\" are one repository: a repository \
                 belongs to one drive, and GitHub compares addresses without case"
            ))
        );
    }

    /// One repository in two drives, of one account or of two, is
    /// refused: a repository belongs to one drive.
    #[test]
    fn one_repository_in_two_drives() {
        for second in ["own", "client"] {
            assert_eq!(
                read(&format!(
                    "[accounts.own.drives.home]\nrepositories = [\"agentplot/flume\"]\n\n\
                     [accounts.{second}.drives.work]\nrepositories = [\"AgentPlot/flume\"]\n"
                )),
                Err(format!(
                    "{FILE}:5: the drive `home`'s entry \"agentplot/flume\", on line 2, and the \
                     drive `work`'s entry \"AgentPlot/flume\" are one repository: a repository \
                     belongs to one drive, and GitHub compares addresses without case"
                )),
                "{second}"
            );
        }
    }

    /// A file with no `accounts` is refused.
    #[test]
    fn no_accounts() {
        assert_eq!(
            read("repository_root = \"~/Code\"\n"),
            Err(format!(
                "{FILE}: `accounts` is required: the accounts this host serves, each naming \
                 its drives and each drive its repositories, `accounts = {{}}` for none"
            ))
        );
    }

    /// An account with no `drives`.
    #[test]
    fn an_account_with_no_drives() {
        assert_eq!(
            read("accounts = {}\n").map(|config| config.accounts),
            Ok(vec![])
        );
        assert_eq!(
            read("[accounts.own]\n"),
            Err(format!(
                "{FILE}:1: `accounts.own.drives` is required: the account's drives, \
                 `drives = {{}}` for none"
            ))
        );
        assert_eq!(
            drives("[accounts.own]\ndrives = {}\n"),
            Vec::<(String, String, Vec<String>)>::new()
        );
    }

    /// A drive with no list of repositories is refused.
    #[test]
    fn a_drive_with_no_list() {
        assert_eq!(
            read("repository_root = \"~/Code\"\n\n[accounts.own.drives.home]\n"),
            Err(format!(
                "{FILE}:3: `accounts.own.drives.home.repositories` is required: the drive's \
                 repositories, `repositories = []` for none"
            ))
        );
    }

    /// Keeping none: an `accounts` that names no account keeps no
    /// repository.
    #[test]
    fn keeping_none() {
        let config = read("accounts = {}\n").unwrap();
        assert_eq!(config.accounts, vec![]);
        assert_eq!(config.repositories().count(), 0);
        assert_eq!(read("[accounts]\n").unwrap().accounts, vec![]);
    }

    /// A drive keeping none: an empty list is a drive with no repository.
    #[test]
    fn a_drive_keeping_none() {
        assert_eq!(
            drives("[accounts.own.drives.home]\nrepositories = []\n"),
            [("own".to_string(), "home".to_string(), vec![])]
        );
    }

    /// `config`'s drives, each named with its account and the cloud drive
    /// it names, in the order kept.
    fn cloud_ids(config: &Config) -> Vec<(String, String, Option<String>)> {
        config
            .accounts
            .iter()
            .flat_map(|account| {
                account.drives.iter().map(|drive| {
                    (
                        account.name.clone(),
                        drive.name.clone(),
                        drive.cloud_id.clone(),
                    )
                })
            })
            .collect()
    }

    /// A drive naming its cloud drive keeps its `cloud_id` beside its
    /// repositories.
    #[test]
    fn a_drive_naming_its_cloud_drive() {
        let text = "[accounts.own.drives.home]\n\
                    repositories = [\"agentplot/flume\"]\n\
                    cloud_id = \"drv-a\"\n";
        assert_eq!(
            drives(text),
            [(
                "own".to_string(),
                "home".to_string(),
                vec!["agentplot/flume".to_string()]
            )]
        );
        assert_eq!(
            cloud_ids(&read(text).unwrap()),
            [(
                "own".to_string(),
                "home".to_string(),
                Some("drv-a".to_string())
            )]
        );
    }

    /// A drive naming no cloud drive has no `cloud_id`.
    #[test]
    fn a_drive_naming_no_cloud_drive() {
        let config =
            read("[accounts.own.drives.home]\nrepositories = [\"agentplot/flume\"]\n").unwrap();
        assert_eq!(
            cloud_ids(&config),
            [("own".to_string(), "home".to_string(), None)]
        );
    }

    /// A cloud id of nothing: an empty string, and a value that is no
    /// string, refused by its path and its line.
    #[test]
    fn a_cloud_id_of_nothing() {
        for (value, what) in [("\"\"", "is empty"), ("7", "is not a string")] {
            assert_eq!(
                read(&format!(
                    "[accounts.own.drives.home]\nrepositories = []\ncloud_id = {value}\n"
                )),
                Err(format!(
                    "{FILE}:3: `accounts.own.drives.home.cloud_id` {what}: a drive's cloud id \
                     is the id `host.toml` names its drive in the cloud by, a string that is \
                     not empty"
                )),
                "{value}"
            );
        }
    }

    /// Two drives naming one cloud drive are both read, each with it.
    #[test]
    fn two_drives_naming_one_cloud_drive() {
        let config = read(
            "[accounts.own.drives.home]\nrepositories = []\ncloud_id = \"drv-a\"\n\n\
             [accounts.own.drives.work]\nrepositories = []\ncloud_id = \"drv-a\"\n",
        )
        .unwrap();
        assert_eq!(
            cloud_ids(&config),
            [
                (
                    "own".to_string(),
                    "home".to_string(),
                    Some("drv-a".to_string())
                ),
                (
                    "own".to_string(),
                    "work".to_string(),
                    Some("drv-a".to_string())
                ),
            ]
        );
    }

    /// Each level is a table, and a drive's `repositories` a list of
    /// strings, each refused by its path.
    #[test]
    fn a_level_of_another_kind_is_named_by_its_path() {
        for (text, refusal) in [
            ("accounts = []\n", "1: `accounts` is not a table"),
            (
                "accounts = { own = 3 }\n",
                "1: `accounts.own` is not a table",
            ),
            (
                "[accounts.own]\ndrives = []\n",
                "2: `accounts.own.drives` is not a table",
            ),
            (
                "[[accounts.own.drives.home]]\nrepositories = []\n",
                "1: `accounts.own.drives.home` is not a table",
            ),
            (
                "[accounts.own.drives.home]\nrepositories = \"agentplot/flume\"\n",
                "2: `accounts.own.drives.home.repositories` is not a list",
            ),
            (
                "[accounts.own.drives.home]\nrepositories = [3]\n",
                "2: `accounts.own.drives.home.repositories` entry is not a string: an address \
                 is `owner/name`",
            ),
        ] {
            assert_eq!(read(text), Err(format!("{FILE}:{refusal}")), "{text}");
        }
    }

    #[test]
    fn a_home_relative_root() {
        let config = read("repository_root = \"~/src\"\naccounts = {}\n").unwrap();
        assert_eq!(config.repository_root, Path::new("/h/src"));
    }

    #[test]
    fn a_relative_root() {
        for (root, named) in [("Code", "\"Code\""), ("$HOME/Code", "\"$HOME/Code\"")] {
            assert_eq!(
                read(&format!("accounts = {{}}\nrepository_root = \"{root}\"\n")),
                Err(format!(
                    "{FILE}:2: `repository_root` is {named}: a repository root is an absolute \
                     path or begins with `~/`"
                ))
            );
        }
    }

    #[test]
    fn no_period() {
        assert_eq!(
            read("accounts = {}\n").unwrap().fetch_interval,
            Duration::from_secs(120)
        );
    }

    /// With no `code_workspaces`, or with it `false`, no drive has a
    /// workspace.
    #[test]
    fn no_workspaces_setting() {
        let config =
            read("[accounts.own.drives.home]\nrepositories = [\"agentplot/flume\"]\n").unwrap();
        assert!(!config.code_workspaces);
        let config = read("code_workspaces = false\naccounts = {}\n").unwrap();
        assert!(!config.code_workspaces);
    }

    /// Workspaces asked for in words are refused, and a number alike:
    /// `code_workspaces` is `true` or `false`.
    #[test]
    fn workspaces_asked_for_in_words() {
        for (value, named) in [("\"yes\"", "\"yes\""), ("1", "not a string")] {
            assert_eq!(
                read(&format!("accounts = {{}}\ncode_workspaces = {value}\n")),
                Err(format!(
                    "{FILE}:2: `code_workspaces` is {named}: it is `true` or `false`"
                ))
            );
        }
    }

    #[test]
    fn a_period_of_nothing() {
        for interval in ["0m", "soon"] {
            assert_eq!(
                read(&format!(
                    "accounts = {{}}\nfetch_interval = \"{interval}\"\n"
                )),
                Err(format!(
                    "{FILE}:2: `fetch_interval` is \"{interval}\": an interval is `<n>s`, \
                     `<n>m` or `<n>h`, with n above zero"
                ))
            );
        }
    }

    #[test]
    fn a_misspelt_key() {
        let refusal = read("accounts = {}\nrepositories_root = \"~/Code\"\n").unwrap_err();
        assert!(
            refusal.starts_with(&format!("{FILE}:2: unknown field `repositories_root`")),
            "{refusal}"
        );
    }

    #[test]
    fn a_stream_named() {
        assert_eq!(
            read("accounts = {}\nstream = \"work\"\n"),
            Err(format!(
                "{FILE}:2: unknown field `stream`: streams are Flume's host configuration"
            ))
        );
        assert_eq!(
            read("accounts = {}\n\n[streams]\nwork = 2\n"),
            Err(format!(
                "{FILE}:3: unknown field `streams`: streams are Flume's host configuration"
            ))
        );
    }

    #[test]
    fn a_kinds_file_named() {
        assert_eq!(
            read("accounts = {}\nkinds = { crew = \"/k/kinds.toml\" }\n"),
            Err(format!(
                "{FILE}:2: unknown field `kinds`: kinds are Flume's host configuration"
            ))
        );
        for key in ["kind", "kinds_file"] {
            assert_eq!(
                read(&format!("accounts = {{}}\n{key} = \"change\"\n")),
                Err(format!(
                    "{FILE}:2: unknown field `{key}`: kinds are Flume's host configuration"
                ))
            );
        }
    }

    #[test]
    fn a_key_of_before() {
        assert_eq!(
            read("views = \"~/Code\"\nfetch_every = \"2m\"\naccounts = {}\n"),
            Err(format!(
                "{FILE}:1: unknown field `views`: `repository_root` holds it now; \
                 unknown field `fetch_every`, on line 2: `fetch_interval` holds it now"
            ))
        );
        assert_eq!(
            read("accounts = {}\nfetch_every = \"2m\"\n"),
            Err(format!(
                "{FILE}:2: unknown field `fetch_every`: `fetch_interval` holds it now"
            ))
        );
        assert_eq!(
            read(
                "views = \"~/Code\"\nfetch_every = \"2m\"\n\
                 repositories = [\"agentplot/flume\"]\n"
            ),
            Err(format!(
                "{FILE}:1: unknown field `views`: `repository_root` holds it now; \
                 unknown field `fetch_every`, on line 2: `fetch_interval` holds it now; \
                 unknown field `repositories`, on line 3: `accounts` holds it now, each \
                 repository named under its drive"
            ))
        );
    }

    /// The flat `repositories` of before is refused, naming `accounts`,
    /// before what else is wrong, `accounts` missing among it.
    #[test]
    fn a_flat_list_of_before() {
        for text in [
            "repositories = [\"agentplot/flume\"]\n",
            "repositories = [\"agentplot/flume\"]\naccounts = {}\n",
        ] {
            assert_eq!(
                read(text),
                Err(format!(
                    "{FILE}:1: unknown field `repositories`: `accounts` holds it now, each \
                     repository named under its drive"
                )),
                "{text}"
            );
        }
    }

    /// A key a drive does not hold is refused by its path, its value in
    /// no output.
    #[test]
    fn a_key_in_a_drive() {
        let refusal =
            read("[accounts.own.drives.home]\nrepositories = []\nmachine = \"elsewhere\"\n");
        assert_eq!(
            refusal,
            Err(format!(
                "{FILE}:3: unknown field `accounts.own.drives.home.machine`: a drive holds \
                 only `repositories` and `cloud_id`"
            ))
        );
        let refusal =
            read("[accounts.own.drives.home]\nrepositories = []\ntoken = \"ghp_n0t4r34lt0k3n\"\n")
                .unwrap_err();
        assert!(!refusal.contains("ghp_n0t4r34lt0k3n"), "{refusal}");
    }

    /// A key an account does not hold is refused by its path, its value
    /// in no output.
    #[test]
    fn a_key_in_an_account() {
        let refusal = read(
            "[accounts.own]\nstate = \"example/state\"\n\n\
             [accounts.own.drives.home]\nrepositories = []\n",
        );
        assert_eq!(
            refusal,
            Err(format!(
                "{FILE}:2: unknown field `accounts.own.state`: an account holds only `drives` and \
                 `control_plane`"
            ))
        );
        assert!(!refusal.unwrap_err().contains("example/state"));
    }

    /// A stream in a drive is refused as Flume's host configuration, and
    /// each key of Flume's alike in a drive or an account.
    #[test]
    fn a_stream_in_a_drive() {
        assert_eq!(
            read("[accounts.own.drives.home]\nrepositories = []\nstream = \"home\"\n"),
            Err(format!(
                "{FILE}:3: unknown field `accounts.own.drives.home.stream`: streams are \
                 Flume's host configuration"
            ))
        );
        for (key, words) in [
            ("streams", "streams are Flume's host configuration"),
            ("kind", "kinds are Flume's host configuration"),
            ("kinds", "kinds are Flume's host configuration"),
            ("kinds_file", "kinds are Flume's host configuration"),
        ] {
            assert_eq!(
                read(&format!(
                    "[accounts.own]\n{key} = \"x\"\n\n[accounts.own.drives.home]\nrepositories = []\n"
                )),
                Err(format!("{FILE}:2: unknown field `accounts.own.{key}`: {words}")),
                "{key}"
            );
            assert_eq!(
                read(&format!(
                    "[accounts.own.drives.home]\n{key} = \"x\"\nrepositories = []\n"
                )),
                Err(format!(
                    "{FILE}:2: unknown field `accounts.own.drives.home.{key}`: {words}"
                )),
                "{key}"
            );
        }
    }

    #[test]
    fn a_key_held_elsewhere_is_named_before_what_else_is_wrong() {
        assert_eq!(
            read("views = 3\n"),
            Err(format!(
                "{FILE}:1: unknown field `views`: `repository_root` holds it now"
            ))
        );
        let refusal = read("accounts = {}\nviews = \"~/Code\"\nghp_n0t4r34lt0k3n\n").unwrap_err();
        assert!(refusal.starts_with(&format!("{FILE}:3: ")), "{refusal}");
        assert!(!refusal.contains("ghp_n0t4r34lt0k3n"), "{refusal}");
    }

    #[test]
    fn a_token() {
        let refusal = read("accounts = {}\ntoken = \"ghp_n0t4r34lt0k3n\"\n").unwrap_err();
        assert!(
            refusal.starts_with(&format!("{FILE}:2: unknown field `token`")),
            "{refusal}"
        );
        assert!(!refusal.contains("ghp_n0t4r34lt0k3n"), "{refusal}");
    }

    #[test]
    fn a_broken_file_is_named_by_its_line_and_never_quoted() {
        let refusal = read("accounts = {}\nghp_n0t4r34lt0k3n\n").unwrap_err();
        assert!(refusal.starts_with(&format!("{FILE}:2: ")), "{refusal}");
        assert!(!refusal.contains("ghp_n0t4r34lt0k3n"), "{refusal}");
    }

    #[test]
    fn a_value_of_another_kind_is_named_by_its_key() {
        assert_eq!(
            read("accounts = {}\nrepository_root = 3\n"),
            Err(format!(
                "{FILE}:2: `repository_root` is not a string: a repository root is an \
                 absolute path or begins with `~/`"
            ))
        );
    }

    #[test]
    fn a_whole_file() {
        assert_eq!(
            read(
                "repository_root = \"/srv/code\"\nfetch_interval = \"90s\"\n\
                 code_workspaces = true\n\
                 \n\
                 [accounts.own.drives.home]\n\
                 repositories = [\"agentplot/flume\", \"example/crew\"]\n"
            ),
            Ok(Config {
                repository_root: PathBuf::from("/srv/code"),
                fetch_interval: Duration::from_secs(90),
                code_workspaces: true,
                accounts: vec![Account {
                    name: "own".to_string(),
                    control_plane: None,
                    drives: vec![Drive {
                        name: "home".to_string(),
                        repositories: vec![address("agentplot/flume"), address("example/crew")],
                        cloud_id: None,
                        registered: Vec::new(),
                        registered_cloud_id: None,
                        tied: Vec::new(),
                    }],
                }],
                control_plane: None,
                forge: None,
                inboxes: Vec::new(),
                local: LocalLayer::NoFile,
                attached_drives: Vec::new(),
                registered: RegisteredLayer::Unread,
            })
        );
    }

    /// The App named: `~/` expanded against the home, and the key file not
    /// read.
    #[test]
    fn the_app_named() {
        let config = read(
            "accounts = {}\n\n[forge]\napp_id = 1\nkey_file = \"~/.config/boomdrive/app.pem\"\n",
        )
        .unwrap();
        assert_eq!(
            config.forge,
            Some(ForgeApp {
                app_id: 1,
                key_file: PathBuf::from("/h/.config/boomdrive/app.pem"),
            })
        );
        let config =
            read("accounts = {}\n\n[forge]\napp_id = 0x10\nkey_file = \"/etc/app.pem\"\n").unwrap();
        assert_eq!(
            config.forge,
            Some(ForgeApp {
                app_id: 16,
                key_file: PathBuf::from("/etc/app.pem"),
            })
        );
    }

    /// With no `[forge]`, no App is named.
    #[test]
    fn no_app_named() {
        assert_eq!(read("accounts = {}\n").unwrap().forge, None);
        assert_eq!(read(CONTROL_PLANE).unwrap().forge, None);
    }

    /// A key file missing from `[forge]` is refused, and the App's id
    /// missing alike.
    #[test]
    fn a_key_file_missing_from_the_forge_table() {
        let refusal = read("accounts = {}\n\n[forge]\napp_id = 1\n").unwrap_err();
        assert_eq!(
            refusal,
            format!(
                "{FILE}:3: `forge.key_file` is required: the path of the Boomdrive App's \
                 private key"
            )
        );
        let refusal = read("accounts = {}\n\n[forge]\nkey_file = \"/etc/app.pem\"\n").unwrap_err();
        assert_eq!(
            refusal,
            format!("{FILE}:3: `forge.app_id` is required: the Boomdrive App's id")
        );
    }

    #[test]
    fn an_app_id_that_is_no_positive_integer() {
        for app_id in ["0", "-3", "\"12\"", "1.5", "true"] {
            assert_eq!(
                read(&format!(
                    "accounts = {{}}\n\n[forge]\napp_id = {app_id}\nkey_file = \"/etc/app.pem\"\n"
                )),
                Err(format!(
                    "{FILE}:4: `forge.app_id` is not a positive integer: it is the Boomdrive \
                     App's id"
                )),
                "{app_id}"
            );
        }
    }

    /// A key's text in `[forge]` is refused, named by its path, its value
    /// in no output.
    #[test]
    fn a_keys_text_in_the_forge_table() {
        let refusal = read(
            "accounts = {}\n\n[forge]\napp_id = 1\nkey_file = \"/etc/app.pem\"\n\
             key = \"-----BEGIN RSA PRIVATE KEY-----\"\n",
        )
        .unwrap_err();
        assert_eq!(
            refusal,
            format!(
                "{FILE}:6: unknown field `forge.key`: `[forge]` holds only `app_id` and \
                 `key_file`, where the App's key is kept and never the key"
            )
        );
        assert!(!refusal.contains("BEGIN"), "{refusal}");
    }

    /// A key file in the Nix store, which every user reads, is refused.
    #[test]
    fn a_key_file_in_the_store() {
        for key_file in ["/nix/store/abc-app.pem", "/nix//store/abc-app.pem"] {
            assert_eq!(
                read(&format!(
                    "accounts = {{}}\n\n[forge]\napp_id = 1\nkey_file = {key_file:?}\n"
                )),
                Err(format!(
                    "{FILE}:5: `forge.key_file` lies in the Nix store, which every user \
                     reads: name a path outside it"
                )),
                "{key_file}"
            );
        }
        assert!(
            read("accounts = {}\n\n[forge]\napp_id = 1\nkey_file = \"/nix/stores/app.pem\"\n")
                .is_ok()
        );
    }

    /// A relative key file is refused, and a key file of another kind,
    /// never quoted.
    #[test]
    fn a_relative_key_file() {
        for key_file in [
            "\"keys/app.pem\"",
            "\"$HOME/app.pem\"",
            "\"-----BEGIN RSA\"",
        ] {
            let refusal = read(&format!(
                "accounts = {{}}\n\n[forge]\napp_id = 1\nkey_file = {key_file}\n"
            ))
            .unwrap_err();
            assert_eq!(
                refusal,
                format!(
                    "{FILE}:5: `forge.key_file` is not a path the runner reads: the App's key \
                     file is an absolute path or begins with `~/`"
                ),
                "{key_file}"
            );
        }
        assert_eq!(
            read("accounts = {}\n\n[forge]\napp_id = 1\nkey_file = 3\n"),
            Err(format!(
                "{FILE}:5: `forge.key_file` is not a string: it is the path of the App's \
                 private key"
            ))
        );
    }

    #[test]
    fn forge_that_is_not_a_table() {
        assert_eq!(
            read("accounts = {}\nforge = \"/etc/app.pem\"\n"),
            Err(format!("{FILE}:2: `forge` is not a table"))
        );
    }

    /// The App beside a hosted control plane, which holds the App, is
    /// refused, and kept beside crew's.
    #[test]
    fn the_app_beside_a_hosted_control_plane() {
        let text = format!(
            "{}\n[forge]\napp_id = 1\nkey_file = \"/etc/app.pem\"\n",
            hosted("", &["home"])
        );
        assert_eq!(
            read(&text),
            Err(format!(
                "{FILE}:13: `forge` names the Boomdrive App's key, but the control plane \
                 `hosted` holds the App and mints this host's forge tokens, and every account \
                 names it: no App's key or id is on its host"
            ))
        );
        let crew = format!("{CONTROL_PLANE}\n[forge]\napp_id = 1\nkey_file = \"/etc/app.pem\"\n");
        assert!(read(&crew).unwrap().forge.is_some());
    }

    /// The App beside crew and a hosted control plane: an account under
    /// crew keeps `[forge]` beside an account under the cloud.
    #[test]
    fn the_app_beside_crew_and_a_hosted_control_plane() {
        let text = format!("{SIDE_BY_SIDE}\n[forge]\napp_id = 1\nkey_file = \"/etc/app.pem\"\n");
        assert_eq!(read(&text).unwrap().forge.map(|app| app.app_id), Some(1));
    }

    /// The App in the local layer: the local layer is not taken, naming
    /// `forge`.
    #[test]
    fn the_app_in_the_local_layer() {
        let managed = in_drive("home", &["agentplot/flume"]);
        let config = layers(&managed, Some("[forge]\napp_id = 1\n")).unwrap();
        assert_eq!(config.local, for_keys(&["forge"]));
        assert_eq!(config.forge, None);

        let managed = format!("{managed}\n[forge]\napp_id = 1\nkey_file = \"/etc/app.pem\"\n");
        let config = layers(
            &managed,
            Some("[forge]\napp_id = 2\nkey_file = \"/etc/other.pem\"\n"),
        )
        .unwrap();
        assert_eq!(config.local, for_keys(&["forge"]));
        assert_eq!(config.forge.map(|app| app.app_id), Some(1));
    }

    /// An account under crew, with crew's `[control_plane]` table.
    const CONTROL_PLANE: &str = "[accounts.own]
control_plane = \"crew\"
drives = {}

[control_plane]
poll_interval = \"1m\"

[control_plane.crew]
host = \"host-a\"

[[control_plane.crew.partitions]]
label = \"home\"
state_repository = \"example/home-state\"
";

    /// The account `own` under crew and the account `cloud` under a
    /// hosted control plane, side by side.
    const SIDE_BY_SIDE: &str = "[accounts.own]
control_plane = \"crew\"
drives.home.repositories = [\"agentplot/flume\"]

[accounts.cloud]
control_plane = \"hosted\"
drives.garden.repositories = [\"example/app\"]

[control_plane.crew]
host = \"host-a\"

[[control_plane.crew.partitions]]
label = \"home\"
state_repository = \"example/home-state\"

[control_plane.hosted]
url = \"https://control.example\"

[[control_plane.hosted.partitions]]
label = \"cloud\"
repositories = [\"example/app\"]
";

    /// crew named: the table of the plane an account names is handed on
    /// whole.
    #[test]
    fn the_control_plane_named() {
        let config = read(CONTROL_PLANE).unwrap();
        let own: Table = toml::from_str(
            "host = \"host-a\"\n\n[[partitions]]\nlabel = \"home\"\n\
             state_repository = \"example/home-state\"\n",
        )
        .unwrap();
        assert_eq!(
            config.control_plane,
            Some(ControlPlaneTable {
                poll_interval: Duration::from_secs(60),
                implementations: vec![("crew".to_string(), own)],
            })
        );
        assert_eq!(config.accounts[0].control_plane.as_deref(), Some("crew"));
    }

    /// crew and a cloud side by side: each account names its own control
    /// plane, and each table is held, in the file's order.
    #[test]
    fn crew_and_a_cloud_side_by_side() {
        let config = read(SIDE_BY_SIDE).unwrap();
        let planes: Vec<(&str, Option<&str>)> = config
            .accounts
            .iter()
            .map(|account| (account.name.as_str(), account.control_plane.as_deref()))
            .collect();
        assert_eq!(planes, [("own", Some("crew")), ("cloud", Some("hosted"))]);
        let table = config.control_plane.unwrap();
        let words: Vec<&str> = table
            .implementations
            .iter()
            .map(|(word, _)| word.as_str())
            .collect();
        assert_eq!(words, ["crew", "hosted"]);
        assert_eq!(
            table.table("hosted").unwrap()["url"].as_str(),
            Some("https://control.example")
        );
    }

    /// With no `[control_plane]`, and no account naming one, no control
    /// plane is read.
    #[test]
    fn no_control_plane() {
        let config = read("accounts = {}\n").unwrap();
        assert_eq!(config.control_plane, None);
        let config = read(&in_drive("home", &["agentplot/flume"])).unwrap();
        assert_eq!(config.accounts[0].control_plane, None);
    }

    /// A type of before: `type` is refused, naming where each account's
    /// plane is named.
    #[test]
    fn a_type_of_before() {
        let text = CONTROL_PLANE.replace("[control_plane]\n", "[control_plane]\ntype = \"crew\"\n");
        assert_eq!(
            read(&text),
            Err(format!(
                "{FILE}:6: `type` in `[control_plane]` is gone: each account names its control \
                 plane, `accounts.<account>.control_plane`, and `[control_plane]` holds the \
                 table of each"
            ))
        );
    }

    /// A control plane's table that no account names is refused.
    #[test]
    fn a_table_no_account_names() {
        let text = format!(
            "{CONTROL_PLANE}\n[control_plane.hosted]\nurl = \"https://control.example\"\n\
             partitions = []\n"
        );
        assert_eq!(
            read(&text),
            Err(format!(
                "{FILE}:15: `[control_plane.hosted]` serves no account: name it in each account \
                 it serves, `accounts.<account>.control_plane = \"hosted\"`"
            ))
        );
    }

    /// `[control_plane]` holding no control plane's table is refused.
    #[test]
    fn a_control_plane_table_of_no_plane() {
        assert_eq!(
            read("accounts = {}\n\n[control_plane]\npoll_interval = \"30s\"\n"),
            Err(format!(
                "{FILE}:3: `[control_plane]` holds no control plane's table: it holds \
                 `[control_plane.<type>]` for each control plane an account names, of `crew`, \
                 `hosted`"
            ))
        );
    }

    /// A plane an account names that `[control_plane]` holds no table of
    /// is refused.
    #[test]
    fn a_plane_with_no_table() {
        let text = CONTROL_PLANE.replace("control_plane = \"crew\"", "control_plane = \"hosted\"");
        assert_eq!(
            read(&text),
            Err(format!(
                "{FILE}:2: `accounts.own.control_plane` is \"hosted\", and `[control_plane]` \
                 holds no `[control_plane.hosted]`, its table"
            ))
        );
    }

    /// A plane this binary does not carry is refused, naming the ones it
    /// carries, and a plane that is no string alike.
    #[test]
    fn a_plane_this_binary_does_not_carry() {
        let text = CONTROL_PLANE.replace("control_plane = \"crew\"", "control_plane = \"cloud\"");
        assert_eq!(
            read(&text),
            Err(format!(
                "{FILE}:2: `accounts.own.control_plane` is \"cloud\", a control plane this \
                 binary does not carry: it carries `crew`, `hosted`"
            ))
        );
        let text = CONTROL_PLANE.replace("control_plane = \"crew\"", "control_plane = 3");
        assert_eq!(
            read(&text),
            Err(format!(
                "{FILE}:2: `accounts.own.control_plane` is not a string: it is the word of a \
                 control plane"
            ))
        );
    }

    /// A plane in the local layer: the local layer sets no account's
    /// plane, and is not taken for it.
    #[test]
    fn a_plane_in_the_local_layer() {
        let config = layers(
            CONTROL_PLANE,
            Some("[accounts.own]\ncontrol_plane = \"hosted\"\n"),
        )
        .unwrap();
        assert_eq!(config.local, for_keys(&["accounts.own.control_plane"]));
        assert_eq!(config.accounts[0].control_plane.as_deref(), Some("crew"));
    }

    /// With no `poll_interval`, a control pass is made each minute.
    #[test]
    fn no_poll_interval() {
        let text = CONTROL_PLANE.replace("poll_interval = \"1m\"\n", "");
        let table = read(&text).unwrap().control_plane.unwrap();
        assert_eq!(table.poll_interval, Duration::from_secs(60));
    }

    #[test]
    fn poll_intervals() {
        for (interval, seconds) in [("30s", 30), ("5m", 300), ("1h", 3600)] {
            let text = CONTROL_PLANE.replace("\"1m\"", &format!("\"{interval}\""));
            let table = read(&text).unwrap().control_plane.unwrap();
            assert_eq!(
                table.poll_interval,
                Duration::from_secs(seconds),
                "{interval}"
            );
        }
    }

    /// A poll interval of nothing, of words or of a number, is refused.
    #[test]
    fn a_poll_interval_of_nothing() {
        for (interval, named) in [
            ("\"0s\"", "\"0s\""),
            ("\"soon\"", "\"soon\""),
            ("60", "not a string"),
        ] {
            let text = CONTROL_PLANE.replace("\"1m\"", interval);
            assert_eq!(
                read(&text),
                Err(format!(
                    "{FILE}:6: `poll_interval` is {named}: an interval is `<n>s`, `<n>m` or \
                     `<n>h`, with n above zero"
                ))
            );
        }
    }

    /// `[control_plane]` holds `poll_interval` and the table of each
    /// control plane an account names, and a key of anything else is
    /// refused, its value in no output.
    #[test]
    fn a_key_the_control_plane_table_does_not_hold() {
        let text = CONTROL_PLANE.replace(
            "poll_interval = \"1m\"\n",
            "poll_interval = \"1m\"\ntoken = \"ghp_n0t4r34lt0k3n\"\n",
        );
        assert_eq!(
            read(&text),
            Err(format!(
                "{FILE}:7: unknown field `token` in `[control_plane]`: it holds \
                 `poll_interval` and the table of each control plane an account names, of \
                 `crew`, `hosted`"
            ))
        );
    }

    #[test]
    fn a_control_plane_of_another_kind_is_named_by_its_key() {
        assert_eq!(
            read("accounts = {}\ncontrol_plane = \"crew\"\n"),
            Err(format!("{FILE}:2: `control_plane` is not a table"))
        );
        assert_eq!(
            read("accounts.own.drives = {}\naccounts.own.control_plane = \"crew\"\n[control_plane]\ncrew = 3\n"),
            Err(format!(
                "{FILE}:4: `crew` in `[control_plane]` is not a table: it is \
                 `[control_plane.crew]`, the implementation's own table"
            ))
        );
    }

    #[test]
    fn addresses() {
        for good in ["a/b", "agent-plot/flu.me_2", "A1/x.y.z"] {
            assert!(Address::parse(good).is_ok(), "{good}");
        }
        for bad in [
            "flume", "a/b/c", "/b", "-a/b", "a-/b", "a_b/c", "a/", "a/.", "a/..", "a/b.git",
            "a/b.GIT", "a/b c",
        ] {
            assert!(Address::parse(bad).is_err(), "{bad}");
        }
        assert_eq!(address("AgentPlot/Flume"), address("agentplot/flume"));
        assert_eq!(address("AgentPlot/Flume").to_string(), "AgentPlot/Flume");
    }

    #[test]
    fn intervals() {
        for (text, seconds) in [("30s", 30), ("2m", 120), ("1h", 3600)] {
            assert_eq!(
                Interval::parse(text).map(Interval::duration),
                Some(Duration::from_secs(seconds))
            );
        }
        for bad in [
            "",
            "m",
            "0s",
            "2",
            "2d",
            "-1m",
            "+1m",
            "1.5h",
            " 2m",
            "99999999999999999h",
        ] {
            assert_eq!(Interval::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_file_and_the_data_directory() {
        let env = |config: Option<&str>, data: Option<&str>| Env {
            home: PathBuf::from("/h"),
            config_home: config.map(PathBuf::from),
            data_home: data.map(PathBuf::from),
        };
        let unset = env(None, None);
        assert_eq!(
            config_path(None, &unset),
            Path::new("/h/.config/boomdrive/config.toml")
        );
        assert_eq!(data_dir(&unset), Path::new("/h/.local/share/boomdrive"));
        let set = env(Some("/x/config"), Some("/x/data"));
        assert_eq!(
            config_path(None, &set),
            Path::new("/x/config/boomdrive/config.toml")
        );
        assert_eq!(data_dir(&set), Path::new("/x/data/boomdrive"));
        assert_eq!(
            config_path(Some(Path::new("/etc/boomdrive.toml")), &set),
            Path::new("/etc/boomdrive.toml")
        );
        for unusable in ["", "relative"] {
            let taken_as_unset = env(Some(unusable), Some(unusable));
            assert_eq!(
                config_path(None, &taken_as_unset),
                config_path(None, &unset)
            );
            assert_eq!(data_dir(&taken_as_unset), data_dir(&unset));
        }
    }

    #[test]
    fn the_data_directory_is_the_runners_own() {
        let under = tempfile::tempdir().unwrap();
        let env = Env {
            home: PathBuf::from("/h"),
            config_home: None,
            data_home: Some(under.path().to_path_buf()),
        };
        let own = under.path().join("boomdrive");
        assert_eq!(data_dir(&env), own, "nothing is there");
        let other = under.path().join("other");
        std::fs::create_dir_all(other.join("repositories")).unwrap();
        std::fs::create_dir_all(other.join("control")).unwrap();
        std::fs::write(other.join("control").join("report.json"), "{}").unwrap();
        assert_eq!(data_dir(&env), own, "another folder is beside it");
        std::fs::create_dir(&own).unwrap();
        assert_eq!(data_dir(&env), own, "its own folder is made");
    }

    const LOCAL: &str = "/c/config.local.toml";

    /// The managed layer `managed` with the local layer `local` over it.
    fn layers(managed: &str, local: Option<&str>) -> Result<Config, String> {
        parse_layers(
            managed,
            Path::new(FILE),
            local,
            Path::new(LOCAL),
            Path::new("/h"),
        )
    }

    /// The repositories `config` keeps, as written.
    fn kept(config: &Config) -> Vec<String> {
        config.repositories().map(ToString::to_string).collect()
    }

    /// The files read alone register nothing: the managed layer alone, and
    /// with a local layer over it, give no drive of the attachments' own,
    /// no drive a registered repository, and the registered layer unread.
    #[test]
    fn the_files_read_alone_register_nothing() {
        let managed = "[accounts.own.drives.home]\n\
                       repositories = [\"agentplot/flume\"]\n\
                       cloud_id = \"drv-a\"\n";
        let local = "[accounts.own.drives.home]\n\
                     repositories = [\"example/crew\"]\n";
        for config in [
            read(managed).unwrap(),
            layers(managed, None).unwrap(),
            layers(managed, Some(local)).unwrap(),
            layers(managed, Some("not = [toml")).unwrap(),
        ] {
            assert_eq!(config.attached_drives, []);
            assert_eq!(config.registered, RegisteredLayer::Unread);
            assert!(config.drives().all(|drive| drive.registered.is_empty()));
            assert_eq!(config.drives().count(), config.configured_drives().count());
        }
        assert_eq!(
            kept(&layers(managed, Some(local)).unwrap()),
            ["agentplot/flume", "example/crew"]
        );
    }

    /// The files read alone take no cloud drive: each drive of the managed
    /// layer alone, and with a local layer over it, takes none and ties
    /// for none, and names the cloud drive its `cloud_id` names, or none.
    #[test]
    fn the_files_read_alone_take_no_cloud_drive() {
        let managed = "[accounts.own.drives.home]\n\
                       repositories = [\"agentplot/flume\"]\n\
                       cloud_id = \"drv-a\"\n\
                       [accounts.own.drives.garden]\n\
                       repositories = [\"example/crew\"]\n";
        let local = "[accounts.own.drives.work]\n\
                     repositories = [\"example/openmob\"]\n";
        for config in [
            read(managed).unwrap(),
            layers(managed, None).unwrap(),
            layers(managed, Some(local)).unwrap(),
            layers(managed, Some("not = [toml")).unwrap(),
        ] {
            for drive in config.drives() {
                assert_eq!(drive.registered_cloud_id, None, "{}", drive.name);
                assert!(drive.tied.is_empty(), "{}", drive.name);
                assert_eq!(drive.cloud(), drive.cloud_id.as_deref(), "{}", drive.name);
            }
            let clouds: Vec<Option<&str>> = config.drives().map(Drive::cloud).collect();
            assert_eq!(clouds[..2], [Some("drv-a"), None]);
        }
    }

    /// A cloud id comes before the one a drive takes: a drive names its
    /// `cloud_id` where it holds one, else the cloud drive it takes, else
    /// none.
    #[test]
    fn a_cloud_id_comes_before_the_one_a_drive_takes() {
        let drive = |cloud_id: Option<&str>, taken: Option<&str>| Drive {
            name: "home".to_string(),
            repositories: vec![address("agentplot/flume")],
            cloud_id: cloud_id.map(str::to_string),
            registered: Vec::new(),
            registered_cloud_id: taken.map(str::to_string),
            tied: Vec::new(),
        };
        assert_eq!(drive(Some("drv-c"), Some("drv-a")).cloud(), Some("drv-c"));
        assert_eq!(drive(Some("drv-c"), None).cloud(), Some("drv-c"));
        assert_eq!(drive(None, Some("drv-a")).cloud(), Some("drv-a"));
        assert_eq!(drive(None, None).cloud(), None);
    }

    /// A drive keeps its own repositories, then those it keeps for the
    /// registered layer; the configuration keeps every drive's, the
    /// attachments' own after the accounts', and finds the drive of each.
    #[test]
    fn kept_holds_a_drives_registered_repositories_after_its_own() {
        let mut config = read(
            "[accounts.own.drives.home]\n\
             repositories = [\"example/crew\"]\n\
             cloud_id = \"drv-a\"\n",
        )
        .unwrap();
        config.accounts[0].drives[0].registered = vec![address("agentplot/flume")];
        config.attached_drives = vec![Drive {
            name: "fubar".to_string(),
            repositories: Vec::new(),
            cloud_id: Some("drv-b".to_string()),
            registered: vec![address("example/openmob")],
            registered_cloud_id: None,
            tied: Vec::new(),
        }];
        let home = &config.accounts[0].drives[0];
        let own: Vec<String> = home.kept().map(ToString::to_string).collect();
        assert_eq!(own, ["example/crew", "agentplot/flume"]);
        assert_eq!(
            kept(&config),
            ["example/crew", "agentplot/flume", "example/openmob"]
        );
        let names = |drives: Vec<&Drive>| -> Vec<String> {
            drives.into_iter().map(|drive| drive.name.clone()).collect()
        };
        assert_eq!(names(config.configured_drives().collect()), ["home"]);
        assert_eq!(names(config.drives().collect()), ["home", "fubar"]);
        let drive_of = |text: &str| config.drive_of(&address(text)).map(|drive| &drive.name);
        assert_eq!(drive_of("AgentPlot/Flume"), Some(&"home".to_string()));
        assert_eq!(drive_of("example/openmob"), Some(&"fubar".to_string()));
        assert_eq!(drive_of("example/other"), None);
    }

    /// `config`'s drives, each named with its account and its
    /// repositories as written, in the order kept.
    fn drives_of(config: &Config) -> Vec<(String, String, Vec<String>)> {
        config
            .accounts
            .iter()
            .flat_map(|account| {
                account.drives.iter().map(|drive| {
                    (
                        account.name.clone(),
                        drive.name.clone(),
                        drive.repositories.iter().map(Address::to_string).collect(),
                    )
                })
            })
            .collect()
    }

    /// One drive of `drives_of`'s.
    fn drive(account: &str, name: &str, kept: &[&str]) -> (String, String, Vec<String>) {
        (
            account.to_string(),
            name.to_string(),
            kept.iter().map(ToString::to_string).collect(),
        )
    }

    /// A layer whose account `own`'s drive `name` keeps `addresses`, as a
    /// dotted key.
    fn in_drive(name: &str, addresses: &[&str]) -> String {
        let entries: Vec<String> = addresses
            .iter()
            .map(|address| format!("{address:?}"))
            .collect();
        format!(
            "accounts.own.drives.{name}.repositories = [{}]\n",
            entries.join(", ")
        )
    }

    /// The hosted table's partitions' labels, as `config` hands them on.
    fn hosted_labels(config: &Config) -> Vec<String> {
        let table = config
            .control_plane
            .as_ref()
            .unwrap()
            .table("hosted")
            .unwrap();
        table["partitions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|partition| partition["label"].as_str().unwrap().to_string())
            .collect()
    }

    /// The local layer not taken for `keys` and no fault.
    fn for_keys(keys: &[&str]) -> LocalLayer {
        LocalLayer::NotTaken {
            keys: keys.iter().map(ToString::to_string).collect(),
            fault: None,
        }
    }

    /// The local layer's fault, where it was not taken for one.
    fn fault_of(config: &Config) -> String {
        match &config.local {
            LocalLayer::NotTaken {
                keys,
                fault: Some(fault),
            } if keys.is_empty() => fault.clone(),
            other => panic!("not taken for a fault: {other:?}"),
        }
    }

    /// A managed layer keeping `agentplot/flume` in the drive `home` and
    /// naming the hosted control plane at an address, and `partitions` as
    /// its partitions' labels, with `top` above it.
    fn hosted(top: &str, partitions: &[&str]) -> String {
        let mut text = format!(
            "{top}{}\naccounts.own.control_plane = \"hosted\"\n[control_plane]\n\n\
             [control_plane.hosted]\nurl = \"https://control.example\"\n",
            in_drive("home", &["agentplot/flume"])
        );
        for label in partitions {
            text += &format!(
                "\n[[control_plane.hosted.partitions]]\nlabel = \"{label}\"\nrepositories = []\n"
            );
        }
        text
    }

    /// A local layer naming `partitions` as the hosted partitions' labels,
    /// with `top` above them.
    fn hosted_local(top: &str, partitions: &[&str]) -> String {
        let mut text = top.to_string();
        for label in partitions {
            text += &format!(
                "\n[[control_plane.hosted.partitions]]\nlabel = \"{label}\"\nrepositories = []\n"
            );
        }
        text
    }

    /// With no local file, the managed layer is read alone.
    #[test]
    fn no_local_file() {
        let managed = in_drive("home", &["agentplot/flume"]);
        let config = layers(&managed, None).unwrap();
        assert_eq!(kept(&config), ["agentplot/flume"]);
        assert_eq!(config.local, LocalLayer::NoFile);
        assert_eq!(config, read(&managed).unwrap());
    }

    /// The local layer's repositories: the drive both layers name keeps
    /// the managed layer's, then the local layer's.
    #[test]
    fn the_local_layers_repositories() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(&in_drive("home", &["agentplot/sluice"])),
        )
        .unwrap();
        assert_eq!(
            drives_of(&config),
            [drive(
                "own",
                "home",
                &["agentplot/flume", "agentplot/sluice"]
            )]
        );
        assert_eq!(
            config.local,
            LocalLayer::Taken {
                passed_over: vec![]
            }
        );
    }

    /// The cloud drive the drive `name` of the account `account` names in
    /// `config`.
    fn cloud_id_of(config: &Config, account: &str, name: &str) -> Option<String> {
        config
            .accounts
            .iter()
            .find(|held| held.name == account)
            .and_then(|held| held.drives.iter().find(|drive| drive.name == name))
            .and_then(|drive| drive.cloud_id.clone())
    }

    /// The local layer's cloud id: the local layer names a cloud drive on
    /// a drive the managed layer names, which names none.
    #[test]
    fn the_local_layers_cloud_id() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some("[accounts.own.drives.home]\ncloud_id = \"drv-a\"\n"),
        )
        .unwrap();
        assert_eq!(
            config.local,
            LocalLayer::Taken {
                passed_over: vec![]
            }
        );
        assert_eq!(
            drives_of(&config),
            [drive("own", "home", &["agentplot/flume"])]
        );
        assert_eq!(
            cloud_id_of(&config, "own", "home").as_deref(),
            Some("drv-a")
        );
    }

    /// A cloud id the local layer sets replaces the managed layer's.
    #[test]
    fn a_cloud_id_the_local_layer_replaces() {
        let config = layers(
            &format!(
                "{}accounts.own.drives.home.cloud_id = \"drv-a\"\n",
                in_drive("home", &["agentplot/flume"])
            ),
            Some("accounts.own.drives.home.cloud_id = \"drv-b\"\n"),
        )
        .unwrap();
        assert_eq!(
            config.local,
            LocalLayer::Taken {
                passed_over: vec![]
            }
        );
        assert_eq!(
            cloud_id_of(&config, "own", "home").as_deref(),
            Some("drv-b")
        );
    }

    /// A cloud id on a drive only the local layer names: the drive the
    /// local layer declares takes no cloud id, and the whole local layer is
    /// not taken.
    #[test]
    fn a_cloud_id_on_a_drive_only_the_local_layer_names() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(
                "[accounts.own.drives.work]\nrepositories = [\"example/crew\"]\n\
                 cloud_id = \"drv-a\"\n",
            ),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}: `accounts.own.drives.work.cloud_id` is set, but the managed layer \
                 names no drive `work` under the account `own`: the local layer sets a drive's \
                 cloud id only on a drive the managed layer names"
            )
        );
        assert_eq!(kept(&config), ["agentplot/flume"]);
        assert_eq!(
            drives_of(&config),
            [drive("own", "home", &["agentplot/flume"])]
        );
    }

    /// A cloud id on a drive the managed layer names under another
    /// account is the local layer's fault, and it is not taken.
    #[test]
    fn a_cloud_id_under_another_account() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some("accounts.client.drives.home.cloud_id = \"drv-a\"\n"),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}: `accounts.client.drives.home.cloud_id` is set, but the managed layer \
                 names no drive `home` under the account `client`: the local layer sets a \
                 drive's cloud id only on a drive the managed layer names"
            )
        );
        assert_eq!(cloud_id_of(&config, "own", "home"), None);
    }

    /// A local cloud id of nothing is the local layer's fault, and a value
    /// that is no string alike.
    #[test]
    fn a_local_cloud_id_of_nothing() {
        let managed = format!(
            "{}accounts.own.drives.home.cloud_id = \"drv-a\"\n",
            in_drive("home", &["agentplot/flume"])
        );
        for (value, what) in [("\"\"", "is empty"), ("7", "is not a string")] {
            let config = layers(
                &managed,
                Some(&format!("accounts.own.drives.home.cloud_id = {value}\n")),
            )
            .unwrap();
            assert_eq!(
                fault_of(&config),
                format!(
                    "{LOCAL}: `accounts.own.drives.home.cloud_id` {what}, in the drive `home`: \
                     a drive's cloud id is the id `host.toml` names its drive in the cloud by, \
                     a string that is not empty"
                ),
                "{value}"
            );
            assert_eq!(
                cloud_id_of(&config, "own", "home").as_deref(),
                Some("drv-a")
            );
        }
    }

    /// A cloud id pinned: a pin of the key passes it over and takes the
    /// drive's repositories, and a pin of the drive or of `accounts` passes
    /// it over too.
    #[test]
    fn a_cloud_id_pinned() {
        let local = format!(
            "accounts.own.drives.home.cloud_id = \"drv-b\"\n{}",
            in_drive("home", &["agentplot/sluice"])
        );
        let managed = |pin: &str| {
            format!(
                "pin = [\"{pin}\"]\n{}accounts.own.drives.home.cloud_id = \"drv-a\"\n",
                in_drive("home", &["agentplot/flume"])
            )
        };
        let config = layers(&managed("accounts.own.drives.home.cloud_id"), Some(&local)).unwrap();
        assert_eq!(
            cloud_id_of(&config, "own", "home").as_deref(),
            Some("drv-a")
        );
        assert_eq!(kept(&config), ["agentplot/flume", "agentplot/sluice"]);
        assert_eq!(
            config.local,
            LocalLayer::Taken {
                passed_over: vec![PinnedKey {
                    key: "accounts.own.drives.home.cloud_id".to_string(),
                    pin: "accounts.own.drives.home.cloud_id".to_string(),
                }]
            }
        );
        for pin in ["accounts.own.drives.home", "accounts"] {
            let config = layers(&managed(pin), Some(&local)).unwrap();
            assert_eq!(
                cloud_id_of(&config, "own", "home").as_deref(),
                Some("drv-a"),
                "{pin}"
            );
            let LocalLayer::Taken { passed_over } = &config.local else {
                panic!("not taken: {:?}", config.local);
            };
            assert!(
                passed_over.contains(&PinnedKey {
                    key: "accounts.own.drives.home.cloud_id".to_string(),
                    pin: pin.to_string(),
                }),
                "{pin}: {passed_over:?}"
            );
        }
    }

    /// A drive only the local layer names: a drive, and an account, the
    /// managed layer does not name are declared by the local layer, after
    /// the managed layer's, in the local file's order.
    #[test]
    fn a_drive_only_the_local_layer_names() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(
                "[accounts.own.drives.work]\nrepositories = [\"example/crew\"]\n\n\
                 [accounts.client.drives.garden]\nrepositories = [\"agentplot/sluice\"]\n\n\
                 [accounts.client.drives.allotment]\nrepositories = []\n",
            ),
        )
        .unwrap();
        assert_eq!(
            drives_of(&config),
            [
                drive("own", "home", &["agentplot/flume"]),
                drive("own", "work", &["example/crew"]),
                drive("client", "garden", &["agentplot/sluice"]),
                drive("client", "allotment", &[]),
            ]
        );
        assert!(matches!(config.local, LocalLayer::Taken { .. }));
    }

    /// A repository both layers name is kept once, as the managed layer
    /// spells it, and neither layer is refused.
    #[test]
    fn a_repository_both_layers_name() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(&in_drive("home", &["AgentPlot/flume", "agentplot/sluice"])),
        )
        .unwrap();
        assert_eq!(kept(&config), ["agentplot/flume", "agentplot/sluice"]);
        assert!(matches!(config.local, LocalLayer::Taken { .. }));
    }

    /// A repository the managed layer keeps in another drive: the local
    /// layer is not taken, and the repository stays in the managed layer's
    /// drive.
    #[test]
    fn a_repository_the_managed_layer_keeps_in_another_drive() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(&in_drive("work", &["example/crew", "AgentPlot/Flume"])),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}:1: the drive `work`'s entry \"AgentPlot/Flume\" is the managed \
                 layer's `agentplot/flume` in the drive `home`: a repository belongs to one \
                 drive, and GitHub compares addresses without case"
            )
        );
        assert_eq!(
            drives_of(&config),
            [drive("own", "home", &["agentplot/flume"])]
        );
    }

    /// A drive the managed layer holds under another account: the local
    /// layer is not taken, since a drive's name is given once on the host.
    #[test]
    fn a_drive_the_managed_layer_holds_under_another_account() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some("\naccounts.client.drives.home.repositories = [\"agentplot/sluice\"]\n"),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}:2: the drive `home` is the managed layer's account `own`'s, and the \
                 local layer names it under `client`: a drive's name is given once on the host"
            )
        );
        assert_eq!(kept(&config), ["agentplot/flume"]);
    }

    /// A local layer naming one drive under two accounts, or a name out of
    /// form, is not taken, as a managed one is refused for it.
    #[test]
    fn a_local_drive_named_twice_or_out_of_form() {
        let config = layers(
            "accounts = {}\n",
            Some(
                "accounts.own.drives.work.repositories = []\n\
                 accounts.client.drives.work.repositories = []\n",
            ),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}:2: the drive `work` is named by the accounts `own`, on line 1, and \
                 `client`: a drive's name is given once on the host"
            )
        );

        let config = layers(
            "accounts = {}\n",
            Some("accounts.own.drives.Home.repositories = []\n"),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}:1: `accounts.own.drives` names \"Home\": a drive's name is 1 to 32 \
                 lower-case letters, digits and `-`, starting with a letter"
            )
        );

        let config = layers(
            "accounts = {}\n",
            Some("accounts.my_own.drives.home.repositories = []\n"),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}:1: `accounts` names \"my_own\": an account's name is 1 to 32 \
                 lower-case letters, digits and `-`, starting with a letter"
            )
        );
        assert_eq!(config.accounts, []);
    }

    /// The local layer's partitions: the hosted table holds the managed
    /// layer's `url` and the local layer's partitions alone.
    #[test]
    fn the_local_layers_partitions() {
        let config = layers(&hosted("", &["home"]), Some(&hosted_local("", &["work"]))).unwrap();
        assert_eq!(hosted_labels(&config), ["work"]);
        let table = config
            .control_plane
            .as_ref()
            .unwrap()
            .table("hosted")
            .unwrap();
        assert_eq!(table["url"].as_str(), Some("https://control.example"));
        assert_eq!(kept(&config), ["agentplot/flume"]);
        assert!(matches!(config.local, LocalLayer::Taken { .. }));
    }

    /// A managed hosted table naming no partitions, the local layer
    /// naming them, is taken: the implementation reads the table as the
    /// local layer leaves it.
    #[test]
    fn partitions_named_in_the_local_layer_alone() {
        let config = layers(&hosted("", &[]), Some(&hosted_local("", &["work"]))).unwrap();
        assert_eq!(hosted_labels(&config), ["work"]);
        assert!(matches!(config.local, LocalLayer::Taken { .. }));
    }

    #[test]
    fn the_local_layers_file() {
        let env = |config: Option<&str>| Env {
            home: PathBuf::from("/h"),
            config_home: config.map(PathBuf::from),
            data_home: None,
        };
        assert_eq!(
            local_path(&env(Some("/x"))),
            Path::new("/x/boomdrive/config.local.toml")
        );
        assert_eq!(
            local_path(&env(None)),
            Path::new("/h/.config/boomdrive/config.local.toml")
        );
        for unusable in ["", "relative"] {
            assert_eq!(
                local_path(&env(Some(unusable))),
                Path::new("/h/.config/boomdrive/config.local.toml"),
                "{unusable:?}"
            );
        }
    }

    /// A root in the local layer is a key it may not set: the local layer
    /// is not taken, and the managed layer's root stands.
    #[test]
    fn a_root_in_the_local_layer() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(&format!(
                "repository_root = \"~/src\"\n{}",
                in_drive("home", &["agentplot/sluice"])
            )),
        )
        .unwrap();
        assert_eq!(config.local, for_keys(&["repository_root"]));
        assert_eq!(config.repository_root, Path::new("/h/Code"));
        assert_eq!(kept(&config), ["agentplot/flume"]);
    }

    /// A key in a local drive: a drive and an account of the local layer
    /// hold only what it may set, each other key named by its path.
    #[test]
    fn a_key_in_a_local_drive() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(
                "[accounts.own]\nstate_repository = \"example/state\"\n\n\
                 [accounts.own.drives.home]\nrepositories = [\"agentplot/sluice\"]\n\
                 stream = \"home\"\n",
            ),
        )
        .unwrap();
        assert_eq!(
            config.local,
            for_keys(&[
                "accounts.own.drives.home.stream",
                "accounts.own.state_repository"
            ])
        );
        assert_eq!(kept(&config), ["agentplot/flume"]);
    }

    /// A flat list in the local layer: the flat `repositories` of before is
    /// a key the local layer may not set.
    #[test]
    fn a_flat_list_in_the_local_layer() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some("repositories = [\"agentplot/sluice\"]\n"),
        )
        .unwrap();
        assert_eq!(config.local, for_keys(&["repositories"]));
        assert_eq!(kept(&config), ["agentplot/flume"]);
    }

    /// A control plane named in the local layer is a key it may not set,
    /// and a key of an implementation's table it does not list alike.
    #[test]
    fn a_control_plane_named_in_the_local_layer() {
        let config = layers(
            "accounts = {}\n",
            Some("accounts = {}\n\n[control_plane]\ntype = \"hosted\"\n"),
        )
        .unwrap();
        assert_eq!(config.local, for_keys(&["control_plane.type"]));
        assert_eq!(config.control_plane, None);

        let config = layers(
            &hosted("", &["home"]),
            Some("[control_plane.hosted]\nurl = \"https://elsewhere.example\"\n"),
        )
        .unwrap();
        assert_eq!(config.local, for_keys(&["control_plane.hosted.url"]));

        let config = layers(
            "accounts = {}\n",
            Some("pin = [\"accounts\"]\n\n[streams]\nwork = 2\n"),
        )
        .unwrap();
        assert_eq!(config.local, for_keys(&["pin", "streams"]));
    }

    /// A token in the local layer is named by its key, its value in no
    /// output.
    #[test]
    fn a_token_in_the_local_layer() {
        let config = layers("accounts = {}\n", Some("token = \"ghp_n0t4r34lt0k3n\"\n")).unwrap();
        assert_eq!(config.local, for_keys(&["token"]));
        assert!(
            !format!("{config:?}").contains("ghp_n0t4r34lt0k3n"),
            "{config:?}"
        );
    }

    /// A local file that is not TOML is not taken, named by its file and
    /// line, and never quoted.
    #[test]
    fn a_local_file_that_is_not_toml() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some("accounts.own.drives.home.repositories = [\n"),
        )
        .unwrap();
        let fault = fault_of(&config);
        assert!(fault.starts_with(&format!("{LOCAL}:")), "{fault}");
        assert_eq!(kept(&config), ["agentplot/flume"]);

        let config = layers(
            "accounts = {}\n",
            Some("accounts = {}\nghp_n0t4r34lt0k3n\n"),
        )
        .unwrap();
        let fault = fault_of(&config);
        assert!(fault.starts_with(&format!("{LOCAL}:2: ")), "{fault}");
        assert!(!fault.contains("ghp_n0t4r34lt0k3n"), "{fault}");
    }

    /// A local address out of form is the local layer's fault, and it is
    /// not taken.
    #[test]
    fn a_local_address_out_of_form() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(&in_drive("home", &["sluice"])),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}:1: `accounts.own.drives.home.repositories` entry \"sluice\": an \
                 address is `owner/name`"
            )
        );
        assert_eq!(kept(&config), ["agentplot/flume"]);
    }

    /// A local layer naming two entries that are one repository, in one
    /// drive or in two, is not taken, as a managed one naming them is
    /// refused.
    #[test]
    fn a_local_layer_naming_one_repository_twice() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(
                "accounts.own.drives.home.repositories = [\n  \"agentplot/sluice\",\n  \
                 \"AgentPlot/Sluice\",\n]\n",
            ),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}:3: the drive `home`'s entry \"agentplot/sluice\", on line 2, and the \
                 drive `home`'s entry \"AgentPlot/Sluice\" are one repository: a repository \
                 belongs to one drive, and GitHub compares addresses without case"
            )
        );
        assert_eq!(kept(&config), ["agentplot/flume"]);

        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(&format!(
                "{}{}",
                in_drive("home", &["agentplot/sluice"]),
                in_drive("work", &["agentplot/sluice"])
            )),
        )
        .unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}:2: the drive `home`'s entry \"agentplot/sluice\", on line 1, and the \
                 drive `work`'s entry \"agentplot/sluice\" are one repository: a repository \
                 belongs to one drive, and GitHub compares addresses without case"
            )
        );
    }

    /// A partition the implementation refuses: the hosted implementation's
    /// reading names the label, and the managed layer's table is handed
    /// on.
    #[test]
    fn a_partition_the_implementation_refuses() {
        let config = layers(&hosted("", &["home"]), Some(&hosted_local("", &["Home"]))).unwrap();
        let fault = fault_of(&config);
        assert!(
            fault.starts_with(&format!(
                "{LOCAL}: [control_plane.hosted]: `partitions` entry 1's `label` is \"Home\""
            )),
            "{fault}"
        );
        assert_eq!(hosted_labels(&config), ["home"]);
    }

    /// A fault of the managed layer's own table, which the local layer
    /// does not make, is the implementation's to name at its opening: the
    /// local layer is taken.
    #[test]
    fn a_fault_of_the_managed_table_alone() {
        let managed = hosted("", &["home"]).replace("https://control.example", "ftp://x");
        let config = layers(&managed, Some(&hosted_local("", &["work"]))).unwrap();
        assert!(matches!(config.local, LocalLayer::Taken { .. }));
        assert_eq!(hosted_labels(&config), ["work"]);
    }

    /// A local layer naming the hosted partitions where the managed
    /// layer's control plane is crew's, or where it names none, is not
    /// taken.
    #[test]
    fn partitions_of_a_control_plane_the_managed_layer_does_not_name() {
        let config = layers(CONTROL_PLANE, Some(&hosted_local("", &["work"]))).unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}: `control_plane.hosted.partitions` is set, but the managed layer names \
                 no `[control_plane.hosted]`"
            )
        );
        assert_eq!(
            config.control_plane.unwrap().table("crew").unwrap()["host"].as_str(),
            Some("host-a")
        );

        let config = layers("accounts = {}\n", Some(&hosted_local("", &["work"]))).unwrap();
        assert_eq!(
            fault_of(&config),
            format!(
                "{LOCAL}: `control_plane.hosted.partitions` is set, but the managed layer names \
                 no `[control_plane]`"
            )
        );
        assert_eq!(config.control_plane, None);
    }

    /// A table the local layer may set a key in that is no table is its
    /// fault.
    #[test]
    fn a_local_table_of_another_kind() {
        for (local, path) in [
            ("control_plane = 3\n", "control_plane"),
            ("accounts = 3\n", "accounts"),
            ("accounts.own.drives = []\n", "accounts.own.drives"),
        ] {
            let config = layers("accounts = {}\n", Some(local)).unwrap();
            assert_eq!(
                fault_of(&config),
                format!("{LOCAL}: `{path}` is not a table")
            );
        }
    }

    /// Repositories pinned: a pin of `accounts` holds every drive's
    /// repositories.
    #[test]
    fn repositories_pinned() {
        let config = layers(
            &format!(
                "pin = [\"accounts\"]\n{}",
                in_drive("home", &["agentplot/flume"])
            ),
            Some(&format!(
                "{}{}",
                in_drive("home", &["agentplot/sluice"]),
                in_drive("work", &["example/crew"])
            )),
        )
        .unwrap();
        assert_eq!(kept(&config), ["agentplot/flume"]);
        assert_eq!(
            config.local,
            LocalLayer::Taken {
                passed_over: vec![
                    PinnedKey {
                        key: "accounts.own.drives.home.repositories".to_string(),
                        pin: "accounts".to_string(),
                    },
                    PinnedKey {
                        key: "accounts.own.drives.work.repositories".to_string(),
                        pin: "accounts".to_string(),
                    },
                ]
            }
        );
    }

    /// A pin of one drive holds that drive's repositories alone.
    #[test]
    fn a_drive_pinned() {
        let config = layers(
            &format!(
                "pin = [\"accounts.own.drives.home\"]\n{}",
                in_drive("home", &["agentplot/flume"])
            ),
            Some(&format!(
                "{}{}",
                in_drive("home", &["agentplot/sluice"]),
                in_drive("work", &["example/crew"])
            )),
        )
        .unwrap();
        assert_eq!(
            drives_of(&config),
            [
                drive("own", "home", &["agentplot/flume"]),
                drive("own", "work", &["example/crew"]),
            ]
        );
        assert_eq!(
            config.local,
            LocalLayer::Taken {
                passed_over: vec![PinnedKey {
                    key: "accounts.own.drives.home.repositories".to_string(),
                    pin: "accounts.own.drives.home".to_string(),
                }]
            }
        );
    }

    /// A table pinned holds each key the local layer may set under it.
    #[test]
    fn a_table_pinned() {
        let config = layers(
            &hosted("pin = [\"control_plane\"]\n", &["home"])
                .replace("[\"agentplot/flume\"]", "[]"),
            Some(&hosted_local(
                &in_drive("home", &["agentplot/sluice"]),
                &["work"],
            )),
        )
        .unwrap();
        assert_eq!(kept(&config), ["agentplot/sluice"]);
        assert_eq!(hosted_labels(&config), ["home"]);
        assert_eq!(
            config.local,
            LocalLayer::Taken {
                passed_over: vec![PinnedKey {
                    key: "control_plane.hosted.partitions".to_string(),
                    pin: "control_plane".to_string(),
                }]
            }
        );
    }

    /// A pin in TOML's quoted spelling holds the key it names.
    #[test]
    fn a_pin_quoted() {
        let config = layers(
            &hosted(
                "pin = [\"control_plane.\\\"hosted\\\".partitions\"]\n",
                &["home"],
            ),
            Some(&hosted_local("", &["work"])),
        )
        .unwrap();
        assert_eq!(hosted_labels(&config), ["home"]);
    }

    /// A pin of nothing is refused, and a pin of the flat list of before
    /// or of a word this binary does not carry alike.
    #[test]
    fn a_pin_of_nothing() {
        for pin in [
            "repository_root",
            "repositories",
            "accounts.own.drives.home.stream",
            "control_plane.elsewhere",
        ] {
            let managed = format!("pin = [\"{pin}\"]\naccounts = {{}}\n");
            for refusal in [
                layers(&managed, None).unwrap_err(),
                read(&managed).unwrap_err(),
            ] {
                assert_eq!(
                    refusal,
                    format!(
                        "{FILE}:1: `pin` entry \"{pin}\" names no key a local layer may set: \
                         those are `accounts.<account>.drives.<drive>.repositories`, \
                         `accounts.<account>.drives.<drive>.cloud_id`, \
                         `control_plane.crew.partitions`, `control_plane.hosted.partitions`, \
                         and a table holding one"
                    )
                );
            }
        }
    }

    /// A `pin` that is no list of strings, or an entry that is no dotted
    /// key, is the managed layer's fault.
    #[test]
    fn a_pin_of_another_kind() {
        assert_eq!(
            read("accounts = {}\npin = \"accounts\"\n"),
            Err(format!("{FILE}:2: `pin` is not a list of dotted keys"))
        );
        assert_eq!(
            read("accounts = {}\npin = [3]\n"),
            Err(format!(
                "{FILE}:2: `pin` entry is not a string: a pin is a dotted key"
            ))
        );
        assert_eq!(
            read("accounts = {}\npin = [\"a b\"]\n"),
            Err(format!("{FILE}:2: `pin` entry \"a b\" is not a dotted key"))
        );
    }

    /// `pin` set in the local layer is a key it may not set.
    #[test]
    fn a_pin_in_the_local_layer() {
        let config = layers(
            &in_drive("home", &["agentplot/flume"]),
            Some(&format!(
                "pin = [\"accounts\"]\n{}",
                in_drive("home", &["agentplot/sluice"])
            )),
        )
        .unwrap();
        assert_eq!(config.local, for_keys(&["pin"]));
        assert_eq!(kept(&config), ["agentplot/flume"]);
    }

    /// A managed layer at fault refuses the configuration before the
    /// local layer is read.
    #[test]
    fn a_managed_layer_at_fault() {
        assert_eq!(
            layers(&in_drive("home", &["flume"]), Some("accounts = {}\n")),
            Err(format!(
                "{FILE}:1: `accounts.own.drives.home.repositories` entry \"flume\": an address \
                 is `owner/name`"
            ))
        );
    }

    #[test]
    fn the_environment_needs_a_home() {
        fn vars(home: Option<&'static str>) -> impl Fn(&str) -> Option<OsString> {
            move |name| match name {
                "HOME" => home.map(OsString::from),
                "XDG_DATA_HOME" => Some(OsString::from("/d")),
                _ => None,
            }
        }
        assert_eq!(
            Env::read(vars(Some("/h"))),
            Ok(Env {
                home: PathBuf::from("/h"),
                config_home: None,
                data_home: Some(PathBuf::from("/d")),
            })
        );
        assert_eq!(Env::read(vars(None)), Err("HOME is not set".to_string()));
        assert_eq!(
            Env::read(vars(Some(""))),
            Err("HOME is not set".to_string())
        );
    }
}
