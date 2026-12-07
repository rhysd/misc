use std::collections::{HashMap, HashSet};
use std::env;
use std::io::{self, BufRead};

struct Equation<'a> {
    coeffs: HashMap<&'a str, i32>,
    rhs: (i32, i32),
}

impl<'a> Equation<'a> {
    fn parse(line: &'a str) -> Self {
        let (name, rule) = line.split_once(" is ").unwrap();
        let name = name.trim();
        let coords = |s: &str| {
            let (x, y) = s.split_once(',').unwrap();
            (x.trim().parse().unwrap(), y.trim().parse().unwrap())
        };

        let (terms, rhs) = if let Some(pos) = rule.strip_prefix("at ") {
            (vec![(name, 1)], coords(pos))
        } else if let Some(pair) = rule.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").unwrap();
            (vec![(name, 2), (a.trim(), -1), (b.trim(), -1)], (0, 0))
        } else {
            let (offset, from) = rule.split_once(" from ").unwrap();
            (vec![(name, 1), (from.trim(), -1)], coords(offset))
        };

        let mut coeffs = HashMap::new();
        for (name, coeff) in terms {
            *coeffs.entry(name).or_insert(0) += coeff;
        }
        coeffs.retain(|_, coeff| *coeff != 0);

        Self { coeffs, rhs }
    }

    fn eliminate(&mut self, var: &str, pivot: &Self) {
        let Some(&a) = self.coeffs.get(var) else {
            return;
        };
        let b = pivot.coeffs[var];
        let common = gcd(a, b);
        let (a, b) = (a / common, b / common);

        // b * self - a * pivot cancels the variable.
        for value in self.coeffs.values_mut() {
            *value *= b;
        }
        for (&name, &value) in &pivot.coeffs {
            *self.coeffs.entry(name).or_insert(0) -= a * value;
        }
        self.coeffs.retain(|_, coefficient| *coefficient != 0);
        self.rhs = (b * self.rhs.0 - a * pivot.rhs.0, b * self.rhs.1 - a * pivot.rhs.1);

        let common = self.coeffs.values().copied().fold(gcd(self.rhs.0, self.rhs.1), gcd);
        if common > 1 {
            for value in self.coeffs.values_mut() {
                *value /= common;
            }
            self.rhs = (self.rhs.0 / common, self.rhs.1 / common);
        }
    }
}

fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

fn solve(lines: impl Iterator<Item = String>, target: &str) -> Option<(i32, i32)> {
    let lines: Vec<_> = lines.collect();
    let mut eqs: Vec<_> = lines.iter().map(|line| Equation::parse(line)).collect();
    let vars: HashSet<_> = eqs
        .iter()
        .flat_map(|eq| eq.coeffs.keys().copied())
        .filter(|&name| name != target)
        .collect();

    for var in vars {
        if let Some(index) = eqs.iter().position(|eq| eq.coeffs.contains_key(var)) {
            let pivot = eqs.swap_remove(index);
            for eq in &mut eqs {
                eq.eliminate(var, &pivot);
            }
        }
    }

    let eq = eqs.iter().find(|eq| eq.coeffs.contains_key(target))?;
    let coeff = eq.coeffs[target];

    let (x, y) = eq.rhs;
    if x % coeff != 0 || y % coeff != 0 {
        return None; // The result is not integers.
    }

    Some((x / coeff, y / coeff))
}

fn part1(lines: impl Iterator<Item = String>) {
    let (x, y) = solve(lines, "SHOVEL").unwrap();
    println!("{x},{y}");
}

fn part2(lines: impl Iterator<Item = String>) {
    let (x, y) = solve(lines, "X").unwrap();
    println!("{x},{y}");
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
