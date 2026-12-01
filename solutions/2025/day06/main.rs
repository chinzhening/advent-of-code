fn main() {
  let input = &*Box::leak(std::io::read_to_string(std::io::stdin()).expect("failed to read stdin").into_boxed_str());

  println!("Part 1: {}", part1(input));
  println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> i64 {
  let mut lines = input.lines().rev();
  let operators: Vec<&str> = lines.next().unwrap().split_whitespace().collect();
  let mut acc: Vec<i64> = operators
    .iter()
    .map(|&s| match s {
      "*" => 1,
      "+" => 0,
      _ => panic!("Unknown operator: {s}"),
    })
    .collect();

  for line in lines {
    let nums: Vec<i64> = line
      .split_whitespace()
      .map(|s| s.parse::<i64>().unwrap())
      .collect();

    assert_eq!(nums.len(), acc.len());

    for (i, (&num, &op)) in nums.iter().zip(operators.iter()).enumerate() {
      match op {
        "*" => acc[i] *= num,
        "+" => acc[i] += num,
        _ => panic!("Unknown operator: {op}"),
      }
    }
  }

  acc.iter().sum()
}

fn part2(input: &str) -> i64 {
  let chars: Vec<Vec<char>> = input.lines().map(|s| s.chars().collect()).collect();
  let chars_t = transpose(chars);

  let mut acc = 0;
  let mut local_acc = 0;
  let mut curr_op: Option<char> = None;
  
  for row in chars_t {
    if row.iter().all(|c| c.is_whitespace()) {
      acc += local_acc;
      curr_op = None;
      continue;
    }

    if let Some((last, elements)) = row.split_last() {
      match last {
        '+' => {
          curr_op = Some('+');
          local_acc = 0;
        }
        '*' => {
          curr_op = Some('*');
          local_acc = 1;
        }
        _ => {}
      }

      // apply local operation:
      let num_str: String = elements.iter().filter(|&c| !c.is_whitespace()).collect();
      if let Ok(num) = num_str.parse::<i64>()
        && let Some(op) = curr_op
      {
        if op == '+' {
          local_acc += num;
        } else if op == '*' {
          local_acc *= num;
        } else {
          panic!("Unknown operator: {op}");
        }
      }
    }
  }

  acc += local_acc;

  acc
}

fn transpose(rows: Vec<Vec<char>>) -> Vec<Vec<char>> {
  if rows.is_empty() {
    vec![]
  } else {
    (0..rows[0].len())
      .map(|col| rows.iter().map(|row| row[col]).collect())
      .collect()
  }
}
