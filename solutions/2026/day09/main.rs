#![feature(test)]

extern crate test;

use std::io;

const GRID_SIZE: usize = 140;

// pad board to avoid bounds check then address by index = (i + 1) * W + (j + 1).
const W: usize = GRID_SIZE + 2;
const PLEN: usize = W * W;

// bitmask for connection directions
type Constraint = u8;

const UP: Constraint = 1u8 << 3;
const DOWN: Constraint = 1u8 << 2;
const LEFT: Constraint = 1u8 << 1;
const RIGHT: Constraint = 1u8 << 0;

/// Every tile: (byte, connecting directions, base cost).
/// Store tile's index in this table is its bit in a cell's *domain* (the set of tiles it may still be).
const TILES: [(u8, Constraint, u64); 7] = [
    (b'|', UP | DOWN, 2),
    (b'-', LEFT | RIGHT, 3),
    (b'F', DOWN | RIGHT, 5),
    (b'7', DOWN | LEFT, 7),
    (b'L', UP | RIGHT, 11),
    (b'J', UP | LEFT, 13),
    (b'#', 0, 0),
];
const OBSTRUCTION: u8 = 1 << 6; // domain of `#`
const DAMAGED: u8 = OBSTRUCTION - 1; // domain of `.`: any trace tile, but never an obstruction

/// Starting domain for every input byte (anything unrecognised counts as an obstruction).
const DOM_OF: [u8; 256] = {
    let mut t = [OBSTRUCTION; 256];
    t[b'.' as usize] = DAMAGED;
    let mut i = 0;
    while i < TILES.len() {
        t[TILES[i].0 as usize] = 1 << i;
        i += 1;
    }
    t
};

// Order: UP, DOWN, LEFT, RIGHT.
const DIRS: [Constraint; 4] = [UP, DOWN, LEFT, RIGHT];
const OPPOSITE: [usize; 4] = [1, 0, 3, 2];
const OFFSET: [isize; 4] = [-(W as isize), W as isize, -1, 1];

/// Domain bitset of the tiles that do (or don't) connect in direction `dir`.
const fn tiles_with(dir: Constraint, connects: bool) -> u8 {
    let mut out = 0;
    let mut t = 0;
    while t < TILES.len() {
        if (TILES[t].1 & dir != 0) == connects {
            out |= 1 << t;
        }
        t += 1;
    }
    out
}
const CONNECTS: [u8; 4] = [
    tiles_with(UP, true),
    tiles_with(DOWN, true),
    tiles_with(LEFT, true),
    tiles_with(RIGHT, true),
];
const AVOIDS: [u8; 4] = [
    tiles_with(UP, false),
    tiles_with(DOWN, false),
    tiles_with(LEFT, false),
    tiles_with(RIGHT, false),
];

fn is_single(domain: u8) -> bool {
    domain & (domain - 1) == 0
}

fn nb(k: usize, d: usize) -> usize {
    k.wrapping_add(OFFSET[d] as usize)
}

fn cells() -> impl Iterator<Item = usize> {
    (1..=GRID_SIZE).flat_map(|i| (1..=GRID_SIZE).map(move |j| i * W + j))
}

#[derive(Clone, Copy)]
struct Mark {
    trail: usize,
    undo: usize,
    done: usize,
}

/// tile guess; and which tiles are untried
struct Frame {
    cell: usize,
    untried: u8,
    mark: Mark,
}

struct Board {
    // tile domain of each cell
    dom: Vec<u8>,
    // cells whose domain needs updating
    stack: Vec<u32>,
    // border cells are permanently queued
    queued: Vec<bool>,
    // (cell << 8 | old domain)
    trail: Vec<u32>,
    // single-loop check: union-find with rollback over cells with a single tile
    parent: Vec<u32>,
    size: Vec<u32>,
    undo: Vec<u32>,
    // cell has a single tile and its edges are in the union-find
    done: Vec<bool>,
    done_list: Vec<u32>,
    // number of trace cells: the one allowed loop must contain all of them
    total: u32,
}

impl Board {
    fn mark(&self) -> Mark {
        Mark {
            trail: self.trail.len(),
            undo: self.undo.len(),
            done: self.done_list.len(),
        }
    }

    fn rollback(&mut self, m: Mark) {
        while self.trail.len() > m.trail {
            let e = self.trail.pop().unwrap();
            self.dom[(e >> 8) as usize] = e as u8;
        }
        while self.undo.len() > m.undo {
            let small = self.undo.pop().unwrap() as usize;
            let big = self.parent[small] as usize;
            self.size[big] -= self.size[small];
            self.parent[small] = small as u32;
        }
        while self.done_list.len() > m.done {
            self.done[self.done_list.pop().unwrap() as usize] = false;
        }
    }

    /// narrow a cell's domain and queue neighbours for re-check
    fn set(&mut self, k: usize, new: u8) {
        self.trail.push((k as u32) << 8 | self.dom[k] as u32);
        self.dom[k] = new;
        for d in 0..4 {
            let n = nb(k, d);
            if !self.queued[n] {
                self.queued[n] = true;
                self.stack.push(n as u32);
            }
        }
    }

