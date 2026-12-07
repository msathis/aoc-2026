//! Day 02 template. Copy this file (or run `scripts/new_day.sh`) for new days.
//!

use std::collections::HashMap;
use std::sync::LazyLock;

const DISTANCE_TABLE: &[((char, char), u32)] = &[
    (('R', 'R'), 6), (('O', 'O'), 6), (('Y', 'Y'), 6), (('G', 'G'), 6), (('B', 'B'), 6), (('V', 'V'), 6),
    (('R', 'O'), 1), (('O', 'Y'), 1), (('Y', 'G'), 1), (('G', 'B'), 1), (('B', 'V'), 1), (('V', 'R'), 1),
    (('R', 'Y'), 2), (('O', 'G'), 2), (('Y', 'B'), 2), (('G', 'V'), 2), (('B', 'R'), 2), (('V', 'O'), 2),
    (('R', 'G'), 3), (('O', 'B'), 3), (('Y', 'V'), 3), (('G', 'R'), 3), (('B', 'O'), 3), (('V', 'Y'), 3),
    (('R', 'B'), 4), (('O', 'V'), 4), (('Y', 'R'), 4), (('G', 'O'), 4), (('B', 'Y'), 4), (('V', 'G'), 4),
    (('R', 'V'), 5), (('O', 'R'), 5), (('Y', 'O'), 5), (('G', 'Y'), 5), (('B', 'G'), 5), (('V', 'B'), 5),
];

/// Lookup map built once from `DISTANCE_TABLE`: (from, to) -> distance.
static DISTANCE: LazyLock<HashMap<(char, char), u32>> =
    LazyLock::new(|| DISTANCE_TABLE.iter().copied().collect());

pub fn part1(input: &str) -> String {
    let chars = input.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect::<Vec<_>>();
    get_total_distance(chars).to_string()
}

fn get_total_distance(chars: Vec<char>) -> u32 {
    let mut total_distance = 0;
    let mut prev = 'R'; // Starting point is Red
    for c in chars {
        let next = c.to_ascii_uppercase();
        match DISTANCE.get(&(prev, next)) {
            Some(distance) => total_distance += distance,
            None => panic!("Invalid pair: {} {}", prev, next),
        }
        prev = next;
    }

    return total_distance
}

pub fn part2(input: &str) -> String {
    let mut chars = input.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect::<Vec<char>>();

    let prev_char = 'R';

    for i in 0..chars.len() {

        let mut max_dist_i = i;

        for j in i + 1..chars.len() {
           if DISTANCE.get(&(prev_char, chars[j])).unwrap() > DISTANCE.get(&(prev_char, chars[max_dist_i])).unwrap() {
               max_dist_i = j
           }
        }

        let temp = chars[i];
        chars[i] = chars[max_dist_i];
        chars[max_dist_i] = temp;
    }

    get_total_distance(chars).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::read_example;

    #[test]
    fn part1_example() {
        let input = read_example(2);
        assert_eq!(part1(&input), "30");
    }

    #[test]
    fn part2_example() {
        let input = read_example(2);
        assert_eq!(part2(&input), "33");
    }
}
