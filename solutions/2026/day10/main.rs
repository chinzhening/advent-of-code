#![feature(test)]

extern crate test;

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::io;

const MAX_WIDTH: usize = 100;
const MAX_HEIGHT: usize = 50;
const MAX_SIZE: usize = MAX_WIDTH * MAX_HEIGHT;

struct Region {
    data: [u8; MAX_SIZE],
    robots: Vec<usize>,
    shelters: Vec<usize>,
    w: usize,
}

fn parse(bytes: &[u8]) -> Vec<Region> {
    let mut regions = Vec::new();

    let mut data = [0u8; MAX_SIZE];
    let mut robots = vec![];
    let mut shelters = vec![];
    let mut w = 0;
    let mut h = 0;
    let mut row_width = 0;

    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'\n' => {
                // blank line seen
                if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                    if row_width > 0 {
                        h += 1;
                    }
                    regions.push(Region {
                        data,
                        shelters,
                        robots,
                        w,
                    });

                    data = [0u8; MAX_SIZE];
                    shelters = vec![];
                    robots = vec![];
                    w = 0;
                    h = 0;
                    row_width = 0;

                    i += 2;
                    continue;
                }

                // end of row
                if w == 0 {
                    w = row_width;
                }

                h += 1;
                row_width = 0;
            }

            byte => {
                let idx = h * w + row_width;
                data[idx] = byte;
                row_width += 1;

                match byte {
                    b'@' => robots.push(idx),
                    b'S' => shelters.push(idx),
                    _ => {}
                }
            }
        }
        i += 1;
    }

    if row_width > 0 {
        h += 1;
    }

    if h > 0 {
        regions.push(Region {
            data,
            shelters,
            robots,
            w,
        });
    }
    regions
}

fn neighbors(index: usize, width: usize) -> [usize; 4] {
    [index + 1, index - 1, index + width, index - width]
}

fn solve(region: &Region) -> u64 {
    let mut total = 0;

    for id in 0..region.robots.len() {
        let robot = region.robots[id];
        let shelter = region.shelters[id];

        let mut seen = [false; MAX_SIZE];
        let mut distance = [u32::MAX; MAX_SIZE];

        let mut queue = Vec::with_capacity(MAX_SIZE);
        let mut start = 0;
        let mut end = 0;

        seen[robot] = true;
        distance[robot] = 0;

        queue.push(robot);
        end += 1;

        while start < end {
            let curr = queue[start];
            start += 1;

            if curr == shelter {
                total += distance[curr];
                break;
            }

            for next in neighbors(curr, region.w) {
                if !seen[next] && region.data[next] != b'#' {
                    seen[next] = true;
                    distance[next] = distance[curr] + 1;

                    queue.push(next);
                    end += 1;
                }
            }
        }
    }

    total as u64
}

fn part1(bytes: &[u8]) -> u64 {
    let regions = parse(bytes);
    let mut total = 1;
    for r in regions {
        total *= solve(&r);
    }

    total
}

fn solve_sim(region: &Region) -> u64 {
    let d = &region.data;
    let w = region.w as isize;
    let offs = [1, -1, w, -w];

    // Per robot: local cell ids, move table, distance-to-shelter heuristic.
    let mut tr: Vec<Vec<[usize; 4]>> = vec![];
    let mut hd: Vec<Vec<u32>> = vec![];
    let mut bits: Vec<u32> = vec![];
    for &r in &region.robots {
        let mut id = HashMap::from([(r, 0usize)]);
        let mut cells = vec![r];
        let mut i = 0;
        while i < cells.len() {
            let p = cells[i];
            i += 1;
            if d[p] == b'S' {
                continue;
            }
            for o in offs {
                let x = (p as isize + o) as usize;
                if d[x] != b'#' && !id.contains_key(&x) {
                    id.insert(x, cells.len());
                    cells.push(x);
                }
            }
        }
        let n = cells.len();
        let t: Vec<[usize; 4]> = cells
            .iter()
            .map(|&p| {
                let mut a = [id[&p]; 4];
                if d[p] != b'S' {
                    for k in 0..4 {
                        let x = (p as isize + offs[k]) as usize;
                        if d[x] != b'#' {
                            a[k] = id[&x];
                        }
                    }
                }
                a
            })
            .collect();
        // Reverse BFS from shelters.
        let mut dist = vec![u32::MAX; n];
        let mut q = VecDeque::new();
        for j in 0..n {
            if d[cells[j]] == b'S' {
                dist[j] = 0;
                q.push_back(j);
            }
        }
        while let Some(j) = q.pop_front() {
            for a in 0..n {
                if dist[a] == u32::MAX && t[a].contains(&j) {
                    dist[a] = dist[j] + 1;
                    q.push_back(a);
                }
            }
        }
        bits.push((usize::BITS - (n - 1).leading_zeros()).max(1));
        tr.push(t);
        hd.push(dist);
    }

    let enc = |v: &[usize]| {
        v.iter()
            .zip(&bits)
            .fold(0u128, |k, (&x, &b)| (k << b) | x as u128)
    };
    let h = |v: &[usize]| v.iter().enumerate().map(|(i, &x)| hd[i][x]).max().unwrap();

    let start = vec![0usize; region.robots.len()];
    let mut best: HashMap<u128, u32> = HashMap::from([(enc(&start), 0)]);
    let mut pq = BinaryHeap::from([Reverse((h(&start), 0u32, start))]);

    loop {
        let Reverse((_, g, v)) = pq.pop().unwrap(); // solution assumed to exist
        if h(&v) == 0 {
            return g as u64;
        }
        if best[&enc(&v)] < g {
            continue;
        }
        for k in 0..4 {
            let n: Vec<usize> = v.iter().enumerate().map(|(i, &x)| tr[i][x][k]).collect();
            let e = enc(&n);
            if best.get(&e).map_or(true, |&b| g + 1 < b) {
                best.insert(e, g + 1);
                pq.push(Reverse((g + 1 + h(&n), g + 1, n)));
            }
        }
    }
}

fn part2(bytes: &[u8]) -> u64 {
    let regions = parse(bytes);

    let mut total = 1;

    for r in regions {
        total *= solve_sim(&r);
    }

    total
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("failed to read stdin");
    let bytes = input.as_bytes();
    println!("Part 1: {}", part1(&bytes));
    println!("Part 2: {}", part2(&bytes));
}

#[cfg(test)]
mod benches {
    use test::Bencher;

    const INPUT: &str = include_str!("input.txt");
    const BYTES: &[u8] = INPUT.as_bytes();

    #[bench]
    fn parse(b: &mut Bencher) {
        b.iter(|| super::parse(BYTES));
    }

    #[bench]
    fn part1(b: &mut Bencher) {
        b.iter(|| super::part1(BYTES));
    }

    #[bench]
    fn part2(b: &mut Bencher) {
        b.iter(|| super::part2(BYTES));
    }
}
