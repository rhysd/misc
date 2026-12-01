use std::collections::HashMap;
use std::env;
use std::io::{self, BufRead};

fn count_ids(lines: impl Iterator<Item = String>) -> Vec<(u32, u32)> {
    let mut ids: Vec<_> = lines
        .map(|l| l.parse().unwrap())
        .fold(HashMap::new(), |mut acc, i| {
            *acc.entry(i).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect();
    ids.sort_by_key(|(_, c)| *c); // XXX: `ids.select_nth_unstable_by_key` is better
    ids
}

fn part1(lines: impl Iterator<Item = String>) {
    let ids = count_ids(lines);
    let answer: u32 = ids[ids.len() - 3..].iter().map(|(id, _)| *id).product();
    println!("{answer:?}");
}

fn part2(lines: impl Iterator<Item = String>) {
    let ids = count_ids(lines);
    let answer: u32 = ids[..3].iter().map(|(id, _)| *id).product();
    println!("{answer:?}");
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
