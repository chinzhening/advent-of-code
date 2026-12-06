#![feature(test)]

extern crate test;

use std::io;

const LIMIT: usize = 2048;
const MAX_SIZE: usize = 41;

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

fn parse(_input: &str) -> (Vec<u32>, Vec<Vec<u32>>, [u32; LIMIT]) {
    let mut adj_list: Vec<Vec<u32>> = vec![Vec::with_capacity(4); LIMIT];
    let mut degrees = [0u32; LIMIT];
    _input.trim().lines().for_each(|l| {
        if let Some((x, y)) = l.split_once('-') {
            let u = x.parse::<usize>().unwrap();
            y.split(',').for_each(|v| {
                let v = v.parse::<usize>().unwrap();
                adj_list[u].push(v as u32);
                adj_list[v].push(u as u32);
                degrees[v] += 1;
                degrees[u] += 1;
            });
        }
    });

    let corners = degrees
        .iter()
        .enumerate()
        .filter(|(_id, d)| **d == 2)
        .map(|(id, _d)| id as u32)
        .collect();

    (corners, adj_list, degrees)
}

fn make_grid(
    corners: &[u32],
    adj_list: &[Vec<u32>],
    degrees: &[u32],
) -> ([[u32; MAX_SIZE]; MAX_SIZE], [(u32, u32); LIMIT]) {
    let mut grid = [[0u32; MAX_SIZE]; MAX_SIZE];
    let mut reverse = [(0u32, 0u32); LIMIT];
    let mut seen = [false; LIMIT];

    grid[0][0] = corners[0];
    seen[corners[0] as usize] = true;

    // initialize first side;
    for i in 1..MAX_SIZE {
        let next = adj_list[grid[0][i - 1] as usize]
            .iter()
            .find(|x| !seen[**x as usize] && degrees[**x as usize] < 4)
            .unwrap();
        seen[*next as usize] = true;
        grid[0][i] = *next;
        reverse[*next as usize] = (0u32, i as u32);
    }

    for j in 1..MAX_SIZE {
        let next = adj_list[grid[j - 1][0] as usize]
            .iter()
            .find(|x| !seen[**x as usize])
            .unwrap();
        seen[*next as usize] = true;
        grid[j][0] = *next;
        reverse[*next as usize] = (j as u32, 0u32);

        for i in 1..MAX_SIZE {
            let next = adj_list[grid[j - 1][i] as usize]
                .iter()
                .find(|x| !seen[**x as usize])
                .unwrap();

            seen[*next as usize] = true;
            grid[j][i] = *next;
            reverse[*next as usize] = (j as u32, i as u32);
        }
    }

    (grid, reverse)
}

fn part1(_input: &str) -> u32 {
    let (corners, adj_list, degrees) = parse(_input);
    let (grid, _) = make_grid(&corners, &adj_list, &degrees);

    grid[MAX_SIZE / 2][MAX_SIZE / 2]
}

fn part2(_input: &str) -> String {
    let (corners, adj_list, degrees) = parse(_input);
    let (_, reverse) = make_grid(&corners, &adj_list, &degrees);

    let (x_a, y_a) = reverse[1];
    let (x_b, y_b) = reverse[2];
    let (x_c, y_c) = reverse[3];

    let (x_2026, y_2026) = reverse[2026];

    // solve the system:
    // [ x_a  x_b  x_c ;  [ p ;    [ x_2026 ;
    //   y_a  y_b  y_c ;    q ;  =   y_2026 ;
    //    1    1    1  ]    r ]       1     ]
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
