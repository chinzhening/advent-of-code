fn main() {
    let input = std::io::read_to_string(std::io::stdin()).expect("failed to read stdin");

    let (part1, part2) = solve(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}

fn solve(input: &str) -> (u64, u64) {
    let mut ids: Vec<usize> = Vec::with_capacity(2048);
    ids.extend(input.lines().map(|s| s.parse::<usize>().unwrap()));

    let mut h = vec![0u32; 1024];

    for &id in ids.iter() {
        h[id] += 1;
    }

    let mut unique_ids: Vec<(usize, u32)> = h
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(id, &count)| (id, count))
        .collect();

    unique_ids.sort_by_key(|&(_, count)| std::cmp::Reverse(count));

    let part1: u64 = unique_ids[..3].iter().map(|&(id, _)| id as u64).product();
    let part2: u64 = unique_ids[unique_ids.len() - 3..]
        .iter()
        .map(|&(id, _)| id as u64)
        .product();

    (part1, part2)
}
