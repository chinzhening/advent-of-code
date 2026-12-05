#![allow(long_running_const_eval)]
#![feature(test)]

extern crate test;

use std::io;

const LIMIT: u32 = 10000;

type SET = [bool; LIMIT as usize];
type Flat = [u16; LIMIT as usize];

// look up table

const fn build_flat(t: &mut Flat, a: usize, b: usize) {
    let mut n = 0;
    while n < LIMIT as usize {
        let d = n % 10;
        let d = if d == a { b } else { d };
        // reuse the already translated leading digits
        let head = if n < 10 { 0 } else { t[n / 10] as usize };
        t[n] = (head * 10 + d) as u16;
        n += 1;
    }
}

static FLAT: [[Flat; 10]; 10] = {
    let mut lut = [[[0; LIMIT as usize]; 10]; 10];
    let mut a = 0;
    while a < 10 {
        let mut b = 0;
        while b < 10 {
            build_flat(&mut lut[a][b], a, b);
            b += 1;
        }
        a += 1;
    }
    lut
};

// operations

#[derive(Debug)]
enum Op {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(&'static Flat),
    ToOctal,
    Backspace,
}

#[inline]
fn execute(op: &Op, value: u32) -> u32 {
    match op {
        Op::Append(n) => value * 10 + *n,
        Op::Multiply(n) => value * *n,
        Op::Divide(n) => value / *n,
        Op::Replace(t) => t[value as usize] as u32,
        Op::Backspace => value / 10,
        Op::ToOctal => to_octal(value),
    }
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
                        Op::Replace(&FLAT[parse_digit(from) as usize][parse_digit(to) as usize])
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
