use std::num::NonZeroU32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Break {
    Short,
    Long,
}

#[derive(Debug)]
pub struct Schedule {
    rounds: NonZeroU32,
    completed: u32,
}

impl Schedule {
    pub fn new(rounds: NonZeroU32) -> Self {
        Self {
            rounds,
            completed: 0,
        }
    }

    /// Call exactly once per completed focus period.
    pub fn complete_focus(&mut self) -> Break {
        self.completed += 1;
        if self.completed == self.rounds.get() {
            self.completed = 0;
            Break::Long
        } else {
            Break::Short
        }
    }
}
