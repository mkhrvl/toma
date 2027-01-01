use std::num::NonZeroU32;
use toma_core::Schedule;

fn main() {
    let rounds = NonZeroU32::new(4).unwrap();
    let mut schedule = Schedule::new(rounds);
    println!("Toma | Sample break schedule");
    for round in 1..=rounds.get() {
        println!("After focus {round}: {:?} break", schedule.complete_focus());
    }
}
