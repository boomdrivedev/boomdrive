# Verify

The change `the-runner-links-drives-and-gives-flume-their-repositories`,
on the branch
`change/the-runner-links-drives-and-gives-flume-their-repositories` at
`1c44a02d`, cut from `bolt/the-runner-links-each-drive-to-its-cloud-drive`,
verified on 2026-12-05.

**Verdict: the whole checks pass and the work holds. The change is
archived.**

## The whole checks

`devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast'`,
run once, exited 0: 41 tasks completed, 17 of them replayed from the
cache, in 3 m 57 s.

| Project | Tasks | Outcome |
|---|---|---|
| `boomdrive` | format, lint, typecheck, test | pass; 847 tests, 847 passed |
| `boomdrive-control` | format, lint, typecheck, test | pass; 48 tests, 48 passed |
| `boomdrive-crew` | format, lint, typecheck, test | pass; 190 tests, 190 passed |
| `boomdrive-hosted` | format, lint, typecheck, test | pass; 234 tests, 234 passed |
| `nix` | format, lint, typecheck, test, mac-sh | pass; `nix: test: every case holds` |
| `site` | install, check, build, test, workflow | pass |
| `site-address` | install, format, lint, typecheck, test | pass |
| `models` | typecheck | pass |
| `root` | format, toolchain, specs, changes, commits, releases, install, versions, workflow | pass; `root:specs` 30 passed, 0 failed |

moon warned that it could not archive the outputs of `boomdrive:test`
and `nix:test` into `.moon/cache/outputs`; both tasks passed, and the
warning changes no outcome.

Every test that the change's tasks name passed in that run:

- `attached::tests::each_attached_drive_with_its_names` (1.1)
- `links::tests::a_name_matches_its_drive_in_any_case_with_spaces_or_underscores`
  and `afterthought_matches_afterthought` (2.1)
- `links::tests::a_start_keeps_the_link`, `a_links_file_that_is_not_json`,
  `no_links_file` (2.2)
- `links::tests::a_drive_linked_by_its_name`,
  `spaces_and_underscores_read_as_hyphens`, `no_drive_of_its_name`,
  `a_drive_with_no_name_in_host_toml`,
  `a_drive_with_a_cloud_id_is_not_linked`, `a_link_is_said_once`,
  `a_rename_in_the_cloud_keeps_the_link`,
  `a_link_removed_by_hand_while_the_runner_is_stopped`,
  `two_matches_said_once`, `a_third_match_said_again`,
  `one_match_left_links_it` (2.3)
- `carry::tests::a_cloud_id_written_while_the_runner_runs`;
  `offers` `a_linked_drives_launch`, `a_cloud_id_wins_over_a_link`,
  `a_linked_drive_whose_attachment_is_gone`,
  `an_attachment_made_while_the_runner_runs_links_at_the_next_launch`;
  `family` `a_place_the_runner_launches_goes_to_the_attached_drives_store`,
  `a_place_the_runner_launches_goes_to_flume_local` (2.4)
- `cloud_drives` `a_drive_linked_at_the_keeping_pass`,
  `nothing_of_the_configuration_or_of_flumes_is_written_for_a_link` (2.5)
- `family` `each_tools_version_is_its_tags`; `nix:test` (3.1)
- `flume_host` `the_least_flumes_protocol`, `another_protocol`;
  `flume::tests::versions_taken`,
  `a_flume_older_than_the_least_is_refused` (3.2)
- `given::tests::a_drives_repositories_given`,
  `two_drives_that_name_one_cloud_drive`,
  `a_drive_no_attachment_names_is_given_too`,
  `a_repository_whose_clone_is_not_made` (4.1)
- `flume_host` `the_drives_repositories_asked_in_flumes_form`,
  `a_flume_host_that_refuses_the_ask` (4.2)
- `given::tests::the_last_cloud_id_removed`,
  `flume_host_stops_and_comes_back`, `a_flume_host_that_refuses_the_ask`,
  with `an_ask_naming_no_drive_asked_until_taken` and
  `another_why_said_again` (4.3)
- `cloud_drives` `a_runner_that_carries_no_part`,
  `a_runner_that_carries_no_part_gives_a_linked_drives_repositories`,
  `given_at_each_keeping_pass`,
  `a_repository_the_configuration_no_longer_gives`,
  `boomdrive_run_once_gives_them_once`, `nothing_of_flumes_is_written`
  (4.4)
- `root:changes` (5.1); `boomdrive:lint` and `root:format` (2.4, 2.6,
  3.3, 4.4, 4.5)

## OpenSpec

- `openspec instructions apply --change the-runner-links-drives-and-gives-flume-their-repositories --json`:
  state `all_done`, each of the 16 tasks done.
- `openspec validate the-runner-links-drives-and-gives-flume-their-repositories --strict`:
  `Change 'the-runner-links-drives-and-gives-flume-their-repositories' is valid`.

## Tasks

