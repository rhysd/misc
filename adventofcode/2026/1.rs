use std::env;
use std::io::{self, BufRead};

fn part1(lines: impl Iterator<Item = String>) {
    todo!()
}

fn part2(lines: impl Iterator<Item = String>) {
    todo!()
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
