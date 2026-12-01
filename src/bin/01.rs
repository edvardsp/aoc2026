use std::cmp::Reverse;
use std::collections::HashMap;

advent_of_code::solution!(1);

fn parse(input: &str) -> Vec<(u64, u64)> {
    let mut count = HashMap::new();
    let ids = input.lines().map(|l| l.parse().expect("Invalid ID"));
    for id in ids {
        count.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }
    count.into_iter().collect()
}

fn common(ids: &[(u64, u64)]) -> u64 {
    ids[0..3].iter().map(|(id, _)| *id).product()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut ids = parse(input);
    ids.sort_unstable_by_key(|(_id, n)| Reverse(*n));
    Some(common(&ids))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut ids = parse(input);
    ids.sort_unstable_by_key(|(_id, n)| *n);
    Some(common(&ids))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
