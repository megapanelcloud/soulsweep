//! The countdown to a world's next sweep or check, one step a second.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Due {
    Nothing,
    /// This many seconds are left and players are to be told.
    Warning(u64),
    Now,
}

#[derive(Clone, Copy, Debug)]
pub struct Countdown {
    remaining: u64,
}

impl Countdown {
    pub fn new(interval: u64) -> Countdown {
        Countdown {
            remaining: interval,
        }
    }

    pub fn remaining(&self) -> u64 {
        self.remaining
    }

    pub fn restart(&mut self, interval: u64) {
        self.remaining = interval;
    }

    /// One second passes. A shorter interval than what is left applies at once.
    pub fn tick(&mut self, interval: u64, warnings: &[u64]) -> Due {
        self.remaining = self.remaining.min(interval).saturating_sub(1);
        if self.remaining == 0 {
            self.remaining = interval;
            Due::Now
        } else if warnings.contains(&self.remaining) {
            Due::Warning(self.remaining)
        } else {
            Due::Nothing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warns_then_sweeps_and_starts_over() {
        let mut timer = Countdown::new(4);
        let due: Vec<Due> = (0..5).map(|_| timer.tick(4, &[2, 1])).collect();
        assert_eq!(
            due,
            [
                Due::Nothing,
                Due::Warning(2),
                Due::Warning(1),
                Due::Now,
                Due::Nothing
            ]
        );
        assert_eq!(timer.remaining(), 3);
    }

    #[test]
    fn a_shorter_interval_applies_at_once() {
        let mut timer = Countdown::new(600);
        assert_eq!(timer.tick(10, &[]), Due::Nothing);
        assert_eq!(timer.remaining(), 9);
    }
}
