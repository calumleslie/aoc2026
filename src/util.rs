use std::{collections::HashMap, hash::Hash};

pub fn cardinality<T: Hash + Copy + Eq>(values: impl Iterator<Item = T>) -> HashMap<T, u64> {
    let mut result = HashMap::new();
    for value in values {
        result.entry(value).and_modify(|c| *c += 1).or_insert(1);
    }
    result
}

#[cfg(test)]
pub fn all_pairs<T>(values: &Vec<T>) -> impl Iterator<Item = (T, T)>
where
    T: Copy,
{
    (0..(values.len() - 1)).flat_map(move |a| {
        let left = values[a];

        ((a + 1)..values.len()).map(move |b| (left, values[b]))
    })
}

#[cfg(test)]
mod tests {
    use crate::util::all_pairs;

    #[test]
    fn all_pairs_does_what_it_says() {
        let input = vec!['a', 'b', 'c', 'd'];
        let pairs: Vec<_> = all_pairs(&input).collect();

        // This is testing ordering which we don't guarantee but nobody
        // is paying me to do a good job with this.
        assert_eq!(
            pairs,
            vec![
                ('a', 'b'),
                ('a', 'c'),
                ('a', 'd'),
                ('b', 'c'),
                ('b', 'd'),
                ('c', 'd'),
            ]
        );
    }
}
