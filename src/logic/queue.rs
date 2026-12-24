//! Work spread over ticks: each step looks at a few entities.

use std::collections::VecDeque;

/// Entities of which up to `quota` are to be removed. Those that must stay do not count, so a
/// group is looked through until enough are gone or it ends.
pub struct Group<K, I> {
    pub kind: K,
    pub members: Vec<I>,
    pub quota: usize,
}

pub struct Queue<K, I>(VecDeque<Group<K, I>>);

impl<K: Copy, I> Queue<K, I> {
    pub fn new(groups: impl IntoIterator<Item = Group<K, I>>) -> Queue<K, I> {
        Queue(groups.into_iter().collect())
    }

    /// Looks at up to `budget` entities; `remove` says whether it removed one. Answers whether
    /// work is left.
    pub fn step(&mut self, budget: usize, mut remove: impl FnMut(K, I) -> bool) -> bool {
        let mut left = budget;
        while left > 0 {
            let Some(group) = self.0.front_mut() else {
                break;
            };
            let next = if group.quota == 0 {
                None
            } else {
                group.members.pop()
            };
            match next {
                Some(id) => {
                    left -= 1;
                    if remove(group.kind, id) {
                        group.quota -= 1;
                    }
                }
                None => {
                    self.0.pop_front();
                }
            }
        }
        self.0.iter().any(|g| g.quota > 0 && !g.members.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(members: &[u32], quota: usize) -> Group<(), u32> {
        Group {
            kind: (),
            members: members.to_vec(),
            quota,
        }
    }

    #[test]
    fn a_step_keeps_to_its_budget() {
        let mut queue = Queue::new([group(&[5, 4, 3, 2, 1], usize::MAX)]);
        let mut seen = Vec::new();
        assert!(queue.step(2, |(), id| {
            seen.push(id);
            true
        }));
        assert_eq!(seen, [1, 2]);
        assert!(!queue.step(10, |(), id| {
            seen.push(id);
            true
        }));
        assert_eq!(seen, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn what_stays_does_not_fill_the_quota() {
        let mut queue = Queue::new([group(&[1, 2, 3, 4, 5], 2), group(&[7, 6], 1)]);
        let mut removed = Vec::new();
        assert!(!queue.step(100, |(), id| {
            let goes = id != 4;
            if goes {
                removed.push(id);
            }
            goes
        }));
        assert_eq!(removed, [5, 3, 6]);
    }
}
