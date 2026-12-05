use std::env;
use std::io::{self, BufRead};

fn solve(barcode: &[u8]) -> usize {
    let known: Vec<_> = barcode.iter().copied().enumerate().filter(|&(_, c)| c != b'?').collect();
    let mut insts = vec![b'?'; barcode.len()];

    for size in 1..barcode.len() {
        let printable = known.iter().all(|&(pos, color)| {
            let inst = insts[pos % size];
            if inst == b'?' {
                insts[pos % size] = color;
                true
            } else {
                inst == color
            }
        });

        if printable {
            return size;
        }

        insts[..size].fill(b'?');
    }

    barcode.len()
}

fn part1(lines: impl Iterator<Item = String>) {
    let total: usize = lines.map(|l| solve(l.as_bytes())).sum();
    println!("{total}");
}

fn part2(lines: impl Iterator<Item = String>) {
    let mut barcode = vec![];
    for line in lines {
        barcode.extend_from_slice(line.as_bytes());
    }
    println!("{}", solve(&barcode));
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
