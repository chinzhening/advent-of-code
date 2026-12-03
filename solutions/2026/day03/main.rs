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

fn part2(input: &str) -> String {
    let (_, trees) = parse_map(input);
    let iter: Vec<_> = trees.iter().collect();

    let mut squares = HashSet::new();

    for i in 0..iter.len() {
        for j in (i + 1)..iter.len() {
            let &(ai, aj) = iter[i];
            let &(bi, bj) = iter[j];

            let di = bi as isize - ai as isize;
            let dj = bj as isize - aj as isize;

            // Try both perpendicular directions.
            for sign in [-1isize, 1isize] {
                let c = (ai as isize - sign * dj, aj as isize + sign * di);

                let d = (bi as isize - sign * dj, bj as isize + sign * di);

                if c.0 < 0 || c.1 < 0 || d.0 < 0 || d.1 < 0 {
                    continue;
                }

                let c = (c.0 as usize, c.1 as usize);
                let d = (d.0 as usize, d.1 as usize);

                if trees.contains(&c) && trees.contains(&d) {
                    let mut square = [(ai, aj), (bi, bj), c, d];
                    square.sort();
                    squares.insert(square);
                }
            }
        }
    }

    squares.len().to_string()
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
