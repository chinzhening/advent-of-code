use std::collections::HashSet;
use std::io;

fn parse_map(input: &str) -> HashSet<(usize, usize)> {
    let mut trees: HashSet<(usize, usize)> = HashSet::new();

    input.lines().enumerate().for_each(|(i, line)| {
        line.chars().enumerate().for_each(|(j, c)| {
            if c == '#' {
                trees.insert((i, j));
            }
        })
    });

    trees
}

fn solve(input: &str) -> (i32, i32) {
    let trees = parse_map(input);

    let iter: Vec<_> = trees.iter().collect();

    let mut part1 = 0;
    let mut part2 = 0;

    for i in 0..iter.len() {
        for j in (i + 1)..iter.len() {
            let &(ai, aj) = iter[i];
            let &(bi, bj) = iter[j];

            let ki = bi as isize + ai as isize;
            let kj = bj as isize + aj as isize;

            if (kj + ki).rem_euclid(2) == 1 {
                continue;
            }

            let p = (kj - ki) / 2;
            let q = (kj + ki) / 2;

            let c = (q - aj as isize, ai as isize + p);

            let d = (q - bj as isize, bi as isize + p);

            if c.0 < 0 || c.1 < 0 || d.0 < 0 || d.1 < 0 {
                continue;
            }

            let c = (c.0 as usize, c.1 as usize);
            let d = (d.0 as usize, d.1 as usize);

            if trees.contains(&c) && trees.contains(&d) {
                part2 += 1;
                if ai == c.0 || aj == c.1 {
                    part1 += 1;
                }
            }
        }
    }

    (part1 / 2, part2 / 2)
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");

    use std::hint::black_box;
    use std::time::Instant;

    let iterations = 1_000;

    let start = Instant::now();

    for _ in 0..iterations {
        black_box(solve(&input));
    }

    let elapsed = start.elapsed();

    println!("Avg solve: {:?}", elapsed / iterations);

    let (part1, part2) = solve(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
