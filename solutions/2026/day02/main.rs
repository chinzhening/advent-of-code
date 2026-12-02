use std::io;

const fn position(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid waypoint"),
    }
}

fn distance(from: usize, to: usize) -> u64 {
    ((to + 6 - from - 1) % 6 + 1) as u64
}

fn solve(input: &str) -> (u64, u64) {
    let mut chars = input.trim().chars();

    let mut counts = [0u64; 6];

    let first = chars.next().expect("Bad input");
    let first_id = position(first);

    counts[first_id] += 1;

    let mut part1 = first_id as u64;
    let mut prev = first_id;

    for c in chars {
        let curr = position(c);

        counts[curr] += 1;

        part1 += distance(prev, curr);

        prev = curr;
    }

    let mut glue = 0;
    let mut prev = position('r');

    for curr in [0, 5, 4, 3, 2, 1] {
        if counts[curr] == 0 {
            continue;
        }
        glue += distance(prev, curr);

        prev = curr;
    }

    let repeated = counts
        .iter()
        .map(|&count| count.saturating_sub(1))
        .sum::<u64>();

    let part2 = glue + repeated * 6;

    (part1, part2)
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");

    let (part1, part2) = solve(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
