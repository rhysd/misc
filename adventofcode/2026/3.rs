use std::collections::HashSet;
use std::env;
use std::io::{self, BufRead};

fn read_trees(lines: impl Iterator<Item = String>) -> HashSet<(i32, i32)> {
    let mut trees = HashSet::new();
    for (y, line) in lines.enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((x as _, y as _));
            }
        }
    }
    trees
}

fn part1(lines: impl Iterator<Item = String>) {
    let trees = read_trees(lines);

    let mut squares = HashSet::new();
    for &(x1, y1) in trees.iter() {
        for &(x2, y2) in trees.iter() {
            if x1 == x2 || y1 == y2 || x1.abs_diff(x2) != y1.abs_diff(y2) {
                continue;
            }
            if trees.contains(&(x1, y2)) && trees.contains(&(x2, y1)) {
                let mut coords = [(x1, y1), (x2, y2), (x1, y2), (x2, y1)];
                coords.sort_unstable();
                squares.insert(coords);
            }
        }
    }

    println!("{}", squares.len());
}

fn part2(lines: impl Iterator<Item = String>) {
    fn rotate(p: (f64, f64), o: (f64, f64)) -> (f64, f64) {
        let dx = p.0 - o.0;
        let dy = p.1 - o.1;
        (o.0 + dy, o.1 - dx)
    }

    let trees = read_trees(lines);

    let mut squares = HashSet::new();
    for &(x1, y1) in trees.iter() {
        for &(x2, y2) in trees.iter() {
            if x1 == x2 && y1 == y2 {
                continue;
            }

            let (p3, p4) = {
                let p1 = (x1 as _, y1 as _);
                let p2 = (x2 as _, y2 as _);
                let c = ((p1.0 + p2.0) / 2.0, (p1.1 + p2.1) / 2.0);
                let (x3, y3) = rotate(p1, c);
                let (x4, y4) = rotate(p2, c);
                if [x3, y3, x4, y4].iter().any(|&f| f < 0.0 || f.trunc() != f) {
                    continue;
                }
                ((x3 as _, y3 as _), (x4 as _, y4 as _))
            };

            if trees.contains(&p3) && trees.contains(&p4) {
                let mut coords = [(x1, y1), (x2, y2), p3, p4];
                coords.sort_unstable();
                squares.insert(coords);
            }
        }
    }

    println!("{}", squares.len());
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
