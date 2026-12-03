// Shared helpers for integration tests.
//
// Each file under `tests/` is a separate crate, so this module is compiled into
// every test binary that declares `mod support;`. Only some of those binaries
// use every helper, hence the allowance below.

#![allow(dead_code)]

pub mod worker_fixture;