    /// drop tiles that no tile of a neighbor can agree with until nothing
    /// changes
    fn propagate(&mut self) -> bool {
        while let Some(k) = self.stack.pop() {
            let k = k as usize;
            self.queued[k] = false;

            let mut new = self.dom[k];
            for d in 0..4 {
                let (nd, o) = (self.dom[nb(k, d)], OPPOSITE[d]);
                new &= (CONNECTS[d] * (nd & CONNECTS[o] != 0) as u8)
                    | (AVOIDS[d] * (nd & AVOIDS[o] != 0) as u8);
            }
            if new != self.dom[k] {
                if new == 0 {
                    for n in self.stack.drain(..) {
                        self.queued[n as usize] = false;
                    }
                    return false;
                }
                self.set(k, new);
            }
        }
        true
    }

    fn find(&self, mut x: usize) -> usize {
        while self.parent[x] as usize != x {
            x = self.parent[x] as usize;
        }
        x
    }

    /// join two cells. False if that closes a loop which doesn't contain every trace cell.
    fn union(&mut self, a: usize, b: usize) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return self.size[ra] == self.total;
        }
        let (big, small) = if self.size[ra] >= self.size[rb] {
            (ra, rb)
        } else {
            (rb, ra)
        };
        self.parent[small] = big as u32;
        self.size[big] += self.size[small];
        self.undo.push(small as u32);
        true
    }

    /// if cell `k` now has a single tile, add its edges to the union-find (once per edge: it is
    /// added by whichever end is finalized second).
    fn finalize(&mut self, k: usize) -> bool {
        if !is_single(self.dom[k]) || self.done[k] {
            return true;
        }
        self.done[k] = true;
        self.done_list.push(k as u32);
        let connects = TILES[self.dom[k].trailing_zeros() as usize].1;
        for d in 0..4 {
            let n = nb(k, d);
            if connects & DIRS[d] != 0 && self.done[n] && !self.union(k, n) {
                return false;
            }
        }
        true
    }

    /// restrict cell `k` to one tile and follow all consequences
    fn assign(&mut self, k: usize, tile: u8) -> bool {
        let from = self.trail.len();
        self.set(k, tile);
        self.propagate()
            && (from..self.trail.len()).all(|t| self.finalize((self.trail[t] >> 8) as usize))
    }

    /// fill in every damaged trace so all traces form one circuit
    ///
    /// arc consistency is re-established after every guess. Assumes the input has a solution,
    /// so only guesses can fail: the starting propagation and finalization are never checked.
    fn solve(&mut self) {
        self.total = cells().filter(|&k| self.dom[k] != OBSTRUCTION).count() as u32;
        self.parent = (0..PLEN as u32).collect();
        self.size = vec![1; PLEN];
        self.undo = Vec::with_capacity(PLEN);
        self.done = vec![false; PLEN];
        self.done_list = Vec::with_capacity(GRID_SIZE * GRID_SIZE);
        self.propagate();
        self.trail.clear();
        for k in cells() {
            self.finalize(k);
        }

        let mut frames: Vec<Frame> = Vec::new();
        let mut from = 0;
        while let Some(k) = self.dom[from..]
            .iter()
            .position(|&d| !is_single(d))
            .map(|p| from + p)
        {
            frames.push(Frame {
                cell: k,
                untried: self.dom[k],
                mark: self.mark(),
            });
            // try the next tile of the newest guess, backtrack when no tiles left to guess
            loop {
                let f = frames.last_mut().expect("input has a solution");
                let (cell, mark, untried) = (f.cell, f.mark, f.untried);
                self.rollback(mark);
                if untried == 0 {
                    frames.pop();
                    continue;
                }
                let tile = untried & untried.wrapping_neg(); // lowest remaining tile
                f.untried ^= tile;
                if self.assign(cell, tile) {
                    from = cell;
                    break;
                }
            }
        }
    }

    fn cost(&self) -> u64 {
        cells()
            .filter(|&k| is_single(self.dom[k]))
            .map(|k| {
                let (i, j) = ((k / W - 1) as u64, (k % W - 1) as u64);
                TILES[self.dom[k].trailing_zeros() as usize].2 * (1 + i + j * 1000)
            })
            .sum()
    }
}

fn parse(bytes: &[u8]) -> Board {
    let mut b = Board {
        dom: vec![OBSTRUCTION; PLEN],
        stack: Vec::with_capacity(PLEN),
        queued: vec![true; PLEN],
        trail: Vec::with_capacity(8 * GRID_SIZE * GRID_SIZE),
        parent: Vec::new(),
        size: Vec::new(),
        undo: Vec::new(),
        done: Vec::new(),
        done_list: Vec::new(),
        total: 0,
    };
    for i in 0..GRID_SIZE {
        let row = &bytes[i * (GRID_SIZE + 1)..][..GRID_SIZE];
        let start = (i + 1) * W + 1;
        for (cell, &byte) in b.dom[start..start + GRID_SIZE].iter_mut().zip(row) {
            *cell = DOM_OF[byte as usize];
        }
        b.stack.extend((start..start + GRID_SIZE).map(|k| k as u32));
    }
    b
}

fn part1(bytes: &[u8]) -> u64 {
    let mut board = parse(bytes);
    board.propagate();
    board.cost()
}

fn part2(bytes: &[u8]) -> u64 {
    let mut board = parse(bytes);
    board.solve();
    board.cost()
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
