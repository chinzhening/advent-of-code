#![feature(test)]

extern crate test;

use std::io;

type Pos = (i32, i32);
type Exits = (u8, [u64; 4]);

const WIDTH: usize = 19;
const STRIDE: usize = WIDTH + 1;
const DIRS: [Pos; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Clone, Copy, Default)]
struct Grid<'a> {
    bytes: &'a [u8],
}

impl Grid<'_> {
    #[inline(always)]
    fn get(&self, (x, y): Pos) -> Option<u8> {
        let i = y as usize * STRIDE + x as usize;
        let c = unsafe { *self.bytes.get_unchecked(i) };
        (c > b'#').then_some(c)
    }
}

struct Room<'a> {
    rooms: [[Grid<'a>; 2]; 128],
    doors: [Pos; 4],
    cache: [[[Option<Exits>; 4]; 11]; 128],
}

impl Room<'_> {
    fn solve(&mut self, room: u8, entry: usize, level: u32) -> Exits {
        let room = room as usize;
        let lvl = level as usize;
        if let Some(hit) = self.cache[room][lvl][entry] {
            return hit;
        }
        let (mut mask, mut costs) = (0u8, [0; 4]);
        if level == 0 {
            mask = 0b1111 & !(1 << entry);
            costs = [1; 4];
        } else {
            let grid = usize::from(level < 2);
            let mut stack = vec![(0, self.doors[entry], entry)];
            while let Some((cost, pos, from)) = stack.pop() {
                let sub = self.rooms[room][grid].get(pos).unwrap();
                let (sub_mask, steps) = self.solve(sub, from, level - 1);
                for d in 0..4 {
                    if sub_mask & (1 << d) == 0 {
                        continue;
                    }
                    let step = steps[d];
                    let next = (pos.0 + DIRS[d].0, pos.1 + DIRS[d].1);
                    if pos == self.doors[d] {
                        mask |= 1 << d;
                        costs[d] = cost + step;
                    } else if self.rooms[room][grid].get(next).is_some() {
                        stack.push((cost + step, next, d ^ 1));
                    }
                }
            }
        }
        self.cache[room][lvl][entry] = Some((mask, costs));
        (mask, costs)
    }
}

fn parse_grid(block: &str) -> Grid<'_> {
    Grid {
        bytes: block.as_bytes(),
    }
}

fn parse(input: &str) -> Room<'_> {
    let blocks: Vec<&str> = input.split("\n\n").collect();
    let mut rooms = [[Grid::default(); 2]; 128];
    for b in blocks.chunks_exact(3) {
        let name_bytes = b[0].as_bytes();
        let name = unsafe { *name_bytes.get_unchecked(name_bytes.len() - 3) } as usize;
        rooms[name] = [parse_grid(b[1]), parse_grid(b[2])];
    }
    let half = (WIDTH / 2) as i32;
    let doors = DIRS.map(|(dx, dy)| (half * (1 + dx), half * (1 + dy)));
    Room {
        rooms,
        doors,
        cache: [[[None; 4]; 11]; 128],
    }
}

fn part1(input: &str) -> u64 {
    let (_, costs) = parse(input).solve(b'T', 1, 10);
    costs[0] - 1
}

fn main() {
    let input = io::read_to_string(io::stdin()).unwrap();

    println!("Part 1: {}", part1(&input));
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
}
