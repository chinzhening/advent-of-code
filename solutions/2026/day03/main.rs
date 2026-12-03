use std::collections::{HashMap, HashSet};
use std::io;

fn parse_map(input: &str) -> (HashMap<usize, Vec<(usize, usize)>>, HashSet<(usize, usize)>) {
    let mut diagonals: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();

    let mut trees: HashSet<(usize, usize)> = HashSet::new();

    input.lines().enumerate().for_each(|(i, line)| {
        line.chars().enumerate().for_each(|(j, c)| {
            if c == '#' {
                trees.insert((i, j));
                let diag_id = i + j;
                diagonals.entry(diag_id).or_default().push((i, j));
            }
        })
    });

    (diagonals, trees)
}

fn part1(_input: &str) -> String {
    let (diagonals, trees) = parse_map(_input);

    let mut count = 0;

    for (_, diag_v) in diagonals {
        for a in 0..diag_v.len() {
            for b in (a + 1)..diag_v.len() {
                let (ai, aj) = diag_v[a];
                let (bi, bj) = diag_v[b];

                if trees.contains(&(ai, bj)) && trees.contains(&(bi, aj)) {
                    count += 1;
                }
            }
        }
    }

    return count.to_string();
}

fn part2(_input: &str) -> String {
    "TODO".to_string()
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
