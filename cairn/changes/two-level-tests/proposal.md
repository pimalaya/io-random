---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations. This proposal is the inventory; it changes no code.

io-random holds one request and one decision of its own: `random_bytes` refuses a reply of another length (src/lib.rs lines 177-190). It has no host and no I/O; its integration level lives in io-random-std, whose tests draw from the OS source. The tests of tests/random.rs drive a `Pump` by hand, each yield answered in process by a closure (`host`): hand drivers, not fakes. Their place is the family's open question Q6.

## Summary

Pure unit tests in src/: 0.

Classified: 7 tests, all in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 0 | |
| U, unit | 2 | random.rs 1, readme.rs 1 |
| H, hand driver in tests/ | 5 | random.rs 5 |
| F, C, O, P, G | 0 | |
| I, integration | 0 | |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, random 6, readme 1. After, Q6 answered "stay": lib 2, random 5, readme gone. Q6 answered "move": lib 7, the random and readme binaries gone.

## Tables

### tests/random.rs

The driver is `host` (lines 51-76) with `counted` (lines 78-81): 31 lines, a `Pump` over `Source` resumed by the test, each reply from the test's closure.

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| the_bytes_asked_reach_the_coroutine | H | The count reaches `host`, the bytes come up. | Q6 |
| a_host_without_a_source_says_so | H | `Unavailable` replied, its message and no source. | Q6 |
| a_failed_source_keeps_the_host_error_whole | U | Pins `RandomError::failed`, its message and its source downcast; the coroutine path is the one of the test above. | src/lib.rs test module, on a built `RandomError::failed(io::Error)` |
| a_reply_of_another_length_fails | H | The crate's own decision in `random_bytes`: 4, 0 and 17 bytes for 16 asked fail with `Length`. | Q6 |
| the_request_forwards_through_a_layer | H | The `frozen` layer (lines 142-161) forwarding by `RandomBytes::forward`, under `host`. | Q6 |
| a_host_failing_the_request_reaches_the_coroutine | H | The `Answer::fail` path (`Fallible`), an inline `Pump` loop. | Q6 |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module; family question Q2 |

## Test-only code

Production code: none. No `#[cfg(test)]` item, no test-only constructor or constant in src/lib.rs.

Fakes in tests/: none. `host` is a hand driver; `frozen` is a layer, the code under test.

## Integration gaps

None in this crate: it holds no I/O. Real draws are io-random-std's tests/random.rs.

## Questions for the owner

- Q1 (family Q6): the 5 H tests stay in tests/random.rs, or move to the test module of src/lib.rs with `host` copied there.
- Q2 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
