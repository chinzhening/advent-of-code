fn solve(input: &str) -> (u32, u32) {
    let mut counts = [0u16; 1000];

    for chunk in input.as_bytes().chunks_exact(4) {
        let raw = u32::from_le_bytes(chunk.try_into().unwrap());

        let decimal = (raw & 0x0F) * 100 + ((raw >> 8) & 0x0F) * 10 + ((raw >> 16) & 0x0F);

        counts[decimal as usize] += 1;
    }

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

    use std::hint::black_box;
    use std::time::Instant;

    let iterations = 100_000;
    let start = Instant::now();

    for _ in 0..iterations {
        black_box(solve(&input));
    }

    println!("Time: {:?}", start.elapsed() / iterations);

    let (part1, part2) = solve(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
