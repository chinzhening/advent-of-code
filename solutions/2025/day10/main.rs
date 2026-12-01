fn main() {
  let input = &*Box::leak(std::io::read_to_string(std::io::stdin()).expect("failed to read stdin").into_boxed_str());

  println!("Part 1: {}", part1(input));
  println!("Part 2: {}", part2(input));
}

type Mask = u16;

#[derive(Debug, PartialEq, Clone)]
struct Button(Mask);

#[derive(PartialEq, Debug, Clone)]
struct MachineRequirements {
  n: u16,
  lights: Mask,
  buttons: Vec<Button>,
  //   joltages: Vec<u16>,
}

/// Turns [.##.] into 0b0110
fn parse_lights(s: &str) -> Mask {
  s.trim_matches(|c| c == '[' || c == ']')
    .bytes()
    .fold(0u16, |acc, c| (acc << 1) | (c == b'#') as u16)
}

/// Turns (1, 3) into 0b0101
fn parse_button(s: &str, n: u16) -> Button {
  let s: Vec<u16> = s
    .trim_matches(&['(', ')'])
    .split(',')
    .map(|s| s.parse().unwrap())
    .collect();
  let mask = (0..n).fold(0u16, |acc, c| (acc << 1) | (s.contains(&c)) as u16);
  Button(mask)
}

fn parse_input(input: &str) -> Vec<MachineRequirements> {
  input
    .lines()
    .map(|s| {
      let mut parts = s.split(' ');
      let lights_raw = parts.next().unwrap();
      let lights = parse_lights(lights_raw);
      let n = lights_raw.len() as u16 - 2;

      let buttons: Vec<Button> = parts
        .take_while(|&x| x.starts_with("("))
        .map(|s| parse_button(s, n))
        .collect();
      MachineRequirements { n, lights, buttons }
    })
    .collect()
}

/// maybe some kind of BFS + caching strategy?
fn get_min_toggles(requirements: MachineRequirements) {}

fn part1(input: &str) -> usize {
  let requirements = parse_input(input);
  123
}

fn part2(input: &str) -> usize {
  let _ = input;
  todo!("Implement part 2")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_parse_input() {
    let s = "[.##.] (3) (1,3) (2) (2,3) {3,5,4,7}";
    let expected = MachineRequirements {
      n: 4,
      lights: 0b0110,
      buttons: vec![
        Button(0b0001),
        Button(0b0101),
        Button(0b0010),
        Button(0b0011),
      ],
    };
    assert_eq!(parse_input(s), vec![expected]);
  }
}
