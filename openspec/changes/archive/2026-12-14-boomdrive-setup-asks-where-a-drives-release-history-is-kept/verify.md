# Verify: boomdrive-setup-asks-where-a-drives-release-history-is-kept

Head verified: `620916c8`, on `change/boomdrive-setup-asks-where-a-drives-release-history-is-kept`, against `bolt/boomdrive-setup-asks-where-release-history-is-kept`.

Verdict: **archived.** The bolt's checks pass, OpenSpec finds every task done and the change valid, and the work meets each requirement of its spec.

## Checks

`sluice exec bolt/boomdrive-setup-asks-where-release-history-is-kept`, run once with no command, against `e3dc5a9` on the bolt: **passed, 6 tasks**. sluice recorded the 6 results under their keys for `620916c`.

| Task | Outcome |
|---|---|
| `boomdrive:format` | passed |
| `boomdrive:lint` | passed (clippy `-D warnings`, the crate's lib test among its targets) |
| `boomdrive:typecheck` | passed |
| `boomdrive:count` | passed, 20 of 20 |
| `root:format` | passed, 819 files, 0 changed |
| `nix:typecheck` | passed, every case holds |

## OpenSpec

- `openspec instructions apply --change boomdrive-setup-asks-where-a-drives-release-history-is-kept --json`: `state` is `all_done`. All 20 tasks are ticked, 1.6 among them: the `answers` tests' `Terminal` holds `said.iter().copied()` over its `'static` slice, which `boomdrive:lint` passes.
- `openspec validate boomdrive-setup-asks-where-a-drives-release-history-is-kept --strict`: `Change 'boomdrive-setup-asks-where-a-drives-release-history-is-kept' is valid`.

## Requirements against the work

Each requirement of `specs/setup/spec.md` has code and a test on the head:

| Requirement | Where it is met |
|---|---|
| Setup takes where the history is kept as flags | `main.rs` `--releases`, `--cloud`, `--code`; `setup::Flags`; `TIMBER_CLOUD`; `attached_to_timbers_cloud` |
| A terminal is asked where the history is kept | `HISTORY_QUESTION` in the spec's words, `asked_releases`; `history_asked_after_the_repositories_in_its_words`, `history_two_and_an_empty_line_keeps_it_on_this_host`, `history_answer_neither_choice_names_releases` |
| A drive set up before keeps where its history is kept | `Releases::Unchanged` where the runner file holds the drive; `history_of_a_drive_set_up_before_is_not_asked`, `a_repository_added_later_keeps_where_its_history_is_kept` |
| The history's answers are checked before any program runs | `releases_flags`, `origin_of` (`Origin::of_address`); `checked_a_place_that_is_neither`, `checked_an_address_for_timbers_cloud`, `checked_an_address_weir_refuses`, `checked_a_code_with_nothing_to_attach`, `checked_an_address_with_no_releases` |
| The answer for a cloud attaches the host by flume's own command | `attach`, run after `gh auth status` and before `set_up_entry`; `attached_to_timbers_cloud` checks the order against `gh repo` and `crew` |
| The page is opened where a terminal asks for the code | `opened`, then the code asked; `code_asked_once_the_page_is_opened`, `code_asked_with_the_address_named_where_open_is_missing`, `code_missing_with_no_terminal_names_code` |
| A timber the person runs keeps the history on this host or at its address | `Releases::OnThisHost`, `Whose::Own`; `on_this_machine`, `one_the_person_hosts` |
| A host attached at the address is not attached again | `attached_at` through `Attachments::read`, outcome `was_attached`; `already_attached_to_timbers_cloud`, `code_not_asked_where_an_attachment_is_at_the_address` |
| flume's refusal of the attach refuses setup | non-zero exit refused, exit 1; `a_lapsed_code_refuses_setup` |
| A host with no account is called Boomdrive Local | the attachments read again after the steps, `host: Boomdrive Local, attached to no account`; `boomdrive_local`, `an_attached_host` |
| No output but setup's question offers a product | `app.timber.dev` in `crates/boomdrive/src/setup.rs` alone and `app.boomdrive.dev` in no file of `crates/*/src` or `install.sh`; `rules.rs` `only_setup_names_a_products_app` |
| Modified: each answer a flag; a terminal asked; setup's own answers; programs found; exit codes; run again | `EVERY` gains `--releases own`; `an_answer_missing_with_no_terminal_names_each_flag`, `a_terminal_is_asked_in_order`, `flume_missing_where_the_host_is_attached`, `run_again_once_attached`; `the_answer` holds `releases`, `host` and `accounts` |

The README's setup section gives the flags, the question in its words, `flume` among the programs checked, the attach as the step before crew's, and Boomdrive Local, as task 5.1 asks.

The tests named above ran in no step of this stage: the bolt's checks run no test but `boomdrive:count`.
