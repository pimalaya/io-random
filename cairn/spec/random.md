---
cairn: spec
capability: random
status: current
---

# Random

The random request of io-random, how a coroutine asks it, how it fails and how it passes through a layer. A host performs it (io-random-std), a layer may answer it as a coroutine (fixed bytes in a test); io-free knows none of it.

### Requirement: The request lives at the crate root

`RandomBytes`, its error `RandomError`, the `RandomIo` capability and `RandomSlot` SHALL live at the crate root. A coroutine SHALL ask it through `RandomAsk::random_bytes`, implemented for every `io_free::io::Io`, bound by `RandomIo` or `io_free::vocab::Yields<RandomBytes>`. The request SHALL route to `RandomSlot`. No module SHALL re-export another's items.

#### Scenario: A nonce drawn by a library
- GIVEN a library coroutine drawing a nonce
- WHEN it imports the request
- THEN it bounds its vocabulary by `io_random::RandomIo`, and `random_bytes` comes with `io_random::RandomAsk` in scope

### Requirement: Random bytes are asked of the host

`RandomBytes` SHALL ask a number of bytes: the host SHALL reply with exactly that many, drawn from a cryptographically secure source, or with a `RandomError`. A host without such a source SHALL answer `Unavailable`, never bytes from a weaker one, and a source failing SHALL be `Failed`, keeping the host's error whole as its source. `RandomAsk::random_bytes` SHALL fail with `Length` when the host gave another number of bytes than asked. `RandomBytes` SHALL implement `io_free::vocab::Fallible` with `RandomError`, so a host fails it with `Answer::fail`.

`RandomError` SHALL be `#[non_exhaustive]`. Coroutines SHALL need no source of randomness of their own, and the crate SHALL name the request only, depending on no crate to answer it.

#### Scenario: A nonce drawn
- GIVEN a coroutine needing an 18-byte nonce
- WHEN it asks `RandomAsk::random_bytes(18)`
- THEN the host is asked 18 bytes once, and the coroutine gets the 18 bytes it drew

#### Scenario: A host without a source
- GIVEN a host with no cryptographically secure source
- WHEN a coroutine asks random bytes
- THEN the host answers `RandomError::Unavailable`, and the coroutine fails its exchange instead of the host panicking

#### Scenario: A short reply
- GIVEN a coroutine asking 16 random bytes
- WHEN the host answers 4
- THEN the coroutine gets `RandomError::Length { asked: 16, given: 4 }`

### Requirement: The request forwards

`RandomBytes` SHALL implement `io_free::forward::Forward`, its reply going up as is.

#### Scenario: A layer over a coroutine drawing bytes
- GIVEN a layer answering the clock itself and forwarding `RandomBytes` below
- WHEN its inner coroutine draws twice, the host refusing the second draw
- THEN the host below is asked both counts, and the inner coroutine gets the bytes, then `Unavailable`
