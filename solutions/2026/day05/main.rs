#![allow(long_running_const_eval)]
#![feature(test)]

extern crate test;

use std::io;

const LIMIT: u32 = 10000;
const N: usize = LIMIT as usize;

type SET = [bool; N];
type Flat = [u16; N];

// look up table

const fn build_flat(t: &mut Flat, a: usize, b: usize) {
    let mut n = 0;
    while n < N {
        let d = n % 10;
        let d = if d == a { b } else { d };
        // reuse the already translated leading digits
        let head = if n < 10 { 0 } else { t[n / 10] as usize };
        t[n] = (head * 10 + d) as u16;
        n += 1;
    }
}

static FLAT: [[Flat; 10]; 10] = {
    let mut lut = [[[0; N]; 10]; 10];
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

static OCTAL_LUT: [u16; N] = {
    let mut lut = [0u16; N];
    let mut n = 1;
    while n < N {
        lut[n] = lut[n / 8] * 10 + (n % 8) as u16;
        n += 1;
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
fn to_octal(n: u32) -> u32 {
    OCTAL_LUT[n as usize] as u32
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

struct Search {
    seen: SET,
    queue: [u32; N + 1], // spare slot for the unconditional write
    end: usize,
    total: u32,
}

impl Search {
    #[inline(always)]
    fn expand(&mut self, start: usize, stop: usize, f: impl Fn(u32) -> u32) {
        let mut end = self.end;
        let mut total = self.total;
        for i in start..stop {
            let v = f(self.queue[i]);
            if v < LIMIT {
                let new = !self.seen[v as usize];
                self.seen[v as usize] = true;
                self.queue[end] = v;
                end += new as usize;
                total += v * new as u32;
            }
        }
        self.end = end;
        self.total = total;
    }
}

fn solve(input: &str, max_iter: Option<u32>) -> u64 {
    let ops = parse(input);
    let mut s = Search {
        seen: [false; N],
        queue: [0; N + 1],
        end: 1,
        total: 0,
    };
    s.seen[0] = true;
    let (mut start, mut steps) = (0, 0);

    while start < s.end && s.end < N && max_iter != Some(steps) {
        let stop = s.end;
        for op in &ops {
            match *op {
                Op::Append(k) => s.expand(start, stop, |v| v * 10 + k),
                Op::Multiply(k) => s.expand(start, stop, |v| v * k),
                Op::Divide(2) => s.expand(start, stop, |v| v >> 1),
                Op::Divide(k) => s.expand(start, stop, |v| v / k),
                Op::Replace(t) => s.expand(start, stop, |v| t[v as usize] as u32),
                Op::ToOctal => s.expand(start, stop, to_octal),
                Op::Backspace => s.expand(start, stop, |v| v / 10),
            }
        }
        start = stop;
        steps += 1;
    }
    s.total as u64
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
