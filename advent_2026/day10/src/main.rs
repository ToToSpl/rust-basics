use rayon::prelude::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fs,
};

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Debug, Clone, Default)]
struct Region {
    obstruction_map: Vec<Vec<bool>>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

fn load_regions(input: &str) -> Vec<Region> {
    let mut regions = Vec::new();

    let mut region = Region::default();
    let mut start_region_index = 0;

    for (i, l) in fs::read_to_string(input).unwrap().lines().enumerate() {
        if l.is_empty() {
            regions.push(region);
            region = Region::default();
            start_region_index = i + 1;
            continue;
        }

        let mut line = Vec::new();
        for (j, c) in l.chars().enumerate() {
            match c {
                '.' => line.push(false),
                '#' => line.push(true),
                '@' => {
                    line.push(false);
                    region.robots.push((i - start_region_index, j));
                }
                'S' => {
                    line.push(false);
                    region.shelters.push((i - start_region_index, j));
                }
                t => panic!("unnexpected token {t}"),
            }
        }
        region.obstruction_map.push(line);
    }

    regions.push(region);

    regions
}

fn path_search(start: (usize, usize), end: (usize, usize), map: &[Vec<bool>]) -> Option<usize> {
    let mut next_dir: VecDeque<(usize, (usize, usize))> = VecDeque::new();
    next_dir.push_back((0, start));

    let mut discovered = vec![vec![false; map[0].len()]; map.len()];

    while let Some((depth, (i, j))) = next_dir.pop_front() {
        if discovered[i][j] || map[i][j] {
            continue;
        }

        if end.0 == i && end.1 == j {
            return Some(depth);
        }

        discovered[i][j] = true;

        next_dir.push_back((depth + 1, (i + 1, j)));
        next_dir.push_back((depth + 1, (i - 1, j)));
        next_dir.push_back((depth + 1, (i, j + 1)));
        next_dir.push_back((depth + 1, (i, j - 1)));
    }

    None
}

fn distance_to_target(curr_robots: &[(usize, usize)], shelters: &[(usize, usize)]) -> usize {
    curr_robots
        .iter()
        .zip(shelters)
        .map(|((r_i, r_j), &(s_i, s_j))| r_i.abs_diff(s_i) + r_j.abs_diff(s_j))
        .max()
        .unwrap()
}

fn broadcast_search(
    robots: &[(usize, usize)],
    shelters: &[(usize, usize)],
    map: &[Vec<bool>],
) -> usize {
    let f = |rs: &[(usize, usize)], d: usize| distance_to_target(rs, shelters) + d;

    type BinaryHeapType = Reverse<(usize, usize, Vec<(usize, usize)>)>;
    let mut next_robots: BinaryHeap<BinaryHeapType> = BinaryHeap::new();
    next_robots.push(Reverse((f(robots, 0), 0, robots.to_owned())));

    let mut best_distance: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();
    best_distance.insert(robots.to_owned(), 0);

    while let Some(Reverse((_, distance, curr_robots))) = next_robots.pop() {
        if let Some(&d) = best_distance.get(&curr_robots)
            && d < distance
        {
            continue;
        }

        if curr_robots
            .iter()
            .zip(shelters)
            .all(|(r, s)| r.0 == s.0 && r.1 == s.1)
        {
            return distance;
        }

        for (i, j) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let nr: Vec<(usize, usize)> = curr_robots
                .iter()
                .map(|&r| {
                    let next_coord = ((r.0 as i64 + i) as usize, (r.1 as i64 + j) as usize);
                    if map[next_coord.0][next_coord.1] {
                        r
                    } else {
                        next_coord
                    }
                })
                .collect();

            if let Some(&d) = best_distance.get(&nr) {
                if d > distance + 1 {
                    next_robots.push(Reverse((f(&nr, distance + 1), distance + 1, nr.clone())));
                    *best_distance.get_mut(&nr).unwrap() = distance + 1;
                }
            } else {
                next_robots.push(Reverse((f(&nr, distance + 1), distance + 1, nr.clone())));
                best_distance.insert(nr, distance + 1);
            }
        }
    }

    panic!("route not found");
}

fn task1() {
    let product: usize = load_regions(INPUT)
        .iter()
        .map(|region| {
            region
                .robots
                .iter()
                .map(|&robot| {
                    region
                        .shelters
                        .iter()
                        .filter_map(|&end| path_search(robot, end, &region.obstruction_map))
                        .next()
                        .unwrap()
                })
                .sum::<usize>()
        })
        .product();

    println!("task1: {}", product);
}

fn task2() {
    let product: usize = load_regions(INPUT)
        .par_iter()
        .map(|r| broadcast_search(&r.robots, &r.shelters, &r.obstruction_map))
        .product();

    println!("task2: {}", product);
}

fn main() {
    task1();
    task2();
}
