use std::env;
use std::io::{self, BufRead};

fn char_at(index: u64, seed: &[u8]) -> char {
    let mut index = index;
    let seed_len = seed.len() as u64;
    while index >= seed_len {
        let k = index - seed_len;
        // Find the max step where the step's start offset is smaller than `k`.
        //
        // k = 0    -> step 1
        // k = 1..2 -> step 2
        // k = 3..5 -> step 3
        // k = 6..9 -> step 4
        // ...
        //
        // The step's start offset is the triangular number.
        //
        // step * (step - 1) / 2 <= k
        // ->   (2 * step - 1)^2 <= 8 * k + 1
        // ->               step <= (sqrt(8 * k + 1) + 1) / 2
        let step = ((8 * k + 1).isqrt() + 1) / 2;
        let offset = k - step * (step - 1) / 2;
        index = /*start:*/ (step - 1) + /*offset:*/ (step - 1 - offset);
    }
    seed[index as usize] as _
}

fn parse(mut lines: impl Iterator<Item = String>, offset: u64) -> Option<(Vec<u8>, u64, u64)> {
    let seed = lines.next()?.strip_prefix("Seed: ")?.as_bytes().to_vec();
    let start: u64 = lines.next()?.strip_prefix("Password start: ")?.parse().ok()?;
    let len = lines.next()?.strip_prefix("Password length: ")?.parse().ok()?;
    Some((seed, start + offset - 1, len))
}

fn solve(lines: impl Iterator<Item = String>, start_offset: u64) -> String {
    let (seed, start, len) = parse(lines, start_offset).unwrap();
    (0..len).into_iter().map(|offset| char_at(start + offset, &seed)).collect()
}

fn part1(lines: impl Iterator<Item = String>) {
    println!("{}", solve(lines, 0));
}

fn part2(lines: impl Iterator<Item = String>) {
    println!("{}", solve(lines, 100000000000000));
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
