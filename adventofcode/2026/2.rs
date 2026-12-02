use std::env;
use std::io::{self, BufRead};

fn distance(mut prog: Vec<char>) -> u32 {
    let mut pos = 1;
    let mut cur = prog.pop().unwrap();
    loop {
        for c in ['o', 'y', 'g', 'b', 'v', 'r'] {
            if cur == c {
                if let Some(p) = prog.pop() {
                    cur = p;
                } else {
                    return pos;
                }
            }
            pos += 1;
        }
    }
}

fn part1(mut lines: impl Iterator<Item = String>) {
    let prog = lines.next().unwrap().chars().rev().collect();
    println!("{}", distance(prog));
}

fn part2(mut lines: impl Iterator<Item = String>) {
    let mut prog: Vec<_> = lines.next().unwrap().chars().collect();
    prog.sort_unstable_by_key(|&c| match c {
        'r' => 5,
        'v' => 4,
        'b' => 3,
        'g' => 2,
        'y' => 1,
        'o' => 0,
        _ => unreachable!("unexpected char {c:?}"),
    });
    println!("{}", distance(prog));
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
