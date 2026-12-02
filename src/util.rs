use std::{collections::HashMap, hash::Hash};

pub fn cardinality<T: Hash + Copy + Eq>(values: impl Iterator<Item = T>) -> HashMap<T, u64> {
    let mut result = HashMap::new();
    for value in values {
        result.entry(value).and_modify(|c| *c += 1).or_insert(1);
    }
    result
}
