//! Deterministic session rules independent of the clock and desktop.
#![forbid(unsafe_code)]

mod schedule;

pub use schedule::{Break, Schedule};
