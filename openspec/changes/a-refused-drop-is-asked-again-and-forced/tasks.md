# Tasks

## 1. Flume's forced drop

- [ ] 1.1 `flume::Act::Drop` has `force`, and a forced drop's argv is `drop <place> --force`. `flume::not_quiet` reads a reason that holds the words "not quiet" (design Decision 1). True when `devenv shell -- cargo test -p boomdrive --test flume each_acts_argv` passes, and `devenv shell -- cargo test -p boomdrive --lib flume::` passes.

## 2. The part asks a drop refused as not quiet again, forced

- [ ] 2.1 `hands::Job::ForcedDrop` waits on the runner's pause, then runs the forced drop, and `hands::carried` and `Carrier` take the pause, which `run.rs` gives from its edge and its stop (design Decisions 2 and 3). True when `devenv shell -- cargo test -p boomdrive --test acts` passes, proving "A drop refused as not quiet is asked again and forced", "A drop refused for another reason is not forced", "A forced drop refused" and "The runner stops during the wait".
- [ ] 2.2 A retry that Flume refuses as not quiet is answered in Flume's words and never forced. True when `devenv shell -- cargo test -p boomdrive --test acts a_refusal_carried_with_flumes_words` passes, proving "A refusal of a retry is never forced".