- **1.1** `Attachments::named()` reads each `host.toml` once through
  `weir_attach::read_attachment` (`attached::named_in`), each id once,
  sorted, with each name once in the files' order; `drives()` and
  `drives_in` are the ids of it. `target_in` gives the launch's target
  from one read.
- **2.1** `links::matches` holds a name to its drive by its reading:
  lower case, each space and `_` as `-`. The property test generates
  drive names of the configuration's form, writes each letter in either
  case and each `-` as `-`, ` ` or `_`, and holds each to match, a name
  with more after it and another drive's name not to match.
- **2.2** `Links::read` reads `<data>/drive-links.json` as
  `{"links":{…}}`, `deny_unknown_fields`, an empty id refused; a missing
  file is no links; a file that does not read, or cannot be read, sets
  the run unread and gives the start's line, and the file is never
  written in that run. `links::write` writes the whole file to
  `drive-links.json.partial`, syncs it and renames it over the file.
- **2.3** `Links::cloud_drive` gives the `cloud_id` first, untouched by
  links; else the link; else one match links, keeps and says the line;
  two or more say the line where their ids differ from the ones last
  said, in order of id; one or none forgets what was said. One `Mutex`
  holds it.
- **2.4** `Clones::drive_of` replaces `Clones::cloud_drive` in
  `Configured` and `FakeClones`. `carry.rs` reads `attachments.named()`
  once at the offer's turn, then `drive_of`, `Links::cloud_drive` and
  `attached::target_in`, and hands the target to `Unattached::read`.
  `Runner` makes `Links` at its start from the data directory, under its
  lock, and `main` says the unread line before the first pass; `Host`
  shares it with each part's `Carrier`. The bench and `pass.rs`'s carrier
  take a `Links` of a scratch data directory, and the bench gains
  `attach_named`.
- **2.5** `Runner::link` runs `Links::cloud_drive` over every drive of the
  pass's configuration, with the attachments read once, in `Runner::once`
  and in each keeping pass of `Runner::keep`, before the keeper's pass.
- **2.6** `README.md`'s "The configuration" says the link, its match,
  that `cloud_id` wins, the two-match line and that a rename keeps it;
  "Running on a host" names `<data>/drive-links.json` (lines 336, 346,
  351), its form, its unread line, and how a person removes or
  overrides a link; the control pass says a launch names the `cloud_id`
  or link.
- **3.1** `flake.nix`'s `flume` names `v0.45.0`, locked at `12493c09`,
  the tag's commit in flume's clone; only `flume`'s lock entry moves.
  `nix/least-versions.nix` names `0.45.0`. flume v0.45.0 carries the
  spec `drive-repositories`, whose ask is the one the runner sends. No
  commit of flume between `v0.42.0` and `v0.45.0` carries a breaking
  change or a `Host-move:` footer, so `13b67137` names no host move, as
  its message says.
- **3.2** `flume::LEAST` is `(0, 45, 0)` and `flume_host::PROTOCOL` is 4,
  the protocol that flume v0.45.0's flume host names (`served::PROTOCOL`
  in flume's tree at the tag); both modules' words name them. `StubHost`
  answers its hello with `flume_host::PROTOCOL`. `protocol_4` is
  `the_least_flumes_protocol`; `another_protocol` names protocol 1 and
  the runner's. The tests of the least read `flume::LEAST`.
- **3.3** `grep -n 'protocol 4' README.md` prints nothing; the README
  names Flume 0.45.0 and its protocol, number 4.
- **4.1** `given::drives` gives each id by `cloud_id` or link, once, in
  the order the configuration first names it, with each repository of
  each drive naming it, once, in the configuration's order, reading no
  clone and no attachment.
- **4.2** `flume_host::give` opens its own connection, says the hello,
  sends `{"ask":"repositories","drives":{<id>:[<owner>/<name>, …]}}`,
  reads one line within `ANSWER_WAIT` and closes; `{"taken":true}` is
  taken, `{"error":…}` is an error of flume host's words, any other line
  an error naming it. The form and the answers are those of flume
  v0.45.0's `drive-repositories` spec. `StubHost` takes the ask,
  records it, answers `{"taken":true}`, or `{"error":…}` with the test's
  words once told to refuse.
- **4.3** `Given::pass` asks nothing with no drives unless the run gave
  drives since the last empty ask taken, which it then asks until it is
  taken; it says the not-taken line where the why differs from the last
  said, and the taken-again line at the first ask taken after one that
  was not.
- **4.4** `Runner::give` runs `Given` under a `Mutex` on the loop's
  thread after `Runner::link` and before the keeper's pass, in
  `Runner::once` and each keeping pass of `Runner::keep`, over
  `Where::socket()`; a socket not found or a give not taken is a why,
  and the pass goes on.
- **4.5** `README.md`'s "Carrying the control plane's work" says the
  give, its ask, that a runner that carries no part gives too, that
  flume host sends them on and the runner writes no file of flume's,
  and its two lines (lines 1600, 1602).
