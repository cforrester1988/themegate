//! Runs `gate check --watch`, changes files and reads what it prints. One program, so that
//! the tests that wait do it at the same time.

#[path = "../common/mod.rs"]
mod common;

mod after_a_save;
mod how_it_ends;
mod same_as_fresh;
mod watching;
