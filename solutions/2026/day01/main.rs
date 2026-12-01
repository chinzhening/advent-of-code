use std::collections::HashMap;

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).expect("failed to read stdin");

    let (part1, part2) = solve(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}

fn solve(input: &str) -> (u64, u64) {
    // Assume input <= 2000 lines
    let mut ids: Vec<u64> = Vec::with_capacity(2000);
    ids.extend(input.lines().map(|s| s.parse::<u64>().unwrap()));

    // Assume ids all < 1000
    let mut h: HashMap<u64, u32> = HashMap::with_capacity(1000);

    for &id in ids.iter() {
        h.entry(id).and_modify(|e| *e += 1).or_default();
    }

    let mut unique_ids: Vec<u64> = h.keys().copied().collect();

    unique_ids.sort_by_key(|i| std::cmp::Reverse(h[i]));

    let part1 = unique_ids.iter().take(3).product();
    let part2 = unique_ids.iter().rev().take(3).product();

    (part1, part2)
}
