# The family's host tools, pinned together, each at a version tag. sluice's
# and timber's command lines are the finished files of their releases on
# GitHub, each an input that the lock names by its hash, and compiled
# nowhere here (nix/packages/release-file.nix), with their modules and plugins from
# their own flakes at the same version. Flume, boom, herdr, worktrunk,
# millpond, headwater and Rollway are built from source, each through its
# own flake, and
# timber's herdr plugin, boom's Claude Code plugin and headwater's
# Boomdrive plugin each from its tool's same tag
# (boomdrive-is-the-familys-distribution,
# the-flakes-set-is-each-tool-at-a-release-tag). Rex, which publishes no
# source, is its own flake's package of its release binary, at the release
# Flume's tree locks. Ghostty and SecretSpec are the flake's nixpkgs'. The set's marketplace holds every Claude Code plugin
# its tools ship but boom's, which boom's own module loads, each from its
# tool's pin (plugins-come-from-the-tools-flake). git is the host's own.
# The set runs no runner (a-host-has-no-runner): its modules turn on Flume,
# whose service runs `flume host`, and sluice's daemon, and hold nothing of
# crew's, which a host that runs crew takes from crew's flake,
# `boomdrive-crew` (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).
# The runner, built from this tree, stays an output, `boomdrive`, for
# crew's flake to take, so the family's cache holds it; no module installs
# it (boomdrives-flake-builds-the-runner-for-crews-flake). A host's nix
# substitutes the binaries from the family's cache where it trusts it, and
# makes the same paths where it does not
# (the-set-reaches-a-host-from-the-familys-cache). Its shell,
# devShells.<system>.default, puts the set on PATH and starts herdr; the
# repository's own development shell is devenv's (devenv.nix). Everything
# else of the flake's is under nix/, the moon project `nix`.
{
  description = "Boomdrive: Flume, sluice, timber and Boom, pinned together, with herdr, Rex, Ghostty, worktrunk, millpond, headwater, Rollway and SecretSpec";

  # The family's cache, for a command run on this flake. A host's
  # configuration names the same two lines in its own nix settings, since
  # nix reads no input's nixConfig.
  nixConfig = {
    extra-substituters = [ "https://boomdrive.cachix.org" ];
    extra-trusted-public-keys = [
      "boomdrive.cachix.org-1:vHLgmasPg2jKqkvPXWOOrYzspoGL2xxsW4fAuHBtiag="
    ];
  };

  # A tool's tag moves only with the lock, in a change the gate passes
  # (the-gate-proves-the-flakes-set-with-its-own-binaries). git is the
  # host's own.
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # sluice at v0.146.3, its command line the file of that release for each
    # system, the three inputs after it: sluice host records each worktree's claim in its
    # store of the host, `sluice_host`, which belongs to no drive and never
    # syncs, each store speaking versions 1 to 5 and 7, and takes a claimed
    # worktree's submission only from the process that claimed it. Until
    # it answers a change, it sends its client a `stderr` line every ten
    # seconds, which Flume's submit passes over, and a submit asked again
    # at its live entry's head gives that entry back. On a host attached to
    # the cloud whose settings name no `[forge]`, it pushes as the cloud's
    # app, asking the cloud for each repository's token; a `[forge]` wins.
    # It fetches a repository only when an act asks, the acts that ask at
    # once sharing one fetch, at most 4 reads of a remote at one time on
    # the host, and its overview gives the age of its copy of each
    # repository; `sluice exec` and equip read the branch as the host last
    # fetched it. `sluice exec` and the gate's runs name the host's system
    # one way, so a host's signed passes prove its gate's replays, and
    # `sluice exec` refuses a branch's checks where the signer the branch
    # trusts may not claim the host's system. A branch's gate reads
    # `require`, `policy`, `approvers` and the number of `approvals`, and
    # still reads `required`, with a warning. After each landing on a
    # branch, sluice takes it into each branch it made from that one,
    # through that branch's own queue, unless its `follow_base` is false.
    # Its early check of each worktree with work against its branch runs
    # where `[conflicts]` is unset. A held run fetches its locked
    # dependencies first. On nix-darwin its agent waits at a Mac's first
    # switch until the switch has put sluice in place.
    # From v0.134.0 to v0.138.8: a branch's gate quarantines a flaky test
    # by the policy's `[quarantine]`, and the quarantine's events are its
    # store's version 7 (v0.134.0); its package names no version, and its
    # flake's `withVersion` writes bin/sluice.version beside the binaries,
    # which a running sluice reads, a sluice of none counting older than
    # every version, and `sluice --version` names the revision and the
    # build (v0.135.0); a pool's jobs on GitHub are steps of sluice's own
    # action, entering the setup the pool names (v0.136.0 to v0.138.0); a
    # policy's `[costs]` declares what each check costs a host and
    # `[place]` where each check may run, a run holds the cores and memory
    # its checks declare, status and the overview give each host's cores
    # and memory held of its allocation, and telemetry sends
    # `sluice.host.cores.*` and `sluice.host.memory.*` in place of
    # `sluice.host.bound` (v0.138.0); a run given another cache or socket
    # is another grant (v0.138.1); a take into a fresh bolt waits for its
    # turn (v0.138.5); a refused write of a branch's state fetches every
    # signer's runs with it, so a round judges a pool's run on runs as new
    # as its end (v0.138.6); and on NixOS its unit sets
    # `OOMPolicy=continue` and delegates the memory controller, so a memory
    # kill ends only the run that caused it (v0.138.7).
    # From v0.138.9 to v0.138.10: a room's reserve keeps cores for the
    # queue's runs only while they hold less than it, so once they hold it
    # the room that frees goes by the turn, and the sessions' runs wait no
    # longer for ever (#197); and `sluice exec` holds only the checks the
    # gate may run on its host's own system, saying `left out: <check>
    # runs only on <systems>` of a check the gate requires only on
    # another, and recording nothing of it (#198), both at v0.138.9.
    # v0.138.10 changes only sluice's own policy and release check.
    # From v0.138.11 to v0.139.1: a check's toolchain is sourced by the
    # first bash on the run's PATH of version 4 or later, by its path, and
    # a PATH with none is refused, naming each bash on it (#203, at
    # v0.138.11); a candidate lands only with a result for every check the
    # gate in force requires, so one behind a landing that adds a check
    # runs that check first (#205), and each run's nix builds take its
    # cores, one build at a time, by `NIX_CONFIG`, `DEVENV_CORES` and
    # `DEVENV_MAX_JOBS`, which a `[[caches]]` entry's `env` may no longer
    # set (#206), both at v0.138.12; the release's macOS archive links only
    # the system's libraries (#208, at v0.138.13); the install lines of
    # sluice's plugins name the tag of the sluice they run beside (#211, at
    # v0.138.14); a branch's submission to the base it follows is refused
    # while a take of that base into the branch is open, naming the take,
    # unless the base's queue holds the branch's own submission already
    # (#217, at v0.139.0); and a pool's run that its record ends with no
    # outcome counts toward the runs in a row, so a pool whose job hands
    # over nothing is not dispatched for ever (#218, at v0.139.1).
    # From v0.139.2 to v0.141.2: sluice host answers a read once the state
    # of the changes before it is read, waiting for no pass (#223, at
    # v0.139.2); a pull request keeps the priority it was sent with (#226,
    # at v0.139.3); sluice takes weir d9d6029e, which reads each drive's
    # `stores` in an account's host.toml, so a drive's store syncs with the
    # cloud only where the file lists `sluice` among the drive's stores
    # (#228, at v0.139.4); a run of a pull request's head holds only the
    # checks the gate asks of the run's system (#239, at v0.139.5);
    # `sluice drain` closes a host before a restart and cuts no check, and
    # `sluice undrain` opens it (#246, at v0.140.0); sluice host serves each
    # repository that the host's drives register, and a policy's
    # `[pools.<name>]` of the kind `hosts` keeps a check to named hosts, by
    # `[runs_on]`, once `[place]` (at v0.141.0); a landed branch that holds
    # only takes of its base beyond its own landing takes its base no more,
    # and `sluice branch delete` removes it (#250), and a pool's claim names
    # one run of one combination (#251), both at v0.141.1; and a run that
    # ended with no outcome is never read as a pass (at v0.141.2).
    # From v0.142.0 to v0.146.3: sluice reads a signed run that names its
    # files, and a policy's push to the cache in `[cache]` (v0.142.0); a
    # failure is reported before a branch holds on a key, and each session a
    # hold keeps waiting is told of it once (v0.143.0); `sluice check` asks
    # for checks at a landed revision (v0.144.0); a landing commit names the
    # revision whose gate judged it (v0.145.0); its herdr plugin takes up
    # changes that come close together in one run each two seconds
    # (v0.145.1); a landing's first line is its Conventional subject whole
    # (v0.146.0); a pull request gets one sluice check, and one for each
    # check that ended without a pass (v0.146.1); a repository keeps its
    # place in the line while its pass runs (v0.146.2); and a pull request
    # with many checks is read to its end, the first version whose release
    # holds a file for the Mac (v0.146.3). Its store speaks versions 1 to 7
    # and writes none of version 6 (v0.146.0). Its module is v0.141.2's, and its settings v0.126.0's,
    # `[clones]`, `[conflicts]` and `[runs] memory`, which the set leaves
    # unset.
    sluice = {
      url = "github:boomdrivedev/sluice/v0.146.3";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
        nix-darwin.follows = "nix-darwin";
      };
    };
    # sluice's command line for each system, `sluice` and `wt-submit`, the
    # file of its release at the version of sluice's source above, to which
    # nix:test holds the three. Nix unpacks each, and the lock holds its
    # hash (the-flakes-set-is-each-tool-at-a-release-tag).
    sluice-aarch64-darwin = {
      url = "https://github.com/boomdrivedev/sluice/releases/download/v0.146.3/sluice-aarch64-darwin.tar.gz";
      flake = false;
    };
    sluice-aarch64-linux = {
      url = "https://github.com/boomdrivedev/sluice/releases/download/v0.146.3/sluice-aarch64-linux.tar.gz";
      flake = false;
    };
    sluice-x86_64-linux = {
      url = "https://github.com/boomdrivedev/sluice/releases/download/v0.146.3/sluice-x86_64-linux.tar.gz";
      flake = false;
    };
    # Flume at v0.62.1: flume host claims each place's worktree in sluice
    # host and submits it over sluice host's socket, with no `sluice`
    # command, so it is each place's one submitter; its guard acts only in
    # a place's own session; and a submit reads its base's records first,
    # so a landed place is never submitted again. Each host delivers its
    # ends as events of its drive's store, which it writes at versions 1,
    # 2, 4 and 5 and never 3, committing each event, a delivery or a
    # decline of an offer of the cloud's, only to a store that speaks its
    # version; each agent's processes end with the agent, held on Linux in
    # a systemd user scope of its own, under the PATH a start with no hold
    # has; `flume confirm` takes every key `flume inbox` gives;
    # and a stage that proposes waits on the person's round in Boom, by the
    # claims profile `boom`, which needs boom 0.38.0 or later. Status
    # names an agent's own work, each background task Claude Code holds
    # for it, and a settle reports once to the place's recipients a stage
    # whose agent waits on its own work past its limit. Status, settles,
    # wakes, the binding and each offer read the host's copy of each
    # repository in Flume's own process, with no git process, and give its
    # age, and a base place's forecast is asked on sluice host's socket.
    # An account past its threshold, 100 where its pool states none, is
    # held an hour at most before one start tries it; a stream may state
    # its own threshold on its pool's accounts; and each attached drive's
    # places run in a stream of the drive's own, named by the drive.
    # flume host's service PATH ends with the user's ~/.local/bin, where
    # Claude Code's own installer puts `claude`. Its settings are v0.48.0's,
    # `[host] clones`, the root of the host's clones, and
    # `[streams.<stream>] threshold`, which the set leaves unset.
    # From v0.56.0 to v0.57.2: its package names no version and gives
    # `withVersion`, the same files with `bin/flume.version` beside the
    # binary, which flume reads for its version; `flume --version` names
    # the revision it was built from and its build; each hello flume host
    # answers names its version, its revision and its build; it writes
    # version 5 of its drive's store; its managed layer takes
    # `[host] inbox` and `[host] sources`, which millpond's module gives;
    # and flume host records each standing follow of each drive
    # `[host] sources` names as the drive's source `headwater-follows`,
    # through the inbox `[host] inbox` names. A take on a stop-short's
    # answer names the host and the command that took it, shows in status
    # while it holds, and is settled once that command ends (#176, at
    # v0.57.1). A retry, by `flume retry` or by the answer to a decision,
    # first ends each agent that runs in the place, as a stop ends one,
    # so a place runs one stage entry's agents at a time, a statechart
    # stage's sessions still side by side (#177, at v0.57.2).
    # From v0.58.0 to v0.59.1: `flume clone <owner>/<name>` prints where
    # the host's clone of a repository is and each remote copy's last
    # fetch, fetching nothing (#180, at v0.58.0); the drive profile names
    # each event of the store it reads by its generated type, the events
    # and the schema unchanged (#182, at v0.59.0); and on NixOS a memory
    # kill of a process in flume host's unit leaves flume host running,
    # and status says why where Linux made no scope for a start (#186, at
    # v0.59.1).
    # At v0.60.0 (#192): flume host keeps a main checkout of each
    # repository that a drive of the accounts' host.toml keeps, at
    # `<main_checkouts>/<owner>/<name>`, detached at origin's default
    # branch, and each drive's VS Code workspace beside them where the
    # host's own host.toml asks with `[workspaces] vscode = true`, at its
    # start and each minute. It reads each clone under `[host] clones` as
    # the host's fetcher last fetched it, fetching nothing, records where
    # it left each checkout in the clone, as the runner's views do, names a
    # checkout it leaves with what holds it, and removes the checkout of a
    # repository no drive keeps once it holds nothing the forge lacks. The
    # managed layer's `[host] main_checkouts`, its module's
    # `host.main_checkouts`, names their root, and a host whose
    # configuration names none, or no `[host] clones`, keeps none.
    # From v0.60.1 to v0.60.4: `flume host attach` writes each drive's
    # stores into the account's host.toml as the cloud's answer to
    # `/host/v3/attach` gives them, `stores = []` for a drive that holds
    # none, and a drive's store syncs with the cloud only where host.toml
    # lists it among the drive's stores (#198, at v0.60.1). A weir that does
    # not know `stores` refuses the whole file, so the runner and each tool
    # of the set that reads it are built on one that does, and move with
    # Flume (crates/boomdrive/tests/host_toml.rs). flume host asks sluice
    # host on its socket to confirm an outcome and to read its inbox (#199,
    # at v0.60.2); each pending place settles in a task of its own, no more
    # at once than `[host] max_settles`, 8 where unset (#200, at v0.60.3);
    # and a settle whose tick fired settles the place again in the same
    # command (#202, at v0.60.4).
    # From v0.61.0 to v0.62.1: flume reads each tool's version as SemVer
    # reads it, a prerelease among them, and a flume older than the newest
    # that ran as flume host on the host starts none (#224, at v0.61.0); the
    # managed layer's `[set]`, which the set's modules write, is an option
    # of Flume's module, and flume host tells the cloud the set's version
    # and each tool's where the cloud speaks version 5 of its socket (at
    # v0.62.0); and status and a settle read what a store owes in one pass
    # (#247, at v0.62.1). Its settings are v0.57.2's, `[host]
    # main_checkouts` and `[host] max_settles`, which the set leaves unset,
    # and `[set]`; its plugins are v0.57.2's.
    flume = {
      url = "github:boomdrivedev/flume/v0.62.1";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
        nix-darwin.follows = "nix-darwin";
      };
    };
    # The herdr Flume's tree pins at its tag, which Flume's terminal profile
    # was checked against.
    herdr = {
      url = "github:herdrdev/herdr/v0.9.5";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
      };
    };
    # Rex, which Flume's Rex profile drives from the PATH, through its own
    # flake by the URL its release keeps for good: the one Flume's tree
    # locks at its tag, which Flume's Rex profile was checked against, and
    # which moves with Flume's pin.
    # Its flake packages Rex's release binary, as Rex publishes no source.
    rex = {
      url = "https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # The worktrunk sluice's tree pins at its tag, which sluice's worktree
    # driver was checked against: v0.85.1 from sluice v0.135.0. From
    # v0.83.0 to v0.85.1: JSON Schemas for its config files, and a
    # removal that refuses a worktree checked out inside the one removed
    # (v0.83.0); `gh` picks the forge host, so `[forge] hostname` is
    # removed and warns until `wt config update` deletes it, a remote with
    # several URLs is read by its first, which re-keys its
    # `[projects."…"]` user config and asks its hook approvals again, and
    # switch history moves out of `.git/config`, so `wt switch -` starts
    # over (v0.84.0); and `wt step prune` follows `[remove] delete-branch`,
    # and `wt remove --reap` spares a tmux or Zellij server (v0.85.1).
    worktrunk = {
      url = "github:max-sixty/worktrunk/v0.85.1";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
      };
    };
    # timber's source at its release tag, for its module and both its
    # plugins, herdr's and Claude Code's, whose manifests name no version
    # (plugins-come-from-the-tools-flake; v0.20.0). Its command line is the
    # file of the same release for each system, the three inputs after it.
    # At v0.24.4 timber keeps its records in its store for each drive,
    # which it speaks at version 1 as the cloud's pin has it from
    # boomdrive-cloud's main 3ac9db7, naming what follows a channel an installation; a repository's policy
    # declares `[installations]`, and a person's move counts only through
    # a member's signature. Its module fails evaluation on a host's
    # `settings.gate` or `settings.ledger`, which bind nothing. From
    # v0.16.0 to v0.24.4: github_release and nix_cache are definitions that
    # timber ships, a `nix_cache` table naming `build`, `list` and
    # `credentials` (v0.21.0, v0.23.0); a job on GitHub binds the registry
    # its sign-in names for the drive's account, and the file's `[store]` is
    # for the drives of no account (v0.24.0); a signature waits 30 seconds
    # for the signing log (v0.24.4); and it reads each drive's `stores` in
    # an account's host.toml. Its flake's
    # `sluice`, sluice's source for timber's own gate, which none of its
    # outputs reads, follows the set's sluice, so the lock holds no second
    # sluice.
    timber = {
      url = "github:boomdrivedev/timber/v0.24.4";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
        nix-darwin.follows = "nix-darwin";
        sluice.follows = "sluice";
      };
    };
    # timber's command line for each system, as sluice's.
    timber-aarch64-darwin = {
      url = "https://github.com/boomdrivedev/timber/releases/download/v0.24.4/timber-aarch64-darwin.tar.gz";
      flake = false;
    };
    timber-aarch64-linux = {
      url = "https://github.com/boomdrivedev/timber/releases/download/v0.24.4/timber-aarch64-linux.tar.gz";
      flake = false;
    };
    timber-x86_64-linux = {
      url = "https://github.com/boomdrivedev/timber/releases/download/v0.24.4/timber-x86_64-linux.tar.gz";
      flake = false;
    };
    # boom through its own flake at its version tag, boom and its Claude
    # Code plugin from this one pin at one revision, following the set's
    # nixpkgs, rust-overlay and nix-darwin, so the paths are the ones the
    # family's cache holds (the-flakes-set-is-each-tool-at-a-release-tag;
    # plugins-come-from-the-tools-flake). At v0.47.0 boom opens each store
    # speaking versions 1, 5, 6 and 7, and gives `boom sends`, which
    # millpond reads, and the person's round that Flume's claims profile
    # `boom` waits on. From v0.40.0 to v0.45.2: a person signs an act on boom's page with
    # a passkey or a security key (v0.40.0), through weir's signer
    # (v0.43.2); a command that holds the store alone answers the reads of
    # others, and a session starts where it cannot read the store
    # (v0.43.0); each drive, one that no account holds among them, keeps
    # its files in its own files.sqlite; its packages name no version and
    # carry their revision, its plugin's manifest names none, and
    # `boom --version` names the revision and the build (v0.44.0); a drive
    # with no store is offered no other drive's ledger (v0.45.1); and its
    # flake's `withVersion` writes bin/boom.version beside the binary,
    # which a running boom reads, so a command of a newer version asks an
    # older `boom host` to end, and an older command uses a newer one as it
    # is (v0.45.2). From v0.46.0 to v0.47.0: boom takes weir d9d6029e, which
    # reads each drive's `stores` in an account's host.toml, and
    # `withVersion` takes a prerelease (v0.46.0); and boom keeps no list of
    # private names, `boom private-names` gone, and `boom log` gives the
    # signed part of every entry (v0.47.0).
    boom = {
      url = "github:boomdrivedev/boom/v0.47.0";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
        nix-darwin.follows = "nix-darwin";
      };
    };
    # millpond through its own flake at its release tag, whose tick the
    # service manager runs each minute for each drive the host names
    # (the-service-manager-ticks-millpond). A drive's inbox is millpond's
    # store for the drive, and its host configuration names no inbox. Its
    # package names no version and its flake gives no `withVersion`, and
    # `millpond --version` names the revision it was built from and its
    # build, so the set takes millpond's version from the tag this pin
    # names, as it takes headwater's and Rollway's (#14;
    # rollway-is-released-as-millpond-is). From v0.2.0 to v0.3.1: a tick
    # finds a send's landing on any branch, by `sluice overview` and each
    # branch's `sluice status` (#9, at v0.2.1); millpond commits versions 1
    # and 5 of its store, writing a take as `v5.CaptureTaken`, each tick
    # takes the waiting `v5.CaptureOffered`, words a member offers through
    # the cloud, which `millpond status` shows, and `millpond items --json`
    # gives each capture marked as a new intent, `new_intents` (#26, at
    # v0.3.0); and it takes weir d9d6029e, so its store for the drive syncs
    # with the cloud only where host.toml lists `millpond` among the drive's
    # stores (v0.3.1). Its host configuration's keys are v0.2.0's.
    millpond = {
      url = "github:boomdrivedev/millpond/v0.3.1";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
      };
    };
    # headwater through its own flake at its release tag, headwater and its
    # Boomdrive plugin from this one pin, following the set's nixpkgs and
    # rust-overlay (the-flakes-set-is-each-tool-at-a-release-tag;
    # plugins-come-from-the-tools-flake). Its package names no version and
    # its flake gives no `withVersion`, and `headwater --version` names the
    # revision it was built from and its build, so the set takes
    # headwater's version, and its plugin's, from the tag this pin names,
    # as it takes Rollway's (#21). From v0.4.0 to v0.6.0, each change at
    # v0.5.0: headwater keeps each repository's held state, the repository
    # named by its origin's owner and name, in its store for the drive,
    # which it speaks at version 1, and no longer in the clone's git
    # directory, the drive `--drive`, else HEADWATER_DRIVE, else `local`,
    # and `headwater ack` keeps a person's word on one release, which each
    # report applies (#15); `headwater check` holds each pin to its
    # dependency channel's head, and the bump holds each move to it (#20),
    # a pin on a branch to the branch's head (#24), and the check fails a
    # declaration in its scope that it cannot read (#41); the capture
    # adapter's configuration names the drive's checkouts, `repositories`,
    # beside `repository`, and the drive, `drive`, and gives one capture of
    # each release, offered to each repository that takes it, and a
    # repository's `[updates] ignore` names the packages it takes no update
    # of (#28); and a tool's archive input moves with its address's tag
    # (#38). At v0.6.1 it takes weir d9d6029e, which reads each drive's
    # `stores` in an account's host.toml. Its plugin's kind is `bump@1`, as
    # at v0.4.0.
    headwater = {
      url = "github:boomdrivedev/headwater/v0.6.1";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
      };
    };
    # Rollway through its own flake at its release tag, its package
    # `rollway`, following the set's nixpkgs and rust-overlay, so its paths
    # are the ones the family's cache holds. Its binary names the revision
    # it was built from and never a version, and its package names none, so
    # the set takes Rollway's version from the tag this pin names
    # (the-flakes-set-is-each-tool-at-a-release-tag;
    # rollway-is-released-as-millpond-is). At v0.3.2 it writes versions 1,
    # 2, 4 and 5 of its store, a write's events committed together or
    # none; a proposal comes in parts, one for each owner, and the plan
    # changes once every part has a yes; each bolt has an owner and a
    # promotion policy, `auto` or `manual`, set by `rollway bolt policy`
    # (v0.3.0). From v0.3.1-pre.4 to v0.3.1, its WebAssembly rules'
    # reading `proposed`, which the cloud's proposals table reads, gives
    # each proposal's repositories and state beside its changes, bolts and
    # units (#39). At v0.3.2 it takes weir d9d6029e, which reads each
    # drive's `stores` in an account's host.toml. Its Boomdrive plugin's kind `plan` is v0.2.2's. Its flake
    # also gives `rollway-claude-plugin`, which the set's marketplace does
    # not list.
    rollway = {
      url = "github:boomdrivedev/rollway/v0.3.2";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
      };
    };
    # The tests' nix-darwin. A host's configuration follows its own, which
    # changes none of the packages.
    nix-darwin = {
      url = "github:nix-darwin/nix-darwin";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ nixpkgs, rust-overlay, ... }:
    let
      inherit (nixpkgs) lib;
      # The systems sluice's flake builds that nixpkgs builds for, each with
      # its job in the cache's workflow: nixpkgs 26.11 refuses
      # x86_64-darwin.
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      tagOf = import ./nix/packages/tag.nix { inherit lib; };

      # The flake's own nixpkgs for one system, which the set and the shell
      # are made with, so their paths are the ones the family's cache holds
      # (the-set-reaches-a-host-from-the-familys-cache).
      pkgsOf =
        system:
        import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

      # What the set knows of each tool's version, for each system: the
      # version that its lock names, or none, with a warning, where an input
      # of the tool holds another file than the lock's
      # (nix/tool-version.nix). Each version that the set writes or gives is
      # read from here.
      pins = lib.genAttrs systems (
        system:
        lib.genAttrs (builtins.attrNames (import ./nix/tool-requirements.nix)) (
          import ./nix/tool-version.nix {
            inherit lib inputs;
            lock = ./flake.lock;
          } system
        )
      );

      # The set for one system, made with the flake's own nixpkgs, so its
      # paths are the ones the family's cache holds. git is the host's own.
      packagesOf =
        system:
        let
          pkgs = pkgsOf system;
          versionOf = tool: pins.${system}.${tool}.version;
          # A tool's own package, given the set's version of the tool by its
          # `withVersion`, or as it is where the set names none.
          versioned =
            tool: package:
            let
              version = versionOf tool;
            in
            if version == null then package else package.withVersion version;
          # A tool's command line, the file of its release for the system,
          # never compiled: the input `<tool>-<system>`, at the version its
          # address in the lock names, which nix/tests/packages.nix holds to
          # the tag of the tool's source, or at none where either input
          # moved
          # (the-flakes-set-is-each-tool-at-a-release-tag).
          releaseFileOf =
            tool:
            pkgs.callPackage ./nix/packages/release-file.nix { } {
              inherit tool;
              version = versionOf tool;
              file = inputs."${tool}-${system}";
              inherit (inputs.${tool}.packages.${system}.default) meta;
            };
          tools = {
            # The runner, built from this tree, for crew's flake to take;
            # no module of the set installs it
            # (boomdrives-flake-builds-the-runner-for-crews-flake).
            # It names no version, and its build is given the root tree of
            # the flake's whole tracked source, which git computes from
            # `self`'s store path, never the path ../.., so evaluation copies
            # nothing. Two commits with one tree give one runner
            # (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
            boomdrive = pkgs.callPackage ./nix/packages/boomdrive.nix {
              platforms = systems;
              source = inputs.self.outPath;
            };
            # Flume's own flake's package, which names no version, given by
            # its `withVersion` the tag the set's lock pins Flume at,
            # without its `v`, as rollway-boomdrive-plugin reads Rollway's:
            # the same files, with bin/flume.version beside the binary,
            # which flume reads for its version, so every installer of the
            # set's Flume installs its version
            # (a-tool-reads-its-version-from-the-package-that-installed-it;
            # design Decision 2 of the change
            # the-set-writes-flumes-inbox-and-sources-for-each-drive). The
            # set's own versions read the same tag
            # (the-set-gives-flume-its-versions-in-host-set).
            flume = versioned "flume" inputs.flume.packages.${system}.flume;
            # timber's command line, the file of its release. It has no source
            # of its own, so timber's plugins are of timber's input.
            timber = releaseFileOf "timber";
            # boom's own flake's package, which names no version, given by
            # its `withVersion` the tag the set's lock pins boom at, without
            # its `v`, as Flume's is: the same files, with
            # bin/boom.version beside the binary, which boom reads for its
            # version, and the package's revision
            # (a-tool-reads-its-version-from-the-package-that-installed-it;
            # the-set-gives-flume-its-versions-in-host-set). Its plugin is
            # boom's flake's own, unchanged, of the same tree at boom's
            # revision, which services.boom holds to the package's
            # (plugins-come-from-the-tools-flake).
            boom = versioned "boom" inputs.boom.packages.${system}.boom;
            inherit (inputs.boom.packages.${system}) boom-claude-plugin;
            # Rollway's own flake's package, unchanged: its
            # flake fetches each git crate by the hash Rollway's own tree
            # holds, and nothing while Nix evaluates, so the set holds no
            # hashes of Rollway's of its own
            # (a-tools-flake-takes-each-git-dependency-from-its-lock). The
            # set takes Rollway's version from the tag its pin names, never
            # from the package (the-set-gives-flume-its-versions-in-host-set).
            inherit (inputs.rollway.packages.${system}) rollway;
            # millpond's own flake's package, which names no version, its
            # git crates fetched by their hashes
            # (nix/packages/with-git-crates.nix). The set takes millpond's
            # version from the tag its pin names, never from the package,
            # as it takes headwater's and Rollway's
            # (the-set-gives-flume-its-versions-in-host-set).
            millpond = pkgs.callPackage ./nix/packages/with-git-crates.nix {
              package = inputs.millpond.packages.${system}.millpond;
              src = inputs.millpond;
              crates = import ./nix/packages/millpond-git-crates.nix;
            };
            # headwater's own flake's package, which names no version, its
            # git crates fetched by their hashes, as millpond's are
            # (nix/packages/with-git-crates.nix). The set takes headwater's
            # version from the tag its pin names, never from the package,
            # as it takes Rollway's
            # (the-set-gives-flume-its-versions-in-host-set).
            headwater = pkgs.callPackage ./nix/packages/with-git-crates.nix {
              package = inputs.headwater.packages.${system}.headwater;
              src = inputs.headwater;
              crates = import ./nix/packages/headwater-git-crates.nix;
            };
            # sluice's command line, `sluice` and `wt-submit`, the file of its
            # release, as timber's is. It has no source of its own, so
            # sluice's plugins are of sluice's input.
            sluice = releaseFileOf "sluice";
            inherit (inputs.herdr.packages.${system}) herdr;
            # Rex's own flake's package, unchanged: Rex's release binary at
            # the release Flume's Rex profile was checked against, its
            # version that release's.
            inherit (inputs.rex.packages.${system}) rex;
            worktrunk = import ./nix/packages/worktrunk.nix {
              package = inputs.worktrunk.packages.${system}.worktrunk;
              tag =
                if versionOf "worktrunk" == null then null else tagOf (import ./flake.nix).inputs.worktrunk.url;
            };
            # Ghostty from the flake's nixpkgs, at the release Flume's window
            # profile was checked against: built from source on Linux, and on
            # macOS, where nothing builds its app from source, Ghostty's own
            # release as `ghostty-bin` gives it.
            ghostty = if pkgs.stdenv.hostPlatform.isDarwin then pkgs.ghostty-bin else pkgs.ghostty;
            # SecretSpec from the flake's nixpkgs, unchanged, as Ghostty is,
            # so its path is the one the family's cache holds
            # (the-set-reaches-a-host-from-the-familys-cache; design
            # Decision 5 of the change
            # a-host-the-cloud-serves-runs-agents-as-two-users). It reads
            # each key a host holds for a reader or an MCP server
            # (secretspec-reads-each-key-a-host-holds-for-a-reader-or-an-mcp-server).
            inherit (pkgs) secretspec;
          };
          # A tool's herdr plugin, of its input at its tag, since the set's
          # sluice and timber, each the file of its release, have no source
          # of their own.
          pluginOf =
            name:
            pkgs.callPackage ./nix/packages/herdr-plugin.nix {
              tool = tools.${name};
              source = inputs.${name};
            };
          plugins = {
            flume-herdr-plugin = pluginOf "flume";
            sluice-herdr-plugin = pluginOf "sluice";
          };
        in
        tools
        // plugins
        // {
          # Flume, the set's resident.
          default = tools.flume;
          # The way in: an app on macOS and a desktop entry on Linux that
          # runs `flume open`.
          boomdrive-launcher = pkgs.callPackage ./nix/packages/launcher.nix { };
          # The set's marketplace of every Claude Code plugin its tools
          # ship but boom's, timber's, Flume's, sluice's and worktrunk's,
          # which the modules install into
          # every Claude Code home of Flume's accounts and the default home,
          # the plugins of the tools the host installs. boom's own module
          # loads boom's plugin, so the marketplace does not list it
          # (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands).
          # timber's, sluice's and worktrunk's plugins are each of its tree
          # at its tag: the set's timber and sluice have no source of their
          # own, and worktrunk's package's source holds only what its build
          # compiles.
          boomdrive-claude-plugins = pkgs.callPackage ./nix/packages/claude-plugins.nix {
            inherit (tools)
              timber
              flume
              sluice
              worktrunk
              ;
            timberSource = inputs.timber;
            sluiceSource = inputs.sluice;
            worktrunkSource = inputs.worktrunk;
          };
          # timber's plugins/herdr at its tag, as Flume's and sluice's are,
          # outside `plugins`, so `herdr-plugins` stays theirs.
          timber-herdr-plugin = pluginOf "timber";
          # headwater's Boomdrive plugin, plugins/boomdrive of headwater's
          # tree at its tag, which headwater's flake gives no package of.
          # headwater's package names its revision and no version, so the
          # plugin's version is the tag the set's lock pins headwater at,
          # without its `v`, as Rollway's plugin's is
          # (plugins-come-from-the-tools-flake;
          # a-boomdrive-plugin-is-one-flake-across-the-tools).
          headwater-boomdrive-plugin = pkgs.callPackage ./nix/packages/headwater-plugin.nix {
            src = inputs.headwater;
            version = versionOf "headwater";
          };
          # Rollway's Boomdrive plugin, plugins/boomdrive of Rollway's tree
          # at its tag, which Rollway's flake gives no package of at the
          # tag. Rollway's package names its revision and no version, so the
          # plugin's version is the tag the set's lock pins Rollway at,
          # without its `v` (plugins-come-from-the-tools-flake;
          # a-boomdrive-plugin-is-one-flake-across-the-tools;
          # rollway-is-released-as-millpond-is).
          rollway-boomdrive-plugin = pkgs.callPackage ./nix/packages/rollway-plugin.nix {
            src = inputs.rollway;
            version = versionOf "rollway";
          };
          # The two plugins in one package a profile holds, which herdr's
          # own `herdr plugin link` links from it.
          herdr-plugins = pkgs.callPackage ./nix/packages/herdr-plugins.nix plugins;
        };
      packages = lib.genAttrs systems packagesOf;

      # A platform's modules: `boomdrive`, also `default`, is the set's
      # module, whose `services.boomdrive.enable` is the set's switch and
      # runs no runner
      # (the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner),
      # with Flume's, sluice's, timber's and boom's own modules, each as its
      # tool's flake gives it at the tag the lock names, none carried here
      # (a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer);
      # and each tool's module again, as its flake gives it. Each tool is
      # turned on by a switch of its own, its module's `enable` or the
      # Boomdrive module's, which the set's switch turns on, so a system that
      # imports `default` without it takes the tools it turns on and
      # nothing else (each-tool-of-the-set-has-a-switch-of-its-own). boom's
      # switch, `services.boom.enable`, is the host's alone, with the set's
      # switch or without: the set's switch does not turn it on. Keyed, as
      # Flume's, timber's and boom's are, so a system that imports `default`
      # and `boomdrive`, or `default` and timber's or boom's flake's own
      # module, takes each once.
      tools = [
        "flume"
        "sluice"
        "timber"
        "boom"
      ];
      modulesOf =
        platform: file:
        let
          toolOf = tool: inputs.${tool}."${platform}Modules".${tool};
        in
        rec {
          boomdrive = {
            _file = ./flake.nix;
            key = "github:agentplot/boomdrive#${platform}Modules.boomdrive";
            imports = [ (import file { inherit packages pins; }) ] ++ map toolOf tools;
          };
          default = boomdrive;
        }
        // lib.genAttrs tools toolOf;
      nixosModules = modulesOf "nixos" ./nix/modules/nixos.nix;
      userPartOf =
        system:
        import ./nix/user-part.nix {
          inherit lib;
          pkgs = pkgsOf system;
          module = nixosModules.default;
        };

      # Each tool's version in the set and the range of its versions the set
      # runs with, for each system, as lib.versions gives them.
      versions = lib.genAttrs systems (
        system:
        import ./nix/versions.nix {
          inherit
            lib
            packages
            pins
            system
            ;
        }
      );
    in
    {
      inherit packages nixosModules;

      # The flake's library: each tool's versions, the text of each
      # release's versions.json, each system's list of the flake's store
      # paths, and the version tag a lock pins.
      lib = {
        # Each tool's version in the set and the range of its versions the set
        # runs with, for each system: `version` the tag the set's lock pins
        # the tool at, without its `v`, as lib.pinnedTag reads it, else the
        # system's package's, or null where the set holds no package of that
        # name or where an input of the tool holds another file than the
        # set's lock names (nix/tool-version.nix), and `requires` the range
        # nix/tool-requirements.nix names, from
        # nix/versions.nix, which the modules read too
        # (the-set-gives-flume-its-versions-in-host-set). lib.versionsJson
        # makes each release's versions.json from them
        # (each-release-names-each-tools-version-range).
        inherit versions;

        # The text of each release's versions.json: each tool of
        # lib.versions to its `version` and its `requires`, one line of JSON,
        # which nix:release-versions writes for timber's publish. Its
        # evaluation fails with nix/versions-json.nix's findings, one to a
        # line, where a tool has no version or no range on a system or two
        # systems give it two, so a release lists only versions every system
        # agrees on (each-release-names-each-tools-version-range;
        # each-release-carries-install-sh-and-versions-json-as-the-flakes-outputs).
        versionsJson =
          let
            made = import ./nix/versions-json.nix { inherit lib versions; };
          in
          if made.findings == [ ] then made.text else throw (lib.concatStringsSep "\n" made.findings);

        # Each system's list of the flake's store paths, the text that
        # nix/set-list.nix makes of packages.<system>: the paths that
        # timber's nix_cache target makes for the system, each package's
        # default outputs, as timber's spec nix-cache-target states them,
        # so `default`, Flume's package, adds no line. nix:set-lists writes
        # it, evaluating and building nothing, for the family's cache,
        # whose apply makes each system's paths and refuses a version whose
        # paths differ from its list
        # (a-nix-closure-is-one-artifact-naming-its-roots;
        # the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies).
        # A list belongs to a commit, which can become a version that the
        # cache builds, and nix:set-lists keys its lists on the commit, so a
        # tree that no commit holds has no list, and its evaluation throws
        # (a-gate-check-fails-what-it-cannot-read).
        setLists = lib.genAttrs systems (
          system:
          if inputs.self ? rev then
            import ./nix/set-list.nix {
              inherit lib;
              packages = packages.${system};
            }
          else
            throw "lib.setLists: the tree holds changes that no commit holds, and a list is kept under its commit"
        );

        # The version tag a lock pins an input at, a beta's with its
        # prerelease, or null: a flake that
        # pins the set fills `services.boomdrive.version` with it from its
        # own lock, and nix/tool-version.nix reads each tool's tag from the
        # set's lock with it (the-set-gives-flume-its-versions-in-host-set;
        # nix/pinned-tag.nix).
        pinnedTag = import ./nix/pinned-tag.nix;

        # One user's part of the set, for each Linux system: the user's
        # services, files and programs as one path, which the user switches
        # to and back with no root, for a machine whose system is somebody
        # else's. A function of `user`, `home` and `settings`, a module of
        # the same options as nixosModules.default, which it evaluates
        # (nix/user-part.nix).
        userPart = lib.genAttrs (lib.filter (lib.hasSuffix "-linux") systems) userPartOf;
      };

      # The boot: a NixOS system with the module, booted on aarch64-linux,
      # the system the boxes run, and on no other system
      # (the-boot-starts-a-place-before-a-set-reaches-a-box; nix/boot.nix).
      # Beside the set it takes Flume's own aarch64-linux package, which
      # compiles Flume, for its stand-in for Claude Code (design Decision 6
      # of the change the-set-writes-flumes-inbox-and-sources-for-each-drive),
      # and the revision the lock pins each tool at whose `--version` names
      # its tag's revision. sluice's and timber's are not among them: each
      # one's file was built by its merge checks, before its merge, and names
      # the revision those checks ran on, never the tag's.
      checks.aarch64-linux = {
        boot = import ./nix/boot.nix {
          pkgs = pkgsOf "aarch64-linux";
          module = nixosModules.default;
          set = packages.aarch64-linux;
          inherit (inputs.flume.packages.aarch64-linux) flume;
          revisions = lib.genAttrs [
            "flume"
            "headwater"
            "millpond"
            "rollway"
          ] (tool: inputs.${tool}.rev);
        };

        # The user's part put in place, moved on and taken back by a user
        # with no root, on the same system (nix/user-part-boot.nix). No
        # workflow runs it.
        user-part = import ./nix/user-part-boot.nix {
          pkgs = pkgsOf "aarch64-linux";
          module = nixosModules.default;
          userPart = userPartOf "aarch64-linux";
        };
      };

      # A host's way in: the set on PATH, starting herdr on entering. The
      # repository's own development shell is devenv's.
      devShells = lib.genAttrs systems (system: {
        default = import ./nix/shell.nix {
          pkgs = pkgsOf system;
          set = packages.${system};
        };
      });

      darwinModules = modulesOf "darwin" ./nix/modules/darwin.nix;
    };
}
