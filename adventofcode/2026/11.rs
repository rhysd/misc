use std::env;
use std::io::{self, BufRead};

#[derive(Clone, Copy, PartialEq)]
enum Cond {
    Gt(i64),
    Lt(i64),
    True,
}

impl Cond {
    fn parse(s: &str) -> Option<Self> {
        if let Some(s) = s.strip_prefix("acc > ") {
            Some(Self::Gt(s.parse().ok()?))
        } else if let Some(s) = s.strip_prefix("acc < ") {
            Some(Self::Lt(s.parse().ok()?))
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
enum Op {
    Add(i64),
    Sub(i64),
}

impl Op {
    fn parse(s: &str) -> Option<Self> {
        if let Some(s) = s.strip_prefix("acc + ") {
            Some(Self::Add(s.parse().ok()?))
        } else if let Some(s) = s.strip_suffix(" - acc") {
            Some(Self::Sub(s.parse().ok()?))
        } else {
            None
        }
    }
}

struct Insn {
    op: Op,
    cond: Cond,
}

impl Insn {
    fn parse(s: &str) -> Option<Self> {
        let s = s.strip_prefix("acc = ")?;
        let (op, cond) = if let Some((expr, cond)) = s.split_once(" if ") {
            (Op::parse(expr)?, Cond::parse(cond)?)
        } else {
            (Op::parse(s)?, Cond::True)
        };
        Some(Self { op, cond })
    }
}

fn part1(lines: impl Iterator<Item = String>) {
    let mut acc = 2026;
    for line in lines {
        let insn = Insn::parse(&line).unwrap();
        let cond = match insn.cond {
            Cond::Gt(rhs) => acc > rhs,
            Cond::Lt(rhs) => acc < rhs,
            Cond::True => true,
        };
        if cond {
            acc = match insn.op {
                Op::Add(rhs) => acc + rhs,
                Op::Sub(lhs) => lhs - acc,
            };
        }
    }
    println!("{acc}");
}

struct Range(i64, i64);

impl Range {
    fn new(lo: i64, hi: i64) -> Option<Self> {
        (lo <= hi).then(|| Self(lo, hi))
    }
}

fn solve2(acc: i64, insns: &[Insn]) -> u64 {
    let mut buf = vec![];
    let mut ranges = vec![Range(acc, acc)];
    for insn in insns.iter().rev() {
        buf.extend(ranges.iter().filter_map(|Range(lo, hi)| {
            let (lo, hi) = match insn.op {
                Op::Add(rhs) => (lo - rhs, hi - rhs),
                Op::Sub(lhs) => (lhs - hi, lhs - lo),
            };
            match insn.cond {
                Cond::Gt(rhs) => Range::new(lo.max(rhs + 1), hi),
                Cond::Lt(rhs) => Range::new(lo, hi.min(rhs - 1)),
                Cond::True => Some(Range(lo, hi)),
            }
        }));
        buf.extend(ranges.iter().filter_map(|&Range(lo, hi)| match insn.cond {
            Cond::Gt(rhs) => Range::new(lo, hi.min(rhs)),
            Cond::Lt(rhs) => Range::new(lo.max(rhs), hi),
            Cond::True => None,
        }));
        buf.sort_by_key(|r| r.0);

        ranges.clear();
        for Range(lo, hi) in buf.drain(..) {
            if let Some(last) = ranges.last_mut()
                && lo <= last.1 + 1
            {
                last.1 = last.1.max(hi);
            } else {
                ranges.push(Range(lo, hi));
            }
        }
    }

    ranges.into_iter().map(|Range(lo, hi)| (hi - lo + 1) as u64).sum()
}

fn part2(lines: impl Iterator<Item = String>) {
    let insns: Vec<_> = lines.map(|l| Insn::parse(&l).unwrap()).collect();
    let count = solve2(2026, &insns);
    println!("{count}");
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
