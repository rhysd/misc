use std::collections::{HashMap, VecDeque, hash_map::Entry};
use std::env;
use std::io::{self, BufRead};

type Id = u32;

fn part1(lines: impl Iterator<Item = String>) {
    let mut edges = HashMap::<Id, Vec<Id>>::new();
    for line in lines {
        let (l, r) = line.split_once('-').unwrap();
        let l = l.parse().unwrap();
        let rs = r.split(',').map(|r| r.parse().unwrap()).collect();
        edges.insert(l, rs);
    }

    let mut counts = HashMap::<Id, u32>::new();
    while edges.len() > 1 {
        for (&l, rs) in &edges {
            *counts.entry(l).or_insert(0) += rs.len() as u32;
            for &r in rs {
                *counts.entry(r).or_insert(0) += 1;
            }
        }

        for (id, &count) in counts.iter() {
            if count < 4 {
                edges.remove(id);
            }
        }

        for rs in edges.values_mut() {
            rs.retain(|n| counts[n] >= 4);
        }

        counts.clear();
    }

    println!("{}", edges.into_iter().next().unwrap().0);
}

fn distances(edges: &HashMap<Id, Vec<Id>>, start: Id) -> HashMap<Id, i32> {
    let mut dists = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(id) = queue.pop_front() {
        let dist = dists[&id] + 1;
        for &id in &edges[&id] {
            if let Entry::Vacant(entry) = dists.entry(id) {
                entry.insert(dist);
                queue.push_back(id);
            }
        }
    }
    dists
}

fn part2(lines: impl Iterator<Item = String>) {
    let mut edges = HashMap::<Id, Vec<Id>>::new();
    for line in lines {
        let (l, rs) = line.split_once('-').unwrap();
        let l = l.parse().unwrap();
        for r in rs.split(',').map(|r| r.parse().unwrap()) {
            edges.entry(l).or_default().push(r);
            edges.entry(r).or_default().push(l);
        }
    }
    let edges = edges;

    let side = edges.len().isqrt() as i32;
    let mut corners = edges.iter().filter(|(_, ns)| ns.len() == 2).map(|(&id, _)| id);
    // Assume these two adjacent corners are at top-left and top-right.
    let topleft = distances(&edges, corners.next().unwrap());
    let topright = distances(&edges, corners.find(|id| topleft[id] == side - 1).unwrap());

    // Calculate (x,y) offsets from node ID=1.
    let [b, c, target] = [2, 3, 2026].map(|id| {
        let dl = topleft[&id] - topleft[&1];
        let dr = topright[&id] - topright[&1];
        ((dl + dr) / 2, (dl - dr) / 2)
    });

    // Find the correct flip/rotation.
    for swap in [false, true] {
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let orient = |(x, y)| {
                    let (x, y) = if swap { (y, x) } else { (x, y) };
                    (47 + sx * x, 30 + sy * y)
                };

                if orient(b) == (29, 59) && orient(c) == (56, 35) {
                    let (x, y) = orient(target);
                    println!("{x},{y}");
                    return;
                }
            }
        }
    }

    unreachable!("not found");
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
