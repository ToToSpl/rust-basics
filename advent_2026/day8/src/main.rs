use std::{collections::HashSet, error::Error, fs};

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Debug, Clone)]
struct Seed {
    seed: String,
    pswd_start: usize,
    pswd_len: usize,
}

impl Seed {
    fn from_file(path: &str, secure: bool) -> Result<Self, Box<dyn Error>> {
        let fs = fs::read_to_string(path)?;
        let mut lines = fs.lines();

        let seed = lines.next().unwrap().split(' ').nth(1).unwrap().to_string();
        let mut pswd_start = lines.next().unwrap().split(' ').nth(2).unwrap().parse()?;
        let pswd_len = lines.next().unwrap().split(' ').nth(2).unwrap().parse()?;

        if secure {
            pswd_start += 100_000_000_000_000;
        }

        Ok(Self {
            seed,
            pswd_start,
            pswd_len,
        })
    }
}

fn task1() {
    let seed = Seed::from_file(INPUT, false).unwrap();

    let mut long_seed: Vec<_> = seed.seed.clone().chars().collect();

    let mut index = 0;
    while long_seed.len() < seed.pswd_start + seed.pswd_len {
        let len = index + 1;

        for i in (0..len).rev() {
            long_seed.push(long_seed[index + i]);
        }

        index += 1;
    }

    let pswd = String::from_iter(
        long_seed
            .iter()
            .skip(seed.pswd_start - 1)
            .take(seed.pswd_len),
    );

    println!("task1: {}", pswd);
}

fn brute_check_letter(letter: char, index: usize, seed: &Seed) -> bool {
    let mut test_index = seed.pswd_start + index - 1;
    let len = seed.seed.len();

    loop {
        if test_index < len {
            return letter == seed.seed.chars().nth(test_index).unwrap();
        }

        let step =
            ((f64::sqrt(1.0 + 8.0 * (test_index + 1 - len) as f64) - 1.0) / 2.0).ceil() as usize;
        let step_len = len + (step * (step + 1)) / 2;

        test_index = step + (step_len - 1 - test_index) - 1;
    }
}

fn task2() {
    let seed = Seed::from_file(INPUT, true).unwrap();

    let letters: Vec<_> = HashSet::<_>::from_iter(seed.seed.chars())
        .iter()
        .cloned()
        .collect();

    let mut solution: Vec<char> = Vec::new();

    for i in 0..seed.pswd_len {
        for &l in &letters {
            if brute_check_letter(l, i, &seed) {
                solution.push(l);
                break;
            }
        }
    }

    let out = String::from_iter(solution.iter());

    println!("task2: {out}");
}

fn main() {
    task1();
    task2();
}
