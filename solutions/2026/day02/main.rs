use std::io;

const fn position(c: char) -> i64 {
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

fn part1(input: &str) -> String {
    let mut iter = input.trim().chars();

    let Some(first) = iter.next() else {
        return "0".to_string();
    };

    let mut dist = position(first);

    let mut prev = first;

    for curr in iter {
        let diff = position(curr) - position(prev);

        dist += if diff <= 0 { 6 + diff } else { diff };

        prev = curr;
    }

    dist.to_string()
}

fn part2(_input: &str) -> String {
    "TODO".to_string()
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
