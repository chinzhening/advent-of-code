use std::collections::HashSet;
use std::io;

#[derive(Debug)]
enum Op {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    ToOctal,
    Backspace,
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

fn dfs(
    val: u64,
    ops: &[Op],
    reachable: &mut HashSet<u64>,
    visited: &mut HashSet<(u64, i8)>,
    depth: i8,
) {
    reachable.insert(val);

    if depth == 0 || !visited.insert((val, depth)) {
        return;
    }

    for op in ops {
        let new = execute(op, val);
        dfs(new, ops, reachable, visited, depth - 1);
    }
}

fn part1(_input: &str) -> u64 {
    let ops = parse(_input);
    let mut reachable: HashSet<u64> = HashSet::with_capacity(1000);
    let mut visited: HashSet<(u64, i8)> = HashSet::with_capacity(1000);

    dfs(0, &ops, &mut reachable, &mut visited, 3);

    reachable.iter().map(|&n| n as u64).sum::<u64>()
}

fn dfs2(val: u64, ops: &[Op], reachable: &mut HashSet<u64>, exhausted: &mut HashSet<u64>) -> bool {
    if exhausted.contains(&val) || val > 9999 || !reachable.insert(val) {
        return false;
    }

    let mut is_exhausted = true;
    for op in ops {
        let new = execute(op, val);
        is_exhausted &= dfs2(new, ops, reachable, exhausted);
    }

    if is_exhausted {
        exhausted.insert(val);
    }

    return is_exhausted;
}

fn part2(_input: &str) -> u64 {
    let ops = parse(_input);
    let mut reachable: HashSet<u64> = HashSet::with_capacity(10000);
    let mut exhausted: HashSet<u64> = HashSet::with_capacity(10000);

    dfs2(0, &ops, &mut reachable, &mut exhausted);

    reachable.iter().map(|&n| n as u64).sum::<u64>()
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
