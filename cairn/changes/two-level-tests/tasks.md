---
cairn: tasks
change: two-level-tests
---

# Tasks

- [ ] Owner ruling on Q2 of the proposal (Q1, the family's Q6, is ruling 10: the H tests stay in tests/).
- [x] Rewrite a_failed_source_keeps_the_host_error_whole as a unit test of `RandomError::failed` (message, source downcast) in the test module closing src/lib.rs.
- [ ] Move readme_shows_the_hello_example as ruled in Q2; delete tests/readme.rs.
- [x] The 5 H tests and `host` stay in tests/random.rs (ruling 10).
- [x] Gate: `cargo fmt --check`, `cargo clippy --all-targets` default and all features with `-D warnings`, `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 0, random 6, readme 1) and after (lib 1, random 5, readme 1).
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q2 is ruled and carried out.
