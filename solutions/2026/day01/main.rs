fn parse_scalar(input: &str) -> [u16; 1000] {
    let mut counts = [0u16; 1000];

    for chunk in input.as_bytes().chunks_exact(4) {
        let raw = u32::from_le_bytes(chunk.try_into().unwrap());
        let decimal = (raw & 0x0F) * 100 + ((raw >> 8) & 0x0F) * 10 + ((raw >> 16) & 0x0F);
        counts[decimal as usize] += 1;
    }

    counts
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn parse_avx2(input: &str) -> [u16; 1000] {
    use std::arch::x86_64::*;

    let bytes = input.as_bytes();

    let mask = _mm256_set1_epi32(0x0F);
    let hundred = _mm256_set1_epi32(100);
    let ten = _mm256_set1_epi32(10);

    let mut i = 0;
    let mut counts = [0u16; 1000];

    while i + 32 <= bytes.len() {
        let mut indices = [0i32; 8];

        unsafe {
            let raw = _mm256_loadu_si256(bytes.as_ptr().add(i) as *const __m256i);

            // Extract BCD digits.
            let h = _mm256_and_si256(raw, mask);
            let t = _mm256_and_si256(_mm256_srli_epi32::<8>(raw), mask);
            let units = _mm256_and_si256(_mm256_srli_epi32::<16>(raw), mask);

            let hundreds = _mm256_mullo_epi32(h, hundred);
            let tens = _mm256_mullo_epi32(t, ten);

            let dec = _mm256_add_epi32(_mm256_add_epi32(hundreds, tens), units);

            _mm256_storeu_si256(indices.as_mut_ptr() as *mut __m256i, dec);
        }

        // update counts
        for index in indices {
            counts[index as usize] += 1;
        }

        i += 32;
    }

    // handle tail
    for chunk in bytes[i..].chunks_exact(4) {
        let raw = u32::from_le_bytes(chunk.try_into().unwrap());

        let decimal = (raw & 0x0F) * 100 + ((raw >> 8) & 0x0F) * 10 + ((raw >> 16) & 0x0F);

        counts[decimal as usize] += 1;
    }

    counts
}

fn solve(input: &str) -> (u32, u32) {
    #[cfg(target_arch = "x86_64")]
    let counts = if is_x86_feature_detected!("avx2") {
        unsafe { parse_avx2(&input) }
    } else {
        parse_scalar(&input)
    };
    #[cfg(not(target_arch = "x86_64"))]
    let counts = parse_scalar(&input);

    let mut top = [(0usize, 0u16); 3];
    let mut bottom = [(0usize, u16::MAX); 3];

    for (id, &count) in counts.iter().enumerate() {
        let update_top = count != 0 && count > top[0].1;
        let update_bottom = count != 0 && count < bottom[2].1;

        if update_top {
            top[0] = (id, count);
            top.sort_unstable_by_key(|x| x.1);
        }

        if update_bottom {
            bottom[2] = (id, count);
            bottom.sort_unstable_by_key(|x| x.1);
        }
    }

    let part1 = (0..3).map(|i| top[i].0 as u32).product();
    let part2 = (0..3).map(|i| bottom[i].0 as u32).product();

    (part1, part2)
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).expect("failed to read stdin");

    let (part1, part2) = solve(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
