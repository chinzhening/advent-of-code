#![feature(test)]

extern crate test;

use std::io;

#[derive(Debug)]
enum Op {
    Add,
    Sub,
}

#[derive(Debug)]
enum Condition {
    IfLt(i64),
    IfGt(i64),
    Always,
}

type Function = (i64, Op, Condition);

struct Parser<'a> {
    raw: &'a [u8],
    cursor: usize,
}

impl<'a> Parser<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Parser {
            raw: bytes,
            cursor: 0,
        }
    }

    fn at_end(&self) -> bool {
        self.cursor == self.raw.len()
    }

    fn is_whitespace(&self) -> bool {
        self.raw[self.cursor] == b' ' || self.raw[self.cursor] == b'\n'
    }

    fn peek(&self, offset: usize) -> u8 {
        self.raw[self.cursor + offset]
    }

    fn advance(&mut self, space: usize) {
        self.cursor += space;
    }

    fn parse_cond(&mut self) -> Condition {
        self.advance(7); // 'if acc >'
        let dir = self.peek(0);
        self.advance(2);
        let num = self.parse_num();
        match dir {
            b'>' => Condition::IfGt(num),
            b'<' => Condition::IfLt(num),
            _ => panic!("bad comparison: {dir}"),
        }
    }

    fn parse_ins(&mut self) -> Function {
        self.advance(6); // 'acc = '

        let (val, op) = match self.peek(0) {
            b'a' => {
                self.advance(6);
                let val = self.parse_num();
                (val, Op::Add)
            }
            _ => {
                let val = self.parse_num();
                self.advance(6);
                (val, Op::Sub)
            }
        };

        if self.peek(0) == b'\n' {
            self.advance(1);
            return (val, op, Condition::Always);
        } else {
            self.advance(1);
            let cond = self.parse_cond();
            self.advance(1);
            (val, op, cond)
        }
    }

    fn parse_num(&mut self) -> i64 {
        let is_neg = self.peek(0) == b'-';
        self.advance(is_neg as usize);

        let mut acc: i64 = 0;
        while !self.is_whitespace() {
            acc *= 10;
            acc += (self.peek(0) - b'0') as i64;
            self.advance(1);
        }

        return if is_neg { -acc } else { acc };
    }

    fn parse(&mut self) -> Vec<Function> {
        let mut instructions = vec![];

        while !self.at_end() {
            let ins = self.parse_ins();
            instructions.push(ins);
        }

        instructions
    }
}

struct VM {
    acc: i64,
}

impl VM {
    fn new(init: i64) -> Self {
        VM { acc: init }
    }

    fn add_to(&mut self, val: i64) {
        self.acc = self.acc + val;
    }

    fn sub_from(&mut self, val: i64) {
        self.acc = val - self.acc;
    }

    fn gt(&mut self, val: i64) -> bool {
        self.acc > val
    }

    fn lt(&mut self, val: i64) -> bool {
        self.acc < val
    }

    fn apply(&mut self, f: Function) {
        match f {
            (val, Op::Add, Condition::Always) => self.add_to(val),
            (val, Op::Add, Condition::IfLt(b)) if self.lt(b) => self.add_to(val),
            (val, Op::Add, Condition::IfGt(b)) if self.gt(b) => self.add_to(val),
            (val, Op::Sub, Condition::Always) => self.sub_from(val),
            (val, Op::Sub, Condition::IfLt(b)) if self.lt(b) => self.sub_from(val),
            (val, Op::Sub, Condition::IfGt(b)) if self.gt(b) => self.sub_from(val),
            _ => {}
        }
    }
}

fn preimage(out: &mut Vec<(i64, i64)>, f: &Function) {
    let (val, op, cond) = f;
    let mut next: Vec<(i64, i64)> = Vec::with_capacity(out.len() * 2);

    for &(lo, hi) in out.iter() {
        // inverse affine applied to whole interval
        let (xlo, xhi) = match op {
            Op::Add => (lo - val, hi - val),
            Op::Sub => (val - hi, val - lo),
        };

        // (x-branch interval, identity-branch interval); empty when lo > hi
        let ((a, b), (c, d)) = match cond {
            Condition::Always => ((xlo, xhi), (1, 0)),
            Condition::IfLt(t) => ((xlo, xhi.min(t - 1)), (lo.max(*t), hi)),
            Condition::IfGt(t) => ((xlo.max(t + 1), xhi), (lo, hi.min(*t))),
        };

        if a <= b {
            next.push((a, b));
        }
        if c <= d {
            next.push((c, d));
        }
    }

    // sort and merge overlapping or adjacent intervals
    next.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(next.len());
    for (lo, hi) in next {
        match merged.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    *out = merged;
}

fn parse(bytes: &[u8]) -> Vec<Function> {
    let mut parser = Parser::new(bytes);
    parser.parse()
}

fn part1(bytes: &[u8]) -> i64 {
    let fns = parse(bytes);
    let mut vm = VM::new(2026);
    for f in fns {
        vm.apply(f);
    }

    vm.acc
}

fn part2(bytes: &[u8]) -> usize {
    let fns = parse(bytes);

    let mut out: Vec<(i64, i64)> = vec![(2026, 2026)];

    // pending run of unconditional instructions, as F(x) = s*x + c
    let (mut s, mut c) = (1i64, 0i64);

    for f in fns.iter().rev() {
        match f {
            (v, Op::Add, Condition::Always) => c += s * v,
            (v, Op::Sub, Condition::Always) => {
                c += s * v;
                s = -s;
            }
            _ => {
                if s != 1 || c != 0 {
                    let op = if s == 1 { Op::Add } else { Op::Sub };
                    preimage(&mut out, &(c, op, Condition::Always));
                    s = 1;
                    c = 0;
                }
                preimage(&mut out, f);
            }
        }
    }

    out.iter().map(|&(lo, hi)| (hi - lo + 1) as usize).sum()
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");
    let bytes = input.as_bytes();
    println!("Part 1: {}", part1(&bytes));
    println!("Part 2: {}", part2(&bytes));
}

#[cfg(test)]
mod benches {
    use test::Bencher;

    const INPUT: &str = include_str!("input.txt");
    const BYTES: &[u8] = INPUT.as_bytes();

    #[bench]
    fn parse(b: &mut Bencher) {
        b.iter(|| super::parse(BYTES));
    }

    #[bench]
    fn part1(b: &mut Bencher) {
        b.iter(|| super::part1(BYTES));
    }

    #[bench]
    fn part2(b: &mut Bencher) {
        b.iter(|| super::part2(BYTES));
    }
}
