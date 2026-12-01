use std::collections::BinaryHeap;

fn main() {
  let input = &*Box::leak(std::io::read_to_string(std::io::stdin()).expect("failed to read stdin").into_boxed_str());

  println!("Part 1: {}", part1(input));
  println!("Part 2: {}", part2(input));
}

// Union-find Disjoint-set Data Structure
struct Ufds {
  parent: Vec<usize>,
  size: Vec<usize>,
}

impl Ufds {
  fn new(n: usize) -> Self {
    Self {
      parent: (0..n).collect(),
      size: vec![1; n],
    }
  }

  fn find(&mut self, x: usize) -> usize {
    if self.parent[x] != x {
      self.parent[x] = self.find(self.parent[x])
    }
    self.parent[x]
  }

  fn union(&mut self, a: usize, b: usize) {
    let mut a = self.find(a);
    let mut b = self.find(b);

    // Already in the same set.
    if a == b {
      return;
    }

    if self.size[a] < self.size[b] {
      // The set identified by b is larger, so let it absorb the set identified
      // by a.
      std::mem::swap(&mut a, &mut b);
    }

    self.parent[b] = a;
    self.size[a] += self.size[b]
  }
}

struct Point(i64, i64, i64);

impl Point {
  fn dist_sq(p1: &Point, p2: &Point) -> i64 {
    let dx = p1.0 - p2.0;
    let dy = p1.1 - p2.1;
    let dz = p1.2 - p2.2;
    dx.pow(2) + dy.pow(2) + dz.pow(2)
  }
}

#[derive(Copy, Clone)]
struct Candidate {
  p1: usize,
  p2: usize,
  d2: i64,
}

impl PartialEq for Candidate {
  fn eq(&self, other: &Self) -> bool {
    self.d2 == other.d2
  }
}

impl Eq for Candidate {}

impl PartialOrd for Candidate {
  fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
    Some(self.cmp(other))
  }
}

impl Ord for Candidate {
  fn cmp(&self, other: &Self) -> std::cmp::Ordering {
    self.d2.partial_cmp(&other.d2).unwrap()
  }
}

fn get_nearest(points: &[Point]) -> Vec<Candidate> {
  // Allocates space for the MAX heap.
  let mut heap = BinaryHeap::with_capacity(1001);

  let n = points.len();
  for i in 0..n {
    for j in (i + 1)..n {
      // Calculate squared Euclidean distance.
      let d2 = Point::dist_sq(&points[i], &points[j]);
      let candidate = Candidate { p1: i, p2: j, d2 };

      // Filter.
      if heap.len() < 1000 {
        heap.push(candidate);
      } else if d2 < heap.peek().unwrap().d2 {
        // Evicts the largest item in the MAX heap.
        heap.pop();
        heap.push(candidate);
      }
    }
  }

  heap.into_vec()
}

fn get_points(input: &str) -> Vec<Point> {
  input
    .lines()
    .map(|s| {
      let [x, y, z]: [i64; 3] = s
        .split(',')
        .map(|s| s.parse::<i64>().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

      Point(x, y, z)
    })
    .collect()
}

fn part1(input: &str) -> usize {
  let points = get_points(input);
  let candidates = get_nearest(&points);

  // Join the top 1000 pairs of points closest together.
  let mut circuits = Ufds::new(points.len());
  for c in candidates {
    circuits.union(c.p1, c.p2);
  }

  // Get the three largest circuits.
  let mut circuit_sizes = vec![0; 1000];
  for i in 0..1000 {
    let circuit_id = circuits.find(i);
    circuit_sizes[circuit_id] = circuits.size[circuit_id];
  }

  circuit_sizes.sort();
  circuit_sizes[997..].iter().product()
}

fn part2(input: &str) -> i64 {
  let points = get_points(input);
  let mut candidates = Vec::with_capacity(499500);
  let n = points.len();
  for i in 0..n {
    for j in (i + 1)..n {
      // Calculate squared Euclidean distance.
      let d2 = Point::dist_sq(&points[i], &points[j]);
      let candidate = Candidate { p1: i, p2: j, d2 };
      candidates.push(candidate);
    }
  }

  candidates.sort();

  let mut circuits = Ufds::new(n);
  let mut max_size = 1;
  for c in candidates {
    circuits.union(c.p1, c.p2);
    let circuit_id = circuits.find(c.p1);
    max_size = std::cmp::max(max_size, circuits.size[circuit_id]);

    // All junction boxes are connected.
    if max_size == 1000 {
      return points[c.p1].0 * points[c.p2].0;
    }
  }

  0
}
