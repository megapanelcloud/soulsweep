//! Which places hold more of a kind than allowed.

use std::collections::BTreeMap;

/// A chunk: 16 x 16 blocks.
pub type Chunk = (i32, i32);

pub fn chunk_of(x: f64, z: f64) -> Chunk {
    let chunk = |v: f64| (v / 16.0).floor() as i32;
    (chunk(x), chunk(z))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crowd<K, I> {
    pub kind: K,
    pub chunk: Chunk,
    /// All of the kind in the chunk, in the order they were seen.
    pub members: Vec<I>,
    /// How many of them are too many.
    pub excess: usize,
}

/// The chunks with more of a kind than `limit` allows (0: no limit).
pub fn crowds<K: Ord + Copy, I>(
    seen: impl IntoIterator<Item = (I, K, Chunk)>,
    limit: impl Fn(K) -> usize,
) -> Vec<Crowd<K, I>> {
    let mut groups: BTreeMap<(Chunk, K), Vec<I>> = BTreeMap::new();
    for (id, kind, chunk) in seen {
        if limit(kind) > 0 {
            groups.entry((chunk, kind)).or_default().push(id);
        }
    }
    groups
        .into_iter()
        .filter_map(|((chunk, kind), members)| {
            let excess = members.len().saturating_sub(limit(kind));
            (excess > 0).then_some(Crowd {
                kind,
                chunk,
                members,
                excess,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_round_towards_the_lower_side() {
        assert_eq!(chunk_of(0.0, 15.9), (0, 0));
        assert_eq!(chunk_of(-0.1, 16.0), (-1, 1));
    }

    #[test]
    fn only_crowded_chunks_of_limited_kinds_come_back() {
        let seen = [
            (1, "cow", (0, 0)),
            (2, "cow", (0, 0)),
            (3, "cow", (0, 0)),
            (4, "cow", (1, 0)),
            (5, "pig", (0, 0)),
            (6, "pig", (0, 0)),
            (7, "bat", (0, 0)),
            (8, "bat", (0, 0)),
        ];
        let found = crowds(seen, |kind| match kind {
            "cow" => 1,
            "pig" => 2,
            _ => 0,
        });
        assert_eq!(
            found,
            [Crowd {
                kind: "cow",
                chunk: (0, 0),
                members: vec![1, 2, 3],
                excess: 2
            }]
        );
    }
}
