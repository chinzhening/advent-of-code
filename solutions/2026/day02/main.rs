use std::io::{self, Read};

// Precompute glue for every possible presence mask.
const fn make_glue() -> [u8; 64] {
    let mut table = [0; 64];
    let order = [0usize, 5, 4, 3, 2, 1];

    let mut mask = 0;

    while mask < 64 {
        let mut prev = 0usize;
        let mut total = 0u8;

        let mut i = 0;
        while i < 6 {
            let curr = order[i];

            if mask & (1 << curr) != 0 {
                total += DIST[prev][curr];
                prev = curr;
            }

            i += 1;
        }

        table[mask] = total;
        mask += 1;
    }

    table
}

const GLUE: [u8; 64] = make_glue();

// Precompute distance between every possible positions.
const fn make_distances() -> [[u8; 6]; 6] {
    let mut table = [[0; 6]; 6];
    let mut i = 0;

    while i < 6 {
        let mut j = 0;
        while j < 6 {
            table[i][j] = ((j + 6 - i - 1) % 6 + 1) as u8;
            j += 1;
        }
        i += 1;
    }

    table
}

const DIST: [[u8; 6]; 6] = make_distances();

const LUT: [u8; 256] = {
    let mut t = [0u8; 256];
    t[b'r' as usize] = 1;
    t[b'o' as usize] = 2;
    t[b'y' as usize] = 4;
    t[b'g' as usize] = 8;
    t[b'b' as usize] = 16;
    t[b'v' as usize] = 32;
    t
};

/// (presence mask, number of adjacent pairs with curr <= prev)
fn scan_scalar(s: &[u8]) -> (u8, u64) {
    let (mut mask, mut le) = (0u8, 0u64);
    let mut prev = LUT[s[0] as usize];
    for &b in &s[1..] {
        let c = LUT[b as usize];
        mask |= prev;
        le += (c <= prev) as u64;
        prev = c;
    }
    (mask | prev, le)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn scan_avx2(s: &[u8]) -> (u8, u64) {
    use std::arch::x86_64::*;
    let (n, p) = (s.len(), s.as_ptr());

    let mut t = [0i8; 16];
    t[9] = 1;
    t[7] = 2;
    t[12] = 4;
    t[3] = 8;
    t[1] = 16;
    t[11] = 32;
    let tbl = _mm256_broadcastsi128_si256(_mm_loadu_si128(t.as_ptr() as *const __m128i));
    let lo = _mm256_set1_epi8(0x0F);
    let zero = _mm256_setzero_si256();
    let map = |v| _mm256_shuffle_epi8(tbl, _mm256_and_si256(_mm256_srli_epi16(v, 1), lo));

    let (mut total, mut mk, mut i) = (zero, zero, 0usize);
    while i + 33 <= n {
        let iters = ((n - i - 1) / 32).min(255);
        let mut acc = zero;
        for _ in 0..iters {
            let a = map(_mm256_loadu_si256(p.add(i) as *const __m256i));
            let b = map(_mm256_loadu_si256(p.add(i + 1) as *const __m256i));
            let ge = _mm256_cmpeq_epi8(_mm256_max_epu8(a, b), a); // prev >= curr
            acc = _mm256_sub_epi8(acc, ge);
            mk = _mm256_or_si256(mk, a);
            i += 32;
        }
        total = _mm256_add_epi64(total, _mm256_sad_epu8(acc, zero));
    }

    let mut tl = [0u64; 4];
    _mm256_storeu_si256(tl.as_mut_ptr() as *mut __m256i, total);
    let mut le: u64 = tl.iter().sum();
    let mut mb = [0u8; 32];
    _mm256_storeu_si256(mb.as_mut_ptr() as *mut __m256i, mk);
    let mut mask = mb.iter().fold(0u8, |a, &b| a | b);

    let (m2, le2) = scan_scalar(&s[i..]); // tail
    mask |= m2;
    le += le2;
    (mask, le)
}

fn solve(s: &[u8]) -> (u32, u32) {
    let n = s.len();
    #[cfg(target_arch = "x86_64")]
    let (mask, le) = if is_x86_feature_detected!("avx2") {
        unsafe { scan_avx2(s) }
    } else {
        scan_scalar(s)
    };
    #[cfg(not(target_arch = "x86_64"))]
    let (mask, le) = scan_scalar(s);

    let first = LUT[s[0] as usize].trailing_zeros() as i64;
    let last = LUT[s[n - 1] as usize].trailing_zeros() as i64;
    let part1 = (last - first + 6 * le as i64) as u32;

    let distinct = mask.count_ones();
    let part2 = GLUE[mask as usize] as u32 + (n as u32 - distinct) * 6;
    (part1, part2)
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();

    let input = input
        .split(|&b| b.is_ascii_whitespace())
        .find(|s| !s.is_empty())
        .expect("Empty input");

    let (part1, part2) = solve(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
