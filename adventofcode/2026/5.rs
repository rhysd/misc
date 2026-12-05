use std::collections::HashSet;
use std::env;
use std::io::{self, BufRead};

#[derive(Debug)]
enum Op {
    Append(u32),
    Mul(u32),
    Div(u32),
    Rep(u32, u32),
    Oct,
    Bksp,
}

impl Op {
    fn parse(s: &str) -> Option<Self> {
        let s = s.strip_prefix("[")?;
        let s = s.strip_suffix("]")?;

        if s == "oct" {
            Some(Self::Oct)
        } else if s == "bksp" {
            Some(Self::Bksp)
        } else if let Some(s) = s.strip_prefix("*") {
            Some(Self::Mul(s.parse().ok()?))
        } else if let Some(s) = s.strip_prefix("/") {
            Some(Self::Div(s.parse().ok()?))
        } else if let Some((l, r)) = s.split_once("->") {
            Some(Self::Rep(l.parse().ok()?, r.parse().ok()?))
        } else {
            Some(Self::Append(s.parse().ok()?))
        }
    }

    fn apply(&self, mut lhs: u32) -> u32 {
        match self {
            Self::Append(rhs) => lhs * 10 + *rhs,
            Self::Mul(rhs) => lhs * *rhs,
            Self::Div(rhs) => lhs / *rhs,
            Self::Rep(from, to) => {
                let mut v = 0;
                let mut pos = 1;
                loop {
                    let mut digit = lhs % 10;
                    if digit == *from {
                        digit = *to;
                    }
                    v += digit * pos;

                    lhs /= 10;
                    if lhs == 0 {
                        return v;
                    }

                    pos *= 10;
                }
            }
            Self::Oct => {
                let mut v = 0;
                let mut pos = 1;
                while lhs != 0 {
                    v += (lhs % 8) * pos;
                    lhs /= 8;
                    pos *= 10;
                }
                v
            }
            Self::Bksp => lhs / 10,
        }
    }
}

fn part1(mut lines: impl Iterator<Item = String>) {
    let ops: Vec<_> =
        lines.next().unwrap().split_ascii_whitespace().map(|s| Op::parse(s).unwrap()).collect();

    let mut nums = HashSet::from([0u32]);
    for op1 in &ops {
        nums.insert(op1.apply(0));
        for op2 in &ops {
            nums.insert(op2.apply(op1.apply(0)));
            for op3 in &ops {
                nums.insert(op3.apply(op2.apply(op1.apply(0))));
            }
        }
    }

    let total: u32 = nums.into_iter().sum();
    println!("{total}");
}

fn part2(mut lines: impl Iterator<Item = String>) {
    let ops: Vec<_> =
        lines.next().unwrap().split_ascii_whitespace().map(|s| Op::parse(s).unwrap()).collect();

    let mut visit = [false; 10000];
    let mut stack = vec![0];

    visit[0] = true;
    while let Some(v) = stack.pop() {
        for op in &ops {
            let v = op.apply(v);
            if v < 10000 && !visit[v as usize] {
                visit[v as usize] = true;
                stack.push(v);
            }
        }
    }

    let total: usize = visit.into_iter().enumerate().filter_map(|(v, b)| b.then_some(v)).sum();
    println!("{total}");
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
