use std::ops::{Add, Mul, Sub};

const EPS: f64 = 1e-8;

fn main() {
  let input = &*Box::leak(std::io::read_to_string(std::io::stdin()).expect("failed to read stdin").into_boxed_str());

  println!("Part 1: {}", part1(input));
  println!("Part 2: {}", part2(input));
}

#[derive(Clone, Copy, Debug)]
struct Point {
  x: f64,
  y: f64,
}

impl Add for Point {
  type Output = Self;

  fn add(self, other: Self) -> Self {
    Point {
      x: self.x + other.x,
      y: self.y + other.y,
    }
  }
}

impl Sub for Point {
  type Output = Self;

  fn sub(self, other: Self) -> Self {
    Point {
      x: self.x - other.x,
      y: self.y - other.y,
    }
  }
}

impl Mul<Point> for f64 {
  type Output = Point;

  fn mul(self, rhs: Point) -> Self::Output {
    Point {
      x: self * rhs.x,
      y: self * rhs.y,
    }
  }
}

type Edge = (Point, Point);

fn cross2d(p1: Point, p2: Point) -> f64 {
  p1.x * p2.y - p2.x * p1.y
}

fn norm2(p: Point) -> f64 {
  p.x * p.x + p.y * p.y
}

struct Polygon {
  edges: Vec<Edge>,
}

impl Polygon {
  fn new(points: &[Point]) -> Self {
    Polygon {
      edges: points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(&p1, &p2)| (p1, p2))
        .collect()
    }
  }

  fn contains(&self, p: &Point) -> bool {
    let mut inside = false;
    let (x, y) = (p.x, p.y);
    for (p1, p2) in self.edges.iter() {
      // Check if the point sits on chord, if so consider it inside.
      for p in [p1, p2] {
        if y == p.y && p1.x.min(p2.x) <= x && x <= p1.x.max(p2.x) {
          return true;
        }
        if (x == p.x) && p1.y.min(p2.y) <= y && y <= p1.y.max(p2.y) {
          return true;
        }
      }

      if (p1.y > y).ne(&(p2.y > y)) && (x < (p2.x - p1.x) * (y - p1.y) / (p2.y - p1.y) + p2.x) {
        inside = !inside;
      }
    }

    inside
  }

  fn test(&self, p1: &Point, p2: &Point) -> bool {
    let p3 = Point { x: p1.x, y: p2.y };
    let p4 = Point { x: p2.x, y: p1.y };

    if !self.contains(&p3) || !self.contains(&p4) {
      return false;
    }

    let es = [(*p1, p4), (*p2, p3), (*p1, p3), (*p2, p4)];

    for e in es {
      if self.edges.iter().any(|v| Self::crosses(v, &e)) {
        return false;
      }
    }

    true
  }

  fn crosses(e1: &Edge, e2: &Edge) -> bool {
    let r = e1.1 - e1.0;
    let s = e2.1 - e2.0;

    let denom = cross2d(r, s);
    let u_num = cross2d(e2.0 - e1.0, r);

    if denom == 0. {
      return false;
    }

    let t = cross2d(e2.0 - e1.0, s) / denom ;
    let u = u_num / denom ;
    if (0. ..=1.).contains(&t) && (0. ..=1.).contains(&u) {
      let intersection = e1.0 + t * r;
      if norm2(intersection - e1.0) <= EPS
        || norm2(intersection - e1.1) <= EPS
        || norm2(intersection - e2.0) <= EPS
        || norm2(intersection - e2.1) <= EPS
      {
        return false;
      }
      return true;
    }

   false
  }
}

fn part1(input: &str) -> u64 {
  let points: Vec<Point> = input
    .lines()
    .map(|s| {
      let mut nums = s.split(',').map(|n| n.parse::<f64>().unwrap());
      if let Some(x) = nums.next()
        && let Some(y) = nums.next()
      {
        Point { x, y }
      } else {
        panic!("Malformed Input.")
      }
    })
    .collect();

  let n = points.len();

  let mut max_area: u64 = 0;
  for i in 0..n {
    for j in (i + 1)..n {
      let p1 = &points[i];
      let p2 = &points[j];
      let x = (p1.x - p2.x).abs() as u64 + 1;
      let y = (p1.y - p2.y).abs() as u64 + 1;
      max_area = std::cmp::max(max_area, x * y);
    }
  }

  max_area
}

fn part2(input: &str) -> u64 {
  let points: Vec<Point> = input
    .lines()
    .map(|s| {
      let mut nums = s.split(',').map(|n| n.parse::<f64>().unwrap());
      if let Some(x) = nums.next()
        && let Some(y) = nums.next()
      {
        Point { x, y }
      } else {
        panic!("Malformed Input.")
      }
    })
    .collect();

  let polygon = Polygon::new(&points);
  let n = points.len();

  let mut candidates = Vec::with_capacity(n * (n - 1) / 2);

  for i in 0..n {
    for j in (i + 1)..n {
      let p1 = points[i];
      let p2 = points[j];

      let x = (p1.x - p2.x).abs() as u64 + 1;
      let y = (p1.y - p2.y).abs() as u64 + 1;

      candidates.push((x * y, i, j));
    }
  }

  candidates.sort_unstable_by(|a, b| b.0.cmp(&a.0));

  for (area, i, j) in candidates {
    if polygon.test(&points[i], &points[j]) {
      return area;
    }
  }

  0
}
