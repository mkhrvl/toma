use std::num::NonZeroU32;
use toma_core::{
    Break::{Long, Short},
    Schedule,
};

#[test]
fn resets_after_each_set() {
    let mut schedule = Schedule::new(NonZeroU32::new(4).unwrap());
    for expected in [Short, Short, Short, Long, Short, Short, Short, Long] {
        assert_eq!(schedule.complete_focus(), expected);
    }
}

#[test]
fn one_round_sets_always_end_in_a_long_break() {
    let mut schedule = Schedule::new(NonZeroU32::MIN);
    assert_eq!(schedule.complete_focus(), Long);
    assert_eq!(schedule.complete_focus(), Long);
}
