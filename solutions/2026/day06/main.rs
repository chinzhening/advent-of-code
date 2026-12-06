#![feature(test)]

extern crate test;

use std::io;

const LIMIT: usize = 2048;
const MAX_SIZE: usize = 41;
const MAX_DEG: usize = 4;

// linear algebra

fn det3(a: [[f32; 3]; 3]) -> f32 {
    let [[a, b, c], [d, e, f], [g, h, i]] = a;

    a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
}

fn adj3(a: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let [[a, b, c], [d, e, f], [g, h, i]] = a;

    [
        [e * i - f * h, c * h - b * i, b * f - c * e],
        [f * g - d * i, a * i - c * g, c * d - a * f],
        [d * h - e * g, b * g - a * h, a * e - b * d],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    let mut out = 0f32;

    for i in 0..3 {
        out += a[i] * b[i];
    }

    out
}

// parser

struct Graph {
    adj: [[u16; MAX_DEG]; LIMIT],
    deg: [u8; LIMIT],
}

impl Graph {
    #[inline]
    fn neighbours(&self, u: usize) -> &[u16] {
        &self.adj[u][..self.deg[u] as usize]
    }
}

fn parse(input: &str) -> (Vec<u32>, Box<Graph>) {
    let b = input.as_bytes();
    let n = b.len();
    let mut g = Box::new(Graph {
        adj: [[0; MAX_DEG]; LIMIT],
        deg: [0; LIMIT],
    });

    let mut i = 0;
    while i < n {
        while i < n && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= n {
            break;
        }
        let mut u = 0usize;
        while b[i] != b'-' {
            u = u * 10 + (b[i] - b'0') as usize;
            i += 1;
        }
        i += 1;
        loop {
            let mut v = 0usize;
            while i < n && b[i].is_ascii_digit() {
                v = v * 10 + (b[i] - b'0') as usize;
                i += 1;
            }
            let (du, dv) = (g.deg[u] as usize, g.deg[v] as usize);
            g.adj[u][du] = v as u16;
            g.adj[v][dv] = u as u16;
            g.deg[u] += 1;
            g.deg[v] += 1;
            if i < n && b[i] == b',' {
                i += 1
            } else {
                break;
            }
        }
    }

    let corners = (0..LIMIT as u32)
        .filter(|&k| g.deg[k as usize] == 2)
        .collect();
    (corners, g)
}

fn make_grid(corners: &[u32], g: &Graph) -> ([[u32; MAX_SIZE]; MAX_SIZE], [(u32, u32); LIMIT]) {
    let mut grid = [[0u32; MAX_SIZE]; MAX_SIZE];
    let mut reverse = [(0u32, 0u32); LIMIT];
    let mut seen = [false; LIMIT];

    grid[0][0] = corners[0];
    seen[corners[0] as usize] = true;

    // first unseen neighbour of `from` that also satisfies `ok`
    let mut step = |from: u32,
                    j: usize,
                    i: usize,
                    grid: &mut [[u32; MAX_SIZE]; MAX_SIZE],
                    ok: &dyn Fn(usize) -> bool| {
        let next = *g
            .neighbours(from as usize)
            .iter()
            .find(|&&x| !seen[x as usize] && ok(x as usize))
            .unwrap() as usize;
        seen[next] = true;
        grid[j][i] = next as u32;
        reverse[next] = (j as u32, i as u32);
    };

    // first row: stay on the edge
    for i in 1..MAX_SIZE {
        let from = grid[0][i - 1];
        step(from, 0, i, &mut grid, &|x| g.deg[x] < 4);
    }

    for j in 1..MAX_SIZE {
        let from = grid[j - 1][0];
        step(from, j, 0, &mut grid, &|_| true);

        for i in 1..MAX_SIZE {
            let from = grid[j - 1][i];
            step(from, j, i, &mut grid, &|_| true);
        }
    }

    (grid, reverse)
}

fn part1(input: &str) -> u32 {
    let (corners, g) = parse(input);
    let (grid, _) = make_grid(&corners, &g);

    grid[MAX_SIZE / 2][MAX_SIZE / 2]
}

fn part2(input: &str) -> String {
    let (corners, g) = parse(input);
    let (_, reverse) = make_grid(&corners, &g);

    let (x_a, y_a) = reverse[1];
    let (x_b, y_b) = reverse[2];
    let (x_c, y_c) = reverse[3];
    let (x_2026, y_2026) = reverse[2026];

    let mat = [
        [x_a as f32, x_b as f32, x_c as f32],
        [y_a as f32, y_b as f32, y_c as f32],
        [1f32, 1f32, 1f32],
    ];
    let v = [x_2026 as f32, y_2026 as f32, 1f32];

    let det = det3(mat);
    let adj = adj3(mat);

    let mut result = [0f32; 3];
    for i in 0..3 {
        let numerator = adj[i][0] * v[0] + adj[i][1] * v[1] + adj[i][2] * v[2];
        result[i] = numerator / det;
    }

    let x = dot(result, [47.0, 29.0, 56.0]);
    let y = dot(result, [30.0, 59.0, 35.0]);

    format!("{x},{y}")
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod benches {
    use test::Bencher;

    const INPUT: &str = include_str!("input.txt");

    #[bench]
    fn parse(b: &mut Bencher) {
        b.iter(|| super::parse(INPUT));
    }

    #[bench]
    fn part1(b: &mut Bencher) {
        b.iter(|| super::part1(INPUT));
    }

    #[bench]
    fn part2(b: &mut Bencher) {
        b.iter(|| super::part2(INPUT));
    }
}
