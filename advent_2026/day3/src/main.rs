use std::fs;

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

fn load_map() -> Vec<Vec<bool>> {
    fs::read_to_string(INPUT)
        .unwrap()
        .lines()
        .map(|l| {
            l.chars()
                .filter_map(|c| match c {
                    '#' => Some(true),
                    '.' => Some(false),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

fn task1() {
    let map = load_map();

    let h = map.len();
    let w = map[0].len();

    let mut count = 0;

    for s in 1..w.min(h) {
        for y in 0..h - s {
            for x in 0..w - s {
                if map[y][x] && map[y][x + s] && map[y + s][x] && map[y + s][x + s] {
                    count += 1;
                }
            }
        }
    }

    println!("task1: {count}");
}

fn task2() {
    let map = load_map();

    let h = map.len();
    let w = map[0].len();

    let mut count = 0;

    for s in 1..w.min(h) {
        for y in 0..h - s {
            for x in 0..w - s {
                for o in 0..s {
                    if map[y][x + o]
                        && map[y + o][x + s]
                        && map[y + s - o][x]
                        && map[y + s][x + s - o]
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("task2: {count}",);
}

fn main() {
    task1();
    task2();
}
