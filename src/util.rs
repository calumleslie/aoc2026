use std::{collections::HashMap, hash::Hash};

pub fn cardinality<T: Hash + Copy + Eq>(values: impl Iterator<Item = T>) -> HashMap<T, u64> {
    let mut result = HashMap::new();
    for value in values {
        result.entry(value).and_modify(|c| *c += 1).or_insert(1);
    }
    result
}

pub fn permutations_with_replacement<T>(values: &Vec<T>, len: usize) -> impl Iterator<Item = Vec<T>>
where
    T: Copy,
{
    Permutations::new(values, len)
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

struct Permutations<'a, T> {
    values: &'a Vec<T>,
    seq_len: usize,
    i: usize,
    possible: usize,
}

impl<'a, T> Permutations<'a, T>
where
    T: Copy,
{
    fn new(values: &'a Vec<T>, seq_len: usize) -> Self {
        Permutations {
            values,
            seq_len,
            i: 0,
            possible: values.len().pow(seq_len as u32),
        }
    }
    /// Figures out the Nth permutation. We effectively
    /// treat seq_idx as a radix-N number where N is the
    /// number of values so finding the index that meets
    /// this. So for example with 3 values the length 2
    /// permutations are (note big-endian):
    ///
    /// ```txt
    /// 0: [0,0]
    /// 1: [1,0]
    /// 2: [2,0]
    /// 3: [0,1]
    /// 4: [1,1]
    /// 5: [2,1]
    /// 6: [0,2]
    /// 7: [1,2]
    /// 8: [2,2]
    /// ```
    ///
    /// The value at index i is always the sequence index
    /// over len^i, remainder i.
    fn make_seq(&self) -> Vec<T> {
        let val_count = self.values.len();
        (0..self.seq_len as u32)
            .map(|j| {
                let val_idx = (self.i / val_count.pow(j)) % val_count;
                self.values[val_idx]
            })
            .collect()
    }
}

impl<'a, T> Iterator for Permutations<'a, T>
where
    T: Copy,
{
    // In theory we could return a slice here if we owned this
    // Vec but seems unnecessary to me. Also it'd mean you needed
    // to be careful about modifying it in-place while it's in use,
    // which I'm sure is easy in Rust but this is AoC and I cannot
    // be bothered working it out
    type Item = Vec<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.i == self.possible {
            return None;
        }
        let result = self.make_seq();
        self.i += 1;
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use crate::util::{all_pairs, permutations_with_replacement};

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

    #[test]
    fn permutations_with_replacement_does_what_it_says() {
        let input = vec!['a', 'b', 'c'];

        let result: Vec<Vec<char>> = permutations_with_replacement(&input, 2).collect();

        for value in [
            vec!['a', 'a'],
            vec!['a', 'b'],
            vec!['a', 'c'],
            vec!['b', 'a'],
            vec!['b', 'b'],
            vec!['b', 'c'],
            vec!['c', 'a'],
            vec!['c', 'b'],
            vec!['c', 'c'],
        ] {
            assert!(result.contains(&value));
        }
    }
}
