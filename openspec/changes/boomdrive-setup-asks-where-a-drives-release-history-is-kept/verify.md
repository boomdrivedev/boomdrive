# Verify: boomdrive-setup-asks-where-a-drives-release-history-is-kept

Head verified: `3a7298bd`, on `change/boomdrive-setup-asks-where-a-drives-release-history-is-kept`, against `bolt/boomdrive-setup-asks-where-release-history-is-kept`.

Verdict: **not archived.** The bolt's gate fails on `boomdrive:lint`. The work otherwise meets the change.

## Checks

`sluice exec bolt/boomdrive-setup-asks-where-release-history-is-kept`, run once with no command: 6 tasks, 5 passed, 1 failed.

- Passed, among them: `boomdrive:typecheck`, `boomdrive:count` (20 of 20), `nix:typecheck`.
- **Failed: `boomdrive:lint`**. clippy, with `-D warnings`, refuses the crate's lib test:

  ```
  error: unnecessary use of `to_vec`
      --> crates/boomdrive/src/setup.rs:1909:23
       |
  1909 |                 said: said.to_vec().into_iter(),
       |                       ^^^^^^^^^^^^^^^^^^^^^^^^^ help: use: `said.iter().copied()`
       |
       = note: `-D clippy::unnecessary-to-owned` implied by `-D warnings`
  error: could not compile `boomdrive` (lib test) due to 1 previous error
  ```

  The line is in `Terminal::new`, in the `answers` test module that this change adds. The apply stage must fix it.

## OpenSpec

- `openspec instructions apply --change boomdrive-setup-asks-where-a-drives-release-history-is-kept --json`: `state` is `all_done`. All 19 tasks are ticked.
- `openspec validate boomdrive-setup-asks-where-a-drives-release-history-is-kept --strict`: `Change 'boomdrive-setup-asks-where-a-drives-release-history-is-kept' is valid`.

## Requirements against the work

Each requirement of `specs/setup/spec.md` has code and a test on the head:

| Requirement | Where it is met |
|---|---|
| Setup takes where the history is kept as flags | `main.rs` `--releases`, `--cloud`, `--code`; `setup::Flags`; `attached_to_timbers_cloud` |
| A terminal is asked where the history is kept | `HISTORY_QUESTION`, `asked_releases`; `history_asked_after_the_repositories_in_its_words`, `history_two_and_an_empty_line_keeps_it_on_this_host`, `history_answer_neither_choice_names_releases` |
| A drive set up before keeps where its history is kept | `Releases::Unchanged` where the runner file holds the drive; `history_of_a_drive_set_up_before_is_not_asked`, `a_repository_added_later_keeps_where_its_history_is_kept` |
| The history's answers are checked before any program runs | `releases_flags`, `origin_of` (`Origin::of_address`); the `checked_*` tests |
| The answer for a cloud attaches the host by flume's own command | `attach`, run after `gh auth status` and before `set_up_entry`; `attached_to_timbers_cloud` checks the order against `gh repo` and `crew` |
| The page is opened where a terminal asks for the code | `opened`, then the code asked; `code_asked_once_the_page_is_opened`, `code_asked_with_the_address_named_where_open_is_missing`, `code_missing_with_no_terminal_names_code` |
| A timber the person runs keeps the history on this host or at its address | `Releases::OnThisHost`, `Whose::Own`; `on_this_machine`, `one_the_person_hosts` |
| A host attached at the address is not attached again | `attached_at` through `Attachments::read`; `already_attached_to_timbers_cloud`, `code_not_asked_where_an_attachment_is_at_the_address` |
| flume's refusal of the attach refuses setup | non-zero exit refused, exit 1; `a_lapsed_code_refuses_setup` |
| A host with no account is called Boomdrive Local | the attachments read again after the steps; `boomdrive_local`, `an_attached_host` |
| No output but setup's question offers a product | `TIMBER_CLOUD` in `setup.rs` alone; `rules.rs` `only_setup_names_a_products_app` |
| Modified: each answer a flag; a terminal asked; setup's own answers; programs found; exit codes; run again | `EVERY` gains `--releases own`; `an_answer_missing_with_no_terminal_names_each_flag`, `a_terminal_is_asked_in_order`, `flume_missing_where_the_host_is_attached`, `run_again_once_attached` |

The README's setup section gives the flags, the question in its words, `flume` among the programs checked, the attach as the first step, and Boomdrive Local, as task 5.1 asks.

None of these tests ran in this stage: the gate runs no test but `boomdrive:count`.
