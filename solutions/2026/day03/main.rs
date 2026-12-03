use std::io;

const STRIDE: usize = 512;
const WIDTH: usize = 141;
const PAD: usize = 141;
const BITSET_SIZE: usize = STRIDE * 256 / 32;

// store transformed coordinates in a Struct of Arrays (SoA).
// each Group contains trees of the same parity.
#[derive(Default)]
struct Group {
    u: Vec<i32>,
    v: Vec<i32>,
    k: Vec<u32>,
}

#[inline(always)]
fn bit(bits: &[u32; BITSET_SIZE], key: usize) -> u32 {
    (bits[(key >> 5) & (BITSET_SIZE - 1)] >> (key & 31)) & 1
}

fn parse(input: &str) -> ([Group; 2], [u32; BITSET_SIZE]) {
    let bytes = input.as_bytes();
    let mut groups = [Group::default(), Group::default()];
    let mut bits = [0u32; BITSET_SIZE];

    // walk anti-diagonals; this sorts each group by u.
    for u in 0..2 * WIDTH - 1 {
        let g = &mut groups[u & 1];
        for i in u.saturating_sub(WIDTH - 1)..=u.min(WIDTH - 1) {
            let j = u - i;
            let k = i * STRIDE + j + PAD;
            if bytes[i * (WIDTH + 1) + j] == b'#' {
                bits[k >> 5] |= 1u32 << (k & 31);
                g.u.push(u as i32);
                g.v.push(j as i32 - i as i32);
                g.k.push(k as u32);
            }
        }
    }

    // add padding to end of u and v
    for g in &mut groups {
        g.u.extend([0i32; 7]);
        g.v.extend([i32::MAX; 7]);
        // k is not padded, so k.len() is still the real tree count
    }

    (groups, bits)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn count_avx2(g: &Group, bits: &[u32; BITSET_SIZE]) -> (u32, u32) {
    use std::arch::x86_64::*;

    let n = g.k.len();

    let words = bits.as_ptr() as *const i32;
    let word_mask = _mm256_set1_epi32((BITSET_SIZE - 1) as i32);
    let low5 = _mm256_set1_epi32(31);
    let one = _mm256_set1_epi32(1);
    let zero = _mm256_setzero_si256();

    // returns each key's bit in bit 0 of its lane
    let lookup = |key: __m256i| unsafe {
        // eg: [0000 0000 0000 0000 0000 0000 001|0 1010]  key
        //              word idx                  offset
        let idx = _mm256_and_si256(_mm256_srli_epi32::<5>(key), word_mask);
        let word = _mm256_i32gather_epi32::<4>(words, idx);
        // eg: [1001 0011 0011 0011 0011 0000 1110 1001]   word 1
        // offset: 0 1010 -> shift right by 10
        // eg: [0000 0000 00|10 0100 1100 1100 1100 1100]
        //                                             ^
        _mm256_srlv_epi32(word, _mm256_and_si256(key, low5))
    };

    let (mut p1, mut p2) = (zero, zero);
    let mut first = 0;

    for a in 0..n {
        while first < n && g.u[first] <= g.u[a] {
            first += 1;
        }

        let au = _mm256_set1_epi32(g.u[a]);
        let av = _mm256_set1_epi32(g.v[a]);
        let ak = _mm256_set1_epi32(g.k[a] as i32);

        for b in (first..n).step_by(8) {
            let bu = unsafe { _mm256_loadu_si256(g.u.as_ptr().add(b) as *const __m256i) };
            let bv = unsafe { _mm256_loadu_si256(g.v.as_ptr().add(b) as *const __m256i) };

            let h = _mm256_srai_epi32::<1>(_mm256_sub_epi32(bu, au));
            let w = _mm256_srai_epi32::<1>(_mm256_sub_epi32(av, bv));

            let c = _mm256_add_epi32(ak, _mm256_sub_epi32(_mm256_slli_epi32::<9>(h), w));
            let d = _mm256_add_epi32(ak, _mm256_add_epi32(_mm256_slli_epi32::<9>(w), h));

            // bit 0 is equal to 1 if both c and d are present;
            let both = _mm256_and_si256(lookup(c), lookup(d));
            // so we and the result by 1
            let hit = _mm256_and_si256(both, _mm256_andnot_si256(_mm256_cmpgt_epi32(bv, av), one));

            p2 = _mm256_add_epi32(p2, hit);
            p1 = _mm256_add_epi32(p1, _mm256_and_si256(hit, _mm256_cmpeq_epi32(w, zero)));
        }
    }

    let sum = |x: __m256i| {
        let mut lanes = [0u32; 8];
        unsafe { _mm256_storeu_si256(lanes.as_mut_ptr() as *mut __m256i, x) };
        lanes.iter().sum::<u32>()
    };

    (sum(p1), sum(p2))
}

fn count_scalar(g: &Group, bits: &[u32; BITSET_SIZE]) -> (u32, u32) {
    let n = g.k.len();
    let (u, v, k) = (&g.u[..n], &g.v[..n], &g.k[..n]);
    let (mut part1, mut part2) = (0, 0);
    let mut first = 0;

    for a in 0..n {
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

            let hit = (bv <= av) as u32 & bit(bits, c) & bit(bits, d);
            part2 += hit;
            part1 += hit & (w == 0) as u32;
        }
    }

    (part1, part2)
}

fn count(g: &Group, bits: &[u32; BITSET_SIZE]) -> (u32, u32) {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        return unsafe { count_avx2(g, bits) };
    }

    count_scalar(g, bits)
}
fn solve(input: &str) -> (u32, u32) {
    let (groups, bits) = parse(input);

    // Only check pairs with the same parity.
    let (even, odd) = std::thread::scope(|s| {
        let handle = s.spawn(|| count(&groups[0], &bits));
        let odd = count(&groups[1], &bits);
        (handle.join().unwrap(), odd)
    });

    (even.0 + odd.0, even.1 + odd.1)
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");

    let (part1, part2) = solve(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
