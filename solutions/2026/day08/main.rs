#![feature(test)]

extern crate test;

use std::io;

const PADDING: usize = 100_000_000_000_000;

#[derive(Debug)]
struct Params<'a> {
    seed: &'a[u8],
    start: usize,
    length: usize,
}

#[inline(always)]
fn evaluate(idx: usize, k: usize) -> usize {
  // e.g. if idx = 12, k = 8
  
  let target = idx - k; // target = 4

  let mut r = 1;
  let mut chunk_start = 0;
  
  while chunk_start + r <= target {
    chunk_start += r;
    r += 1;
  }
  // r = 1, chunk_start = 0 -> 1 <= 4
  // r = 2, chunk_start = 1 -> 3 <= 4
  // r = 3, chunk_start = 3 -> 6 <= 4 [done]

  let offset = target - chunk_start;
  // offset = 4 - 3 = 1

  //  r is the chunk idx, which identifies the range its copied from

  2 * r - 2 - offset
  // r even so this is evaluated
  // 2 * 3 - 2 - 1 = 3
}

fn parse(_input: &str) -> Params {
  let mut fields = _input.trim().lines().map(|l| l.split(' ').last().unwrap());
  if let Some(seed) = fields.next() && let Some(start) = fields.next() && let Some(length) = fields.next() {
    Params {
      seed: seed.as_bytes(),
      start: start.parse::<usize>().unwrap(),
      length: length.parse::<usize>().unwrap(),
    }
  } else {
    panic!("bad input")
  }
}

fn part1(_input: &str) -> String {
  let params = parse(_input);
  let k = params.seed.len();

  let required = params.start + params.length - k;
  let n = (((8 * required + 1) as f64).sqrt() as usize - 1) / 2;
  let buffer_len = k + n * (n + 1) / 2;

  let mut buffer: Vec<u8> = vec![0; buffer_len];
  buffer[0..k].copy_from_slice(params.seed);
  
  let mut left = 0;
  let mut right = k;
  let mut step = 1;

  while right < buffer_len {
    buffer.copy_within(left..left + step, right);
    buffer[right..right + step].reverse();
    right += step;
    step += 1;
    left += 1;
  }

  let start = params.start - 1;
  let end = start + params.length;
  String::from_utf8(buffer[start..end].to_vec()).unwrap()
}

fn part2(_input: &str) -> String {
    let params = parse(_input);
    let k = params.seed.len();

    let mut buffer = vec![0u8; params.length];

    let start_idx = params.start + PADDING - 1;
    for i in 0..params.length {
      let mut idx = start_idx + i;
      while idx >= k {
        idx = evaluate(idx, k);
      }

      buffer[i] = params.seed[idx];
    } 
    String::from_utf8(buffer).unwrap()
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
