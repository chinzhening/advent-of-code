use std::collections::{HashMap, HashSet};

fn is_start(c: char) -> bool {
  c == 'S'
}

fn is_splitter(c: char) -> bool {
  c == '^'
}

fn main() {
  let input = &*Box::leak(std::io::read_to_string(std::io::stdin()).expect("failed to read stdin").into_boxed_str());
  let mut beam_buffer: HashSet<usize> = HashSet::default();
  let mut path_counter = HashMap::<usize, i64>::new();
  let mut lines = input.lines().map(|s| s.chars());

  if let Some(start) = lines.next().unwrap().position(is_start) {
    beam_buffer.insert(start);
    path_counter.insert(start, 1);
  } else {
    panic!("Malformed input: 'S' missing from the first line.")
  }

  let mut split_count = 0;

  for line in lines.skip(1).step_by(2) {
    let splitter_positions: HashSet<usize> = line
      .enumerate()
      .filter_map(|(i, item)| is_splitter(item).then_some(i))
      .collect();

    let splits: HashSet<usize> = splitter_positions
      .intersection(&beam_buffer)
      .copied()
      .collect();

    split_count += splits.len();

    beam_buffer.retain(|i| !splits.contains(i));
    let mut new_path_counter = path_counter
      .clone();
    new_path_counter.retain(|k, _| !splits.contains(k));

    for split in splits {
      let paths_to_split = path_counter.get(&split).unwrap();

      let left = split - 1;
      new_path_counter
        .entry(left)
        .and_modify(|counter| *counter += *paths_to_split)
        .or_insert(*paths_to_split);
      beam_buffer.insert(left);

      let right = split + 1;
      new_path_counter
        .entry(right)
        .and_modify(|counter| *counter += *paths_to_split)
        .or_insert(*paths_to_split);
      beam_buffer.insert(right);
    }

    path_counter = new_path_counter;
  }

  let total_paths: i64 = path_counter.values().sum();

  println!("Part 1: {}", split_count);
  println!("Part 2: {}", total_paths);
}
