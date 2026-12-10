use std::env;
use std::io::{self, BufRead};

const U: u8 = 0b1000;
const R: u8 = 0b0100;
const D: u8 = 0b0010;
const L: u8 = 0b0001;

const BLOCK: u8 = 0b0000;
const EMPTY: u8 = 0b1111;
const VERT: u8 = 0b1010;
const HORZ: u8 = 0b0101;
const BOTRIGHT: u8 = 0b0110;
const BOTLEFT: u8 = 0b0011;
const TOPRIGHT: u8 = 0b1100;
const TOPLEFT: u8 = 0b1001;

struct Board {
    tiles: Vec<Vec<u8>>,
    trace_count: usize,
}

impl Board {
    fn parse(lines: impl Iterator<Item = String>) -> Self {
        let tiles: Vec<Vec<_>> = lines
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '#' => BLOCK,
                        '.' => EMPTY,
                        '|' => VERT,
                        '-' => HORZ,
                        'F' => BOTRIGHT,
                        '7' => BOTLEFT,
                        'L' => TOPRIGHT,
                        'J' => TOPLEFT,
                        _ => unreachable!("unexpected cell {c:?}"),
                    })
                    .collect()
            })
            .collect();
        let trace_count = tiles.iter().flatten().filter(|&&tile| tile != BLOCK).count();
        Self { tiles, trace_count }
    }

    fn connections(&self, x: usize, y: usize) -> (u8, u8) {
        let mut required = 0;
        let mut possible = 0;
        for (x, y, dir, opposite) in [
            (x, y.wrapping_sub(1), U, D),
            (x + 1, y, R, L),
            (x, y + 1, D, U),
            (x.wrapping_sub(1), y, L, R),
        ] {
            if let Some(xs) = self.tiles.get(y)
                && let Some(&tile) = xs.get(x)
                && tile & opposite != 0
            {
                possible |= dir;
                if tile != EMPTY {
                    required |= dir;
                }
            }
        }
        (required, possible)
    }

    fn fill_settled(&mut self) {
        loop {
            let mut updated = false;

            for y in 0..self.tiles.len() {
                for x in 0..self.tiles[y].len() {
                    if self.tiles[y][x] != EMPTY {
                        continue;
                    }

                    let (required, possible) = self.connections(x, y);
                    let fit = if required.count_ones() == 2 {
                        required
                    } else if possible.count_ones() == 2 {
                        possible
                    } else {
                        continue;
                    };
                    self.tiles[y][x] = fit;
                    updated = true;
                }
            }

            if !updated {
                return;
            }
        }
    }

    fn loop_len(&self, start: (usize, usize)) -> Option<usize> {
        let (mut x, mut y) = start;
        let mut dir = [U, R, D, L].into_iter().find(|&dir| self.tiles[y][x] & dir != 0)?;
        let mut len = 1;
        loop {
            let (nx, ny, back) = match dir {
                U => (x, y.wrapping_sub(1), D),
                R => (x + 1, y, L),
                D => (x, y + 1, U),
                L => (x.wrapping_sub(1), y, R),
                _ => unreachable!(),
            };
            let &tile = self.tiles.get(ny)?.get(nx)?;
            if tile == EMPTY || tile & back == 0 {
                return None;
            }
            if (nx, ny) == start {
                return Some(len);
            }
            (x, y) = (nx, ny);
            dir = tile & !back;
            len += 1;
        }
    }

    fn try_fill_one_stroke(&mut self, start: (usize, usize), empties: &[(usize, usize)]) -> bool {
        let Some((&(x, y), rest)) = empties.split_first() else {
            return self.loop_len(start) == Some(self.trace_count);
        };

        let (required, possible) = self.connections(x, y);
        for candidate in [VERT, HORZ, BOTRIGHT, BOTLEFT, TOPRIGHT, TOPLEFT] {
            if candidate & required != required || candidate & possible != candidate {
                continue;
            }
            self.tiles[y][x] = candidate;
            // A newly closed loop cannot be connected to any remaining traces.
            if candidate == required
                && let Some(len) = self.loop_len((x, y))
                && len < self.trace_count
            {
                continue;
            }
            if self.try_fill_one_stroke(start, rest) {
                return true;
            }
        }
        self.tiles[y][x] = EMPTY;

        false
    }

    fn fill_one_stroke(&mut self) {
        let mut start = None;
        let mut empties = vec![];
        for (y, xs) in self.tiles.iter().enumerate() {
            for (x, &tile) in xs.iter().enumerate() {
                if tile != BLOCK {
                    start.get_or_insert((x, y));
                }
                if tile == EMPTY {
                    empties.push((x, y));
                }
            }
        }

        empties.reverse();
        assert!(self.try_fill_one_stroke(start.expect("no traces"), &empties));
    }

    fn microseconds(&self) -> usize {
        let mut total = 0;
        for (y, xs) in self.tiles.iter().enumerate() {
            for (x, &t) in xs.iter().enumerate() {
                let base = match t {
                    BLOCK => 0,
                    EMPTY => 0,
                    VERT => 2,
                    HORZ => 3,
                    BOTRIGHT => 5,
                    BOTLEFT => 7,
                    TOPRIGHT => 11,
                    TOPLEFT => 13,
                    _ => unreachable!(),
                };
                total += ((y + 1) + (x * 1000)) * base;
            }
        }
        total
    }
}

fn part1(lines: impl Iterator<Item = String>) {
    let mut board = Board::parse(lines);
    board.fill_settled();
    println!("{}", board.microseconds());
}

fn part2(lines: impl Iterator<Item = String>) {
    let mut board = Board::parse(lines);
    board.fill_settled();
    board.fill_one_stroke();
    println!("{}", board.microseconds());
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
