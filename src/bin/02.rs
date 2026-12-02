use std::cmp::Ordering;
use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(2);

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn jump_table<const N: usize>(_waypoints: &[char; N]) -> [[usize; N]; N] {
    let mut jumps = [[0; N]; N];
    for current in 0..N {
        for next in 0..N {
            let jump = match current.cmp(&next) {
                Ordering::Equal => N,
                Ordering::Greater => N - current + next,
                Ordering::Less => next - current,
            };
            jumps[current][next] = jump;
        }
    }
    jumps
}

fn index_table(waypoints: &[char]) -> HashMap<char, usize> {
    waypoints
        .iter()
        .enumerate()
        .map(|(i, ch)| (*ch, i))
        .collect()
}

fn program(input: &str) -> usize {
    let it = index_table(&WAYPOINTS);
    let jt = jump_table(&WAYPOINTS);

    std::iter::once(WAYPOINTS[0])
        .chain(input.chars())
        .tuple_windows()
        .map(|(current, next)| jt[it[&current]][it[&next]])
        .sum()
}

fn rearrange(input: &str) -> String {
    let mut waypoints: Vec<_> = WAYPOINTS.into_iter().rev().collect();
    let last = waypoints.len() - 1;
    waypoints.rotate_left(last);

    let it = index_table(&waypoints);

    let mut output: Vec<_> = input.chars().collect();
    output.sort_unstable_by_key(|ch| it[ch]);
    output.into_iter().collect()
}

pub fn part_one(input: &str) -> Option<usize> {
    Some(program(input))
}

pub fn part_two(input: &str) -> Option<usize> {
    Some(program(&rearrange(input)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(32));
    }
}
