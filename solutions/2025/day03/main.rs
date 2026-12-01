fn main() {
  let input = &*Box::leak(std::io::read_to_string(std::io::stdin()).expect("failed to read stdin").into_boxed_str());

  println!("Part 1: {}", part1(input));
  println!("Part 2: {}", part2(input));
}

type Battery = u32;
struct Bank {
  batteries: Vec<Battery>,
}

impl Bank {
  fn max_joltage(&self) -> u32 {
    let n = self.batteries.len();

    (0..n - 1)
      .map(|i| 10 * self.batteries[i] + self.batteries[i + 1..].iter().max().unwrap())
      .max()
      .unwrap()
  }
}

fn part1(input: &str) -> u32 {
  input
    .lines()
    .map(|s| {
      let batteries: Vec<Battery> = s.chars().map(|c| c.to_digit(10).unwrap()).collect();
      Bank { batteries }
    })
    .map(|b| b.max_joltage())
    .sum()
}

fn part2(input: &str) -> usize {
  let _ = input;
  todo!("Implement part 2")
}
