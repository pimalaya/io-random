# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the random request, carved out of io-free's `random` module: `RandomBytes`, failing with `RandomError`, with the `RandomIo` capability and the `RandomSlot` slot.

  Paths `io_free::random::*` become `io_random::*`, and `io_free::slot::Random` becomes `io_random::RandomSlot`. The `Io` method `random_bytes` comes with the `RandomAsk` trait, and `RandomBytes` implements io-free's `Fallible`, so a host fails it with `Answer::fail`.
