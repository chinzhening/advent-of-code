#![feature(test)]

extern crate test;

use std::io;

const LIMIT: u32 = 10000;

type SET = [bool; LIMIT as usize];

// operations

#[derive(Debug)]
enum Op {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    ToOctal,
    Backspace,
}

#[inline]
fn execute(op: &Op, value: u32) -> u32 {
    match op {
        Op::Append(n) => value * 10 + *n,
        Op::Multiply(n) => value * *n,
        Op::Divide(n) => value / *n,
        Op::Replace(from, to) => replace(value, *from, *to),
        Op::Backspace => value / 10,
        Op::ToOctal => to_octal(value),
    }
}

fn replace(mut n: u32, from: u32, to: u32) -> u32 {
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

fn to_octal(mut dec: u32) -> u32 {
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

fn parse_digit(c: char) -> u32 {
    c.to_digit(10).expect("Expected digit")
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

#[inline]
fn solve(_input: &str, max_iter: Option<u32>) -> u64 {
    let ops = parse(_input);
    let mut total = 0;
    let mut reachable: SET = [false; LIMIT as usize];

    let mut queue = Vec::with_capacity(LIMIT as usize);
    let mut next = Vec::with_capacity(LIMIT as usize);

    queue.push(0);
    reachable[0] = true;

    let mut steps = 1;
    let m = if let Some(k) = max_iter { k } else { 0 };

    loop {
        for op in &ops {
            next.extend(queue.iter().map(|&n| execute(op, n)).filter(|&n: &u32| {
                if n < LIMIT && !reachable[n as usize] {
                    reachable[n as usize] = true;
                    total += n;
                    true
                } else {
                    false
                }
            }));
        }

        if next.is_empty() || steps == m {
            return total as u64;
        }

        queue.clear();
        (next, queue) = (queue, next);
        steps += 1;
    }
}

fn part1(_input: &str) -> u64 {
    solve(_input, Some(3))
}

fn part2(_input: &str) -> u64 {
    solve(_input, None)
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
