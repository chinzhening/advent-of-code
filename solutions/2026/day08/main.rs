#![feature(test)]

extern crate test;

use std::io;

const PADDING: usize = 100_000_000_000_000;
const LUT_LEN: usize = 2000;
const PAD: usize = 32;
const TABLE_LEN: usize = LUT_LEN + PAD;
const LUT: [u8; TABLE_LEN] = make_lut();
const LUT_OFFSET: usize = 1000;

const fn make_lut() -> [u8; TABLE_LEN] {
    // 0..1000 -> part1 [1000..2000]
    // 1000..2000 -> part2 [1000..2000] (padding adjusted)
    let mut t = [0u8; TABLE_LEN];
    let k = 8;
    let mut i = 0;
    while i < 1000 {
        let mut p1_idx = LUT_OFFSET + i;
        while p1_idx >= k {
            p1_idx = const_evaluate(p1_idx, k);
        }
        t[i] = p1_idx as u8;

        let mut p2_idx = PADDING + LUT_OFFSET + i;
        while p2_idx >= k {
            p2_idx = const_evaluate(p2_idx, k);
        }
        t[1000 + i] = p2_idx as u8;
        i += 1;
    }
    t
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn shuffle_avx2(table: &[u8; 16], idx: &[u8], out: &mut [u8]) {
    use std::arch::x86_64::*;

    unsafe {
        let t = _mm256_broadcastsi128_si256(_mm_loadu_si128(table.as_ptr().cast()));

        for (src, dst) in idx.chunks_exact(32).zip(out.chunks_exact_mut(32)) {
            let i = _mm256_loadu_si256(src.as_ptr().cast());
            _mm256_storeu_si256(dst.as_mut_ptr().cast(), _mm256_shuffle_epi8(t, i));
        }
    }
}

#[inline(always)]
const fn isqrt(n: usize) -> usize {
    if n < 2 {
        return n;
    }
    let mut lo = 0usize;
    let mut hi = n / 2 + 1;

    while lo < hi {
        let mid = lo + (hi - lo) / 2;

        if mid == 0 || mid <= n / mid {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }

    lo - 1
}

#[inline(always)]
const fn const_evaluate(idx: usize, k: usize) -> usize {
    let target = idx - k;

    let r = (isqrt(8 * target + 1) - 1) / 2 + 1;

    let chunk_start = r * (r - 1) / 2;
    let offset = target - chunk_start;

    2 * r - 2 - offset
}

#[derive(Debug)]
struct Params<'a> {
    seed: &'a [u8],
    start: usize,
    length: usize,
}

fn parse(input: &str) -> Params<'_> {
    let mut fields = input
        .lines()
        .map(|l| l.rsplit_once(' ').expect("bad input").1);
    let mut next = || fields.next().expect("bad input");
    let num = |s: &str| s.bytes().fold(0, |n, b| n * 10 + (b - b'0') as usize);

    Params {
        seed: next().as_bytes(),
        start: num(next()),
        length: num(next()),
    }
}

fn shuffle(table: &[u8; 16], idx: &[u8], out: &mut [u8]) {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 support was just checked
        return unsafe { shuffle_avx2(table, idx, out) };
    }

    for (o, &i) in out.iter_mut().zip(idx) {
        *o = table[(i & 15) as usize];
    }
}

fn solve(params: Params, lut_offset: usize) -> String {
    let begin = lut_offset + params.start - 1001;
    let rounded = params.length.next_multiple_of(PAD);

    let mut table = [0u8; 16];
    table[..params.seed.len()].copy_from_slice(params.seed);

    let mut out = vec![0u8; rounded];
    shuffle(&table, &LUT[begin..begin + rounded], &mut out);
    out.truncate(params.length);

    String::from_utf8(out).unwrap()
}

fn part1(input: &str) -> String {
    solve(parse(input), 0)
}

fn part2(input: &str) -> String {
    solve(parse(input), LUT_OFFSET)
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
