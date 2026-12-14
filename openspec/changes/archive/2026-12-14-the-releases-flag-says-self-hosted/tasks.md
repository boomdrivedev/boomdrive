# Tasks

## 1. The flag says self-hosted

- [x] 1.1 `releases_flags` in `crates/boomdrive/src/setup.rs` takes `--releases self-hosted` where it took `own`, `Whose::Own` is `Whose::SelfHosted`, and every refusal that names the flag's values names `cloud` and `self-hosted`; `asked_releases` reads `2` as `self-hosted` and its refusal names it. `--releases own` falls to the refusal of a value that is neither. Verify `devenv shell -- cargo test -p boomdrive --lib setup::answers::checked_` passes.
- [x] 1.2 `attach` gives `releases.kept` `self_hosted_timber` for a timber the person runs, on this host or at its address, and `releases_words` says `self-hosted timber`. Verify `devenv shell -- cargo test -p boomdrive --test setup on_this_machine` and `devenv shell -- cargo test -p boomdrive --test setup one_the_person_hosts` pass.
- [x] 1.3 `Command::Setup` in `crates/boomdrive/src/main.rs` names `cloud|self-hosted` as the value of `--releases` and `--releases self-hosted` in the help of `--cloud`. Verify `devenv shell -- cargo check -p boomdrive` passes.
- [x] 1.4 `EVERY`, `a_second_drive_keeps_the_first`, `one_the_person_hosts`, `on_this_machine` and `the_answer` in `crates/boomdrive/tests/setup.rs`, and the `answers` tests in `setup.rs`, give `--releases self-hosted` and read `self_hosted_timber`, as the modified scenarios give them. Verify `devenv shell -- cargo test -p boomdrive --test setup` passes.
- [x] 1.5 A test `checked_own_is_neither` in `setup.rs`'s `answers` tests refuses `--releases own` as a usage error naming `"own"`, `cloud` and `self-hosted`. Verify `devenv shell -- cargo test -p boomdrive --lib setup::answers::checked_own_is_neither` passes.

## 2. The README

- [x] 2.1 README's "Setting up a drive on a Mac Nix does not manage" gives `--releases self-hosted` in its first example and names `self-hosted` in its flags' paragraph. Verify `sluice exec main -- moon run root:format` passes.
