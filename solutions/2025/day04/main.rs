fn main() {
    let input = &*Box::leak(std::io::read_to_string(std::io::stdin()).expect("failed to read stdin").into_boxed_str());

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> usize {
    let _ = input;
    todo!("Implement part 1")
}

fn part2(input: &str) -> usize {
    let _ = input;
    todo!("Implement part 2")
}
