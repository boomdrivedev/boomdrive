# Design

## Context

`boomdrive setup` (`crates/boomdrive/src/setup.rs`) gathers its answers in `answers`, from the flags, then setup's runner file, then a terminal, refusing a missing answer with no terminal by naming every missing flag. It then checks GitHub's sign-in, sets the drive up through crew's implementation (`planes::set_up_entry`, which makes the state repository and runs `crew drive set`), writes the runner's file, links herdr's plugins and loads two launchd agents. Every program it runs goes through one `Run`, the child call on the data directory, and is found on `PATH` by `finder`, so its tests stand each one in (`crates/boomdrive/tests/common/stand.rs`).

A host joins a cloud by `flume host attach --cloud <address> <code>`, which makes the host's key pair, keeps its private half in the host's credential store, and writes one `host.toml` under flume's accounts folder (`a-host-has-no-runner`, `a-hosts-identity-is-a-key-pair-made-on-the-host`, `flume-host-attach-writes-only-host-toml`, `a-hosts-attachment-lies-in-flumes-configuration-folder`). The runner already reads those files, through `weir_attach`, in `crates/boomdrive/src/attached.rs`. With no `host.toml`, each tool's store, timber's among them, stays on the host (`a-host-has-no-runner`, point 2). An account on a timber plan alone syncs timber's store alone (`an-account-on-a-timber-plan-alone-syncs-timbers-store-alone`). The motivation is in proposal.md; the behaviour is in `specs/setup/spec.md`.

## Goals / Non-Goals

**Goals:**

- Setup asks the one question of `boomdrive-setup-asks-where-a-drives-release-history-is-kept`, in its words, at a drive's first setup, and an agent gives the answer as a flag.
- The answer for a cloud attaches the host by flume's own command, once.
- A later setup of the drive, and a second run with the same answers, ask nothing more and attach nothing more.
- A host with no account is called Boomdrive Local (`boomdrive-local`).
- Every other output of boomdrive stays free of an offer, held by a rule over the tree.

**Non-Goals:**

- Setup makes no account, picks no plan and opens no pricing: the cloud's page does each.
- Setup writes no file of flume's or timber's: no `host.toml`, no timber bindings (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).
- Setup makes no local trust domain. timber's own command does that with the owner's security key (`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`), and the set's timber has no `timber init` yet, so setup names nothing of it.
- Setup moves no drive's history. A drive joins the cloud by turning on its sync, at its owner's choice (`a-drive-joins-the-cloud-by-turning-on-its-sync`); a later `--releases cloud` only attaches the host.
- `install.sh`'s attach and its words are unchanged.

## Decisions

### 1. The answer is three flags: `--releases`, `--cloud` and `--code`

`--releases cloud` or `--releases own` is the question's answer. `--cloud <address>` and `--code <code>` are the names that `install.sh` and `flume host attach` already give an attach's address and code (`the-one-install-is-a-script-that-adds-the-set-from-the-flake`), so the family has one pair of words for them. `--cloud` goes with `own` alone, since timber's cloud has one address, `https://app.timber.dev`, a constant of `setup.rs`.

Not taken: one flag, `--releases <address|own>`, which reads a choice and an address as one value and names timber's own address in every agent's line; a `--timber <address>` flag, a third word for the address an attach takes.

### 2. flume attaches the host, and setup only runs it

Where the answer is a cloud and no attachment is at its address, setup runs `flume host attach --cloud <address> <code> --json` through its `Run`, as it runs `crew`, and carries flume's answer as flume printed it. A non-zero exit refuses setup, exit 1, with flume's words. flume owns the attach: it checks the host and its credential store before it spends the code (`an-enrollment-checks-the-host-before-it-sends-the-token`), keeps the key, and writes the one file. So boomdrive holds no host key and writes no `host.toml`, and the family has one way to attach a host.

`flume` joins the programs setup finds before it runs one, only where the answer attaches the host, since a host that keeps its history on itself needs no flume for setup. It comes from `github:boomdrivedev/boomdrive#flume`.

Not taken: attaching through `weir_attach`'s crates in boomdrive, a second owner of the key and the file.

### 3. An attachment at the address is read through `weir_attach`, as the runner reads it

Setup lists the host's attachments by `attached::Attachments` and `weir_attach::read_attachment`, the reader the runner uses, and compares each `cloud_origin` with `weir_attach::Origin::of_address` of the answer's address. `--cloud` is checked by the same function, before any program runs, and refused with weir's reason. One function in weir decides what an origin is, for flume's attach, the runner and setup.