- **5.1** `root:changes` passed: the change archives alone into a
  scratch copy of the specs, and each spec it writes passes the strict
  check.

## Requirements and scenarios

### configuration

**A drive may name its drive in the cloud** (modified). The
configuration's reading of `cloud_id` is unchanged and its tests pass.
A drive with no `cloud_id` names a cloud drive only by `Links`, kept in
the data directory; `nothing_of_the_configuration_or_of_flumes_is_written_for_a_link`
holds the configuration's files byte for byte through a run that links
("A drive naming no cloud drive"). The other three scenarios are the
existing configuration tests.

### work-into-flume

**A launch names the cloud drive its repository's drive names**
(modified). The launch reads `cloud_id`, else the link, then the
attachments read at the offer's turn. The scenarios that were there
before pass as they stood, now through `drive_of` and `Links`; "A
linked drive's launch" is `a_linked_drives_launch`, and "A cloud id
wins over a link" is `a_cloud_id_wins_over_a_link`, the link kept and no
link line said.

**A cloud id no attachment names is said once while it stands**
(modified). A link's id goes through the same `Unattached::read` as a
`cloud_id`'s. "A linked drive whose attachment is gone" is
`a_linked_drive_whose_attachment_is_gone`: `local`, the line once, the
link kept. "A drive with no cloud id says nothing" holds: with no link
and no match, `Links::cloud_drive` gives none and says nothing, and the
target is `local`.

**A drive with no cloud id is linked once to the one attached drive of
its name** (added). Linked at each keeping pass (`Runner::link`) and at
each launch's turn (`carry.rs`). Each scenario is a unit of its name in
`links.rs` or a test in `offers.rs` and `cloud_drives.rs`:
`a_drive_linked_by_its_name` and `a_drive_linked_at_the_keeping_pass`,
`spaces_and_underscores_read_as_hyphens`, `no_drive_of_its_name`,
`a_drive_with_no_name_in_host_toml`,
`a_drive_with_a_cloud_id_is_not_linked`,
`an_attachment_made_while_the_runner_runs_links_at_the_next_launch`,
`a_link_is_said_once`.

**A link is kept by the cloud drive's id in the runner's own state**
(added). `<data>/drive-links.json`, read at the start, written only by
`links::write`. "A rename in the cloud keeps the link":
`a_rename_in_the_cloud_keeps_the_link`. "A start keeps the link":
`a_start_keeps_the_link`. "Nothing of the configuration or of flume's
is written": `nothing_of_the_configuration_or_of_flumes_is_written_for_a_link`.
"A link removed by hand while the runner is stopped":
`a_link_removed_by_hand_while_the_runner_is_stopped`.

**Two attached drives that match one drive link neither** (added).
"Two matches said once", "A third match said again" and "One match left
links it" are the units of those names; the line names each match in
order of id, as `named_in` sorts the ids.

**A links file that does not read links nothing** (added). "A links
file that is not JSON": `a_links_file_that_is_not_json`, over `not
json`, a non-string id, an empty id, an unknown field and no `links`,
the file unchanged after each; a drive with a `cloud_id` still gives
it. `main` says the line once, before the first pass. "No links file":
`no_links_file`, the data directory left empty.

### running

**The runner hears Flume's status from flume host** (modified). "A
runner that carries no part": `a_runner_that_carries_no_part`, the stub
flume host asked nothing where no drive names a cloud drive. The other
scenarios are the existing subscription tests, which pass.

**The socket and its protocol are flume host's own** (added, in place of
the removed "The socket is flume host's own"). "The socket of a scratch
home" is the existing test of `Where`. "Another protocol":
`another_protocol`, naming protocol 1 and the runner's. "The least
Flume's protocol": `the_least_flumes_protocol`.

**Each keeping pass gives flume host each drive's repositories**
(added). "A drive's repositories given", "Two drives that name one
cloud drive", "A drive no attachment names is given too" and "A
repository whose clone is not made" are the units of `given.rs`; "A
repository the configuration no longer gives", "Given at each keeping
pass", "boomdrive run --once gives them once" and "Nothing of flume's
is written" are the tests of those names in `cloud_drives.rs`, over the
stub flume host.

**A runner that carries no part connects to flume host only to give the
drives' repositories** (added).
`a_runner_that_carries_no_part_gives_a_linked_drives_repositories`:
each keeping pass gives `drv-a`'s repositories, and the stub is asked
no subscription and no status.

**An ask naming no drive follows the last drive given, once** (added).
`the_last_cloud_id_removed`: one ask naming no drive after the pass that
gave `drv-a`, then nothing.

**flume host that does not take the repositories is said once while it
stands** (added). `flume_host_stops_and_comes_back` and
`a_flume_host_that_refuses_the_ask` in `given.rs`, and
`a_flume_host_that_refuses_the_ask` in `flume_host.rs` for flume host's
words through the socket.

**The socket is flume host's own** (removed). Its protocol-4 scenario is
`the_least_flumes_protocol`, and the requirement that replaces it is
above.

## Findings

None that stops the archive.
