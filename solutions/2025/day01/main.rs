fn main() {
    let input = &*Box::leak(
        std::io::read_to_string(std::io::stdin())
            .expect("failed to read stdin")
            .into_boxed_str(),
    );

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(_input: &str) -> String {
    "1234".to_string()
}

fn part2(_input: &str) -> String {
    "TODO".to_string()
}