Where one matches, setup runs no attach, opens no page, asks no code and leaves any `--code` given unspent, so a second run with the same `--code` changes nothing. A host attached to another address, such as Boomdrive's own app, is attached to timber's address as well. flume's attach sends the key that it keeps for an account the host is already attached to, so the host stays the same host.

### 4. A drive set up before takes the answer from the host, and no file records it

Where setup's runner file holds the drive, the question has been asked, so with no `--releases` setup asks nothing about the history and attaches nothing, and its answer's `releases` is `{"outcome":"unchanged"}`. This follows setup's rule that an answer not given is taken from the host, and keeps `--add-repository` alone working with no terminal.

Not taken: a key in the runner's file, which must stay byte for byte the file Nix's module renders; a file of setup's own for one choice; asking again at each run, which refuses every later run of an agent that has no terminal.

### 5. Order: the question last, the code after every check, the attach before crew

The question comes after the repositories, as the decision's example shows. For a cloud with no `--code` on a terminal, setup opens the address with `open <address>` once every other answer is read and checked, then asks for the code its page shows. `open` is found on `PATH` and runs through `Run`. Where it is missing or fails, setup names the address and asks. The attach runs after GitHub's sign-in is read and before the implementation's `set_up`, so a refused attach leaves no repository made and no file written, and the code is spent within its minutes, before the long steps, as the machine step's line has an agent attach first (`the-first-runs-machine-step-gives-the-agents-line-with-an-attach-code`).

### 6. A timber the person hosts is a cloud at its own address

A drive's store syncs only through a cloud (`a-store-syncs-only-through-boomdrive-cloud`), so a timber on a host of the person's own that keeps this host's history is a cloud at an address they run, which the host joins as it joins timber's. With an address, `--releases own` attaches the host there. With none, the history stays in timber's store on this host, and setup runs nothing for it.

Not taken: pointing timber's bindings at the person's timber, a file that only timber's own module writes, and a store that a drive's sync never reads.

### 7. Boomdrive Local is read from the attachments after the steps

Once every step is done, setup lists the attachments again. Where none names an account, the answer's `host` is `Boomdrive Local`, `accounts` is `[]`, and the words say `host: Boomdrive Local, attached to no account`. Otherwise `host` is `attached`, with each attachment's `account` and `cloud`. Reading after the attach, rather than deriving it from the answer, makes the name true of the host as flume left it.

### 8. A rule over the tree holds every other output free of an offer

`crates/boomdrive/tests/rules.rs` gains a test that reads every file under `crates/*/src` and `install.sh`, and finds `app.timber.dev` in `crates/boomdrive/src/setup.rs` alone and `app.boomdrive.dev` nowhere, as `only_crews_crate_names_crew` reads the sources for crew's name.

### 9. Claims

This design relies on `boomdrive-setup-asks-where-a-drives-release-history-is-kept`, `boomdrive-local`, `a-host-has-no-runner`, `a-hosts-identity-is-a-key-pair-made-on-the-host`, `flume-host-attach-writes-only-host-toml`, `an-enrollment-checks-the-host-before-it-sends-the-token`, `a-hosts-attachment-lies-in-flumes-configuration-folder`, `a-hosts-attachment-is-host-toml-alone`, `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`, `an-account-on-a-timber-plan-alone-syncs-timbers-store-alone`, `a-store-syncs-only-through-boomdrive-cloud`, `a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`, `a-drive-joins-the-cloud-by-turning-on-its-sync`, `the-first-runs-machine-step-gives-the-agents-line-with-an-attach-code` and `the-one-install-is-a-script-that-adds-the-set-from-the-flake`. It departs from none, and makes no rule of its own: each decision above follows from the claims it names.

## Risks / Trade-offs

- [An agent's first setup with no terminal and no `--releases` is refused] → the refusal names `--releases` among every missing flag, so an agent learns it from one run, and the README's setup section gives it. No other tool runs `boomdrive setup`: crew's setup skill tells its agent never to.
- [The attach code lapses while the person signs up] → the code is asked only once the page is open and every other answer checked, and the attach runs before the long steps. A lapsed code refuses with flume's words, nothing made, and a rerun asks again.
- [A test opens a real browser] → the binary's tests have no terminal, so no test reaches `open`. The terminal's path is tested through `answers` with a stand-in `Run`, and `stand.rs` stands `open` and `flume` in, first on `PATH`.
- [A person answers `cloud` on a host attached to Boomdrive's app] → the origins differ, so setup attaches at timber's address, and flume's attach keeps the host the same host for an account it is already attached to.

## Migration Plan

Nothing moves. A drive that setup's runner file already holds keeps where its history is kept, and a later setup asks nothing of it. Rolling back is a release without the flags, and no file setup wrote changes shape.
