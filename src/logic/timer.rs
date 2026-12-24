//! The countdown to a world's next sweep or check, one step a second.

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

    /// One second passes; `true` when it is time. A shorter interval than what is left applies
    /// at once.
    pub fn tick(&mut self, interval: u64) -> bool {
        self.remaining = self.remaining.min(interval).saturating_sub(1);
        let due = self.remaining == 0;
        if due {
            self.remaining = interval;
        }
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_due_and_starts_over() {
        let mut timer = Countdown::new(3);
        let due: Vec<bool> = (0..4).map(|_| timer.tick(3)).collect();
        assert_eq!(due, [false, false, true, false]);
        assert_eq!(timer.remaining(), 2);
    }

    #[test]
    fn a_shorter_interval_applies_at_once() {
        let mut timer = Countdown::new(600);
        assert!(!timer.tick(10));
        assert_eq!(timer.remaining(), 9);
    }
}
