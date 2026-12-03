use std::io;

const STRIDE: usize = 512;
const WIDTH: usize = 141;
const PAD: usize = 141;
const BITSET_SIZE: usize = STRIDE * 256 / 64;
const MAX_GROUP_SIZE: usize = 1024;

// Store transformed coordinates in a Struct of Arrays (SoA).
// Each Group contains trees of the same parity.
#[derive(Default)]
struct Group {
    u: Vec<i32>,
    v: Vec<i32>,
    k: Vec<u32>,
}

#[inline(always)]
fn bit(bits: &[u64; BITSET_SIZE], key: usize) -> u64 {
    (bits[(key >> 6) & (BITSET_SIZE - 1)] >> (key & 63)) & 1
}

fn parse_scalar(input: &str) -> ([Group; 2], [u64; BITSET_SIZE]) {
    let mut groups = [Group::default(), Group::default()];
    let mut bits = [0u64; BITSET_SIZE];

    for (i, line) in input.lines().enumerate() {
        let row_offset = i * STRIDE + PAD;

        for (j, c) in line.bytes().enumerate() {
            if c == b'#' {
                let k = row_offset + j;
                bits[k >> 6] |= 1u64 << (k & 63);
            }
        }
    }

    // Walk anti-diagonals; this sorts each group by u.
    for u in 0..2 * WIDTH - 1 {
        let g = &mut groups[u & 1];
        for i in u.saturating_sub(WIDTH - 1)..=u.min(WIDTH - 1) {
            let j = u - i;
            let k = i * STRIDE + j + PAD;
            if bit(&bits, k) != 0 {
                g.u.push(u as i32);
                g.v.push(j as i32 - i as i32);
                g.k.push(k as u32);
            }
        }
    }

    (groups, bits)
}

fn count_scalar(g: &Group, bits: &[u64; BITSET_SIZE], start: usize, step: usize) -> (u32, u32) {
    let n = g.k.len();
    let (u, v, k) = (&g.u[..n], &g.v[..n], &g.k[..n]);
    let (mut part1, mut part2) = (0, 0);
    let mut first = 0;

    for a in (start..n).step_by(step) {
        let (au, av, ak) = (u[a], v[a], k[a] as i32);

        // first tree with a strictly larger u; only ever moves forward
        // effectively pins A as the top most (and then left most) corner of the square.
        while first < n && u[first] <= au {
            first += 1;
        }

        for (&bu, &bv) in u[first..].iter().zip(&v[first..]) {
            let h = (bu - au) >> 1;
            let w = (av - bv) >> 1;

            let c = (ak + h * STRIDE as i32 - w) as usize;
            let d = (ak + w * STRIDE as i32 + h) as usize;

            let hit = ((bv <= av) as u64 & bit(bits, c) & bit(bits, d)) as u32;
            part2 += hit;
            part1 += hit & (w == 0) as u32;
        }
    }

    (part1, part2)
}

fn solve_scalar(input: &str) -> (u32, u32) {
    let (groups, bits) = parse_scalar(input);

    // Only check pairs with the same parity.
    let (even, odd) = std::thread::scope(|s| {
        let handle = s.spawn(|| count_scalar(&groups[0], &bits, 0, 1));
        let odd = count(&groups[1], &bits, 0, 1);
        (handle.join().unwrap(), odd)
    });

    (even.0 + odd.0, even.1 + odd.1)
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");

    use std::hint::black_box;
    use std::time::Instant;

    let start = Instant::now();

    for _ in 0..1_000 {
        black_box(solve_scalar(&input));
    }

    let elapsed = start.elapsed();

    println!("Avg: {:?}", elapsed / 1000);

    let (part1, part2) = solve_scalar(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
