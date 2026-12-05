#![feature(test)]

extern crate test;

use std::io;

const MAX_REACHABLE: usize = 10_000;

type BitSet = [bool; MAX_REACHABLE];

#[inline]
fn contains(bits: &BitSet, index: usize) -> bool {
    bits[index]
}

#[inline]
fn insert(bits: &mut BitSet, index: usize) -> bool {
    let old = bits[index];
    bits[index] = true;
    return !old;
}

// operations

#[derive(Debug)]
enum Op {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    ToOctal,
    Backspace,
}

fn execute(op: &Op, value: u64) -> u64 {
    match op {
        Op::Append(n) => value * 10 + *n,
        Op::Multiply(n) => value * *n,
        Op::Divide(n) => value / *n,
        Op::Replace(from, to) => replace(value, *from, *to),
        Op::Backspace => value / 10,
        Op::ToOctal => to_octal(value),
    }
}

fn replace(mut n: u64, from: u64, to: u64) -> u64 {
    if n == 0 && from == 0 {
        return to;
    }
    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        let digit = n % 10;

        result += (if digit == from { to } else { digit }) * place;

        n /= 10;
        place *= 10;
    }

    result
}

fn to_octal(mut dec: u64) -> u64 {
    let mut result = 0;
    let mut place = 1;

    while dec > 0 {
        result += (dec % 8) * place;
        dec /= 8;
        place *= 10;
    }

    result
}

// parser

fn parse_digit(c: char) -> u64 {
    c.to_digit(10).expect("Expected digit") as u64
}

fn parse(_input: &str) -> Vec<Op> {
    _input
        .trim()
        .split_ascii_whitespace()
        .map(|s| {
            let k = s.trim_matches(|c| c == ']' || c == '[');
            let mut chars = k.chars();
            match k {
                "oct" => Op::ToOctal,
                "bksp" => Op::Backspace,
                _ => match (chars.next(), chars.next()) {
                    (Some('*'), Some(c)) => Op::Multiply(parse_digit(c)),
                    (Some('/'), Some(c)) => Op::Divide(parse_digit(c)),
                    (Some(c), None) => Op::Append(parse_digit(c)),
                    (Some(from), Some('-')) if let Some(to) = chars.nth(1) => {
                        Op::Replace(parse_digit(from), parse_digit(to))
                    }
                    _ => panic!("Unknown Operation"),
                },
            }
        })
        .collect()
}

fn dfs(val: u64, ops: &[Op], reachable: &mut BitSet, depth: i8) {
    insert(reachable, val as usize);

    if depth == 0 {
        return;
    }

    for op in ops {
        let new = execute(op, val);
        dfs(new, ops, reachable, depth - 1);
    }
}

fn part1(_input: &str) -> usize {
    let ops = parse(_input);
    let mut reachable: BitSet = [false; MAX_REACHABLE];

    dfs(0, &ops, &mut reachable, 3);

    (0..MAX_REACHABLE)
        .filter(|&n| contains(&reachable, n))
        .sum::<usize>()
}

fn dfs2(val: u64, ops: &[Op], reachable: &mut BitSet, exhausted: &mut BitSet) -> bool {
    if val > 9999 || contains(exhausted, val as usize) || !insert(reachable, val as usize) {
        return false;
    }

    let mut is_exhausted = true;
    for op in ops {
        let new = execute(op, val);
        is_exhausted &= dfs2(new, ops, reachable, exhausted);
    }

    if is_exhausted {
        insert(exhausted, val as usize);
    }

    return is_exhausted;
}

fn part2(_input: &str) -> usize {
    let ops = parse(_input);
    let mut reachable: BitSet = [false; MAX_REACHABLE];
    let mut exhausted: BitSet = [false; MAX_REACHABLE];

    dfs2(0, &ops, &mut reachable, &mut exhausted);

    (0..MAX_REACHABLE)
        .filter(|&n| contains(&reachable, n))
        .sum::<usize>()
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod benches {
    use test::Bencher;

    const INPUT: &str = include_str!("input.txt");

    #[bench]
    fn parse(b: &mut Bencher) {
        b.iter(|| super::parse(INPUT));
    }

    #[bench]
    fn part1(b: &mut Bencher) {
        b.iter(|| super::part1(INPUT));
    }

    #[bench]
    fn part2(b: &mut Bencher) {
        b.iter(|| super::part2(INPUT));
    }
}
