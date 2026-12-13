---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free's random module (io-free 6888fc1, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`. This is the randomness domain, in a new repository.

The request, its parameter, reply and error came over unchanged in behaviour. What changed is the shape around it:

- paths: `io_free::random::*` became `io_random::*`, everything at the crate root;
- the `Io` method `random_bytes` became the extension trait `RandomAsk`: io-free can no longer hold it as an inherent method;
- `RandomBytes` implements io-free's `Fallible` (`type Error = RandomError`), new: a host fails it with `Answer::fail`, as any fallible request of the family;
- `io_free::slot::Random` became `RandomSlot`.

io-free's tests/random.rs came over with the request, its clock now a request of the test's own (io-random depends on no other domain), plus a failure answered through `Answer::fail`.

Capabilities recorded: random.
