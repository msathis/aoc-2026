//! Day 01 template. Copy this file (or run `scripts/new_day.sh`) for new days.

pub fn part1(input: &str) -> String {
    let mut count_map: std::collections::HashMap<u64, u32> = std::collections::HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id = line.parse::<u64>().expect("invalid input");
        *count_map.entry(id).or_insert(0) += 1;
    }

    // Sort by count descending; break ties by id descending for determinism.
    let mut entries: Vec<(u64, u32)> = count_map.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    entries
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .reduce(|acc, id| acc * id)
        .expect("no ids found")
        .to_string()
}

pub fn part2(input: &str) -> String {
    let mut count_map: std::collections::HashMap<u64, u32> = std::collections::HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id = line.parse::<u64>().expect("invalid input");
        *count_map.entry(id).or_insert(0) += 1;
    }

    // Sort by count descending; break ties by id descending for determinism.
    let mut entries: Vec<(u64, u32)> = count_map.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));

    entries
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .reduce(|acc, id| acc * id)
        .expect("no ids found")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::read_example;

    #[test]
    fn part1_example() {
        let input = read_example(1);
        assert_eq!(part1(&input), "186276");
    }

    #[test]
    fn part2_example() {
        let input = read_example(1);
        assert_eq!(part2(&input), "193050");
    }
}
