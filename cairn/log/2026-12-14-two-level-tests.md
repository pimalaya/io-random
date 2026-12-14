---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels: the error mapping is a unit test

The inventory of cairn/changes/two-level-tests met the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests). a_failed_source_keeps_the_host_error_whole moved from tests/random.rs to the test module closing src/lib.rs: it builds `RandomError::failed` over an `io::Error` and checks the message and the source downcast, with no coroutine (the reply's path up is the one the_bytes_asked_reach_the_coroutine drives). Ruling 10 answers Q1: the five hand-driven tests stay in tests/random.rs, on the one `host` driver.

Left for the owner, the change staying `active`: Q2 (tests/readme.rs, a family-wide question).

Counts per binary: before lib 0, random 6, readme 1; after lib 1, random 5, readme 1.
