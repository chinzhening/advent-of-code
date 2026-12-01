use std::collections::HashMap;

pub fn solve() {
  let input = include_str!("../inputs/day01.txt");

  println!("Part 1: {}", part1(input));
  println!("Part 2: {}", part2(input));
}

fn parse_ids(input: &str) -> Vec<u64> {
  input.lines().map(|s| s.parse().unwrap()).collect()
}

fn part1(input: &str) -> u64 {
  let ids = parse_ids(input);

  let mut h: HashMap<u64, u32> = HashMap::new();

  for &id in ids.iter() {
    h.entry(id).and_modify(|e| *e += 1).or_default();
  }

  let mut unique_ids: Vec<u64> = h.keys().copied().collect();

  unique_ids.sort_by_key(|i| std::cmp::Reverse(h[i]));

  unique_ids.iter().take(3).product()
}

fn part2(input: &str) -> u64 {
  let ids = parse_ids(input);

  let mut h: HashMap<u64, u32> = HashMap::new();

  for &id in ids.iter() {
    h.entry(id).and_modify(|e| *e += 1).or_default();
  }

  let mut unique_ids: Vec<u64> = h.keys().copied().collect();

  unique_ids.sort_by_key(|i| h[i]);

  unique_ids.iter().take(3).product()
}
