fn main() {
    let input = &*Box::leak(std::io::read_to_string(std::io::stdin()).expect("failed to read stdin").into_boxed_str());

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> u128 {
  input.trim().split(',').fold(0, |a, r| {
    if let Some((l, r)) = r.split_once("-") {
      let l: u128 = l.parse().unwrap();
      let r: u128 = r.parse().unwrap();
      
      let mut invalid_id_sum = a;
      for id in  l..=r {
        let s = id.to_string();
        let n = s.len();
        let k = n / 2;
        if n.is_multiple_of(k) && is_repeated_sequence(s, k) {
          invalid_id_sum += id;
        }
      }
      invalid_id_sum
    } else {
      panic!("Corrupted input");
    }
  })
}

fn part2(input: &str) -> u128 {
  input.trim().split(',').fold(0, |a, r| {
    if let Some((l, r)) = r.split_once("-") {
      let l: u128 = l.parse().unwrap();
      let r: u128 = r.parse().unwrap();
      
      let mut invalid_id_sum = a;
      for id in  l..=r {
        if is_invalid(id) {
          invalid_id_sum += id;
        }
      }
      invalid_id_sum
    } else {
      panic!("Corrupted input");
    }
  })}

fn is_invalid(id: u128) -> bool {
  let s = id.to_string();
  let n = s.len();

  for k in 2..n {
    if n.is_multiple_of(k) && is_repeated_sequence(s.clone(), k) {
      return true;
    }
  }

  false
}

// Checks if id is a repeated sequence of k digits.
fn is_repeated_sequence(s: String, k: usize) -> bool {
  let b = s.as_bytes();
  match b.split_at_checked(k) {
    Some((seq, rest)) => seq.repeat((s.len() / k) - 1) == rest.to_vec(),
    _ => { false }
  }
}
