use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::io::{self, BufRead};

fn parse_region(
    lines: impl Iterator<Item = String>,
) -> Option<(Vec<Vec<u8>>, Vec<(i32, i32)>, HashSet<(i32, i32)>)> {
    let mut region = vec![];
    let mut robots = vec![];
    let mut goals = HashSet::new();
    for (y, line) in lines.enumerate() {
        if line.is_empty() {
            break;
        }
        let mut line = line.into_bytes();
        for (x, b) in line.iter_mut().enumerate() {
            match *b {
                b'@' => {
                    robots.push((x as _, y as _));
                    *b = b'.';
                }
                b'S' => {
                    goals.insert((x as _, y as _));
                    *b = b'.';
                }
                _ => {}
            }
        }
        region.push(line);
    }
    (!region.is_empty()).then_some((region, robots, goals))
}

fn shortest_steps((x, y): (i32, i32), region: &Vec<Vec<u8>>, goals: &HashSet<(i32, i32)>) -> u32 {
    let mut q = VecDeque::from([(x, y, 0)]);
    let mut visit = HashSet::new();
    while let Some((x, y, dist)) = q.pop_front() {
        if goals.contains(&(x, y)) {
            return dist;
        }
        visit.insert((x, y));
        let dist = dist + 1;
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let (x, y) = (x + dx, y + dy);
            if region[y as usize][x as usize] == b'.' && !visit.contains(&(x, y)) {
                q.push_back((x, y, dist));
            }
        }
    }
    panic!("robot unreachable")
}

fn part1(mut lines: impl Iterator<Item = String>) {
    let mut answer = 1u64;
    while let Some((region, robots, goals)) = parse_region(&mut lines) {
        let steps: u32 = robots.into_iter().map(|r| shortest_steps(r, &region, &goals)).sum();
        answer *= steps as u64;
    }
    println!("{answer}");
}

fn part2(mut lines: impl Iterator<Item = String>) {
    let mut answer = 1u64;
    while let Some((region, robots, goals)) = parse_region(&mut lines) {
        let mut dist_caches = vec![];
        let min_limit = robots
            .iter()
            .map(|&robot| {
                let steps = shortest_steps(robot, &region, &goals);
                dist_caches.push(HashMap::from([(robot, steps)]));
                steps
            })
            .max()
            .unwrap();

        'limits: for limit in min_limit.. {
            let mut visit: HashSet<_> = HashSet::new();
            let mut q = VecDeque::from([(robots.clone(), 0u32)]);
            while let Some((robots, dist)) = q.pop_front() {
                if robots.iter().all(|pos| goals.contains(pos)) {
                    answer *= dist as u64;
                    break 'limits;
                }
                let dist = dist + 1;
                if dist > limit {
                    visit.insert(robots);
                    continue;
                }
                for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                    let next: Vec<_> = robots
                        .iter()
                        .map(|&(x, y)| {
                            let (nx, ny) = (x + dx, y + dy);
                            if region[ny as usize][nx as usize] == b'.' { (nx, ny) } else { (x, y) }
                        })
                        .collect();
                    if next != robots
                        && !visit.contains(&next)
                        && next.iter().zip(&mut dist_caches).all(|(&robot, dist_cache)| {
                            let steps = *dist_cache
                                .entry(robot)
                                .or_insert_with(|| shortest_steps(robot, &region, &goals));
                            return dist + steps <= limit;
                        })
                    {
                        visit.insert(next.clone());
                        q.push_back((next, dist));
                    }
                }
            }
        }
    }
    println!("{answer}");
}

fn main() {
    let lines = io::stdin().lock().lines().map(Result::unwrap);
    match env::args().nth(1).as_deref() {
        Some("1") => part1(lines),
        Some("2") => part2(lines),
        x => panic!("invalid argument: {x:?}"),
    }
}
