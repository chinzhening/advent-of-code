use std::io::{self, Read};

#[inline(always)]
fn position(b: u8) -> u8 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unsafe { unreachable_unchecked() },
    }
}

use std::hint::unreachable_unchecked;

// Precompute glue for every possible presence mask.
const fn make_glue() -> [u8; 64] {
    let mut table = [0; 64];
    let order = [0usize, 5, 4, 3, 2, 1];

    let mut mask = 0;

    while mask < 64 {
        let mut prev = 0usize;
        let mut total = 0u8;

        let mut i = 0;
        while i < 6 {
            let curr = order[i];

            if mask & (1 << curr) != 0 {
                total += DIST[prev][curr];
                prev = curr;
            }

            i += 1;
        }

        table[mask] = total;
        mask += 1;
    }

    table
}

const GLUE: [u8; 64] = make_glue();

// Precompute distance between every possible positions.
const fn make_distances() -> [[u8; 6]; 6] {
    let mut table = [[0; 6]; 6];
    let mut i = 0;

    while i < 6 {
        let mut j = 0;
        while j < 6 {
            table[i][j] = ((j + 6 - i - 1) % 6 + 1) as u8;
            j += 1;
        }
        i += 1;
    }

    table
}

const DIST: [[u8; 6]; 6] = make_distances();

#[inline]
fn solve(input: &[u8]) -> (u32, u32) {
    let mut part1 = 0u32;

    let mut iter = input.iter();

    let first = position(*iter.next().expect("Empty input"));
    let mut mask = 1u8 << first;

    let mut prev = first;

    for &b in iter {
        let curr = position(b);

        mask |= 1 << curr;
        part1 += DIST[prev as usize][curr as usize] as u32;

        prev = curr;
    }

    let glue = GLUE[mask as usize];

    let distinct = mask.count_ones() as u32;
    let repeated = input.len() as u32 - distinct;

    let part2 = glue as u32 + repeated * 6;

    (part1, part2)
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();

    let input = input
        .split(|&b| b.is_ascii_whitespace())
        .find(|s| !s.is_empty())
        .expect("Empty input");

    let (part1, part2) = solve(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
