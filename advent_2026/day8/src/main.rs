use std::{error::Error, fs};

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Debug, Clone)]
struct Seed {
    seed: String,
    pswd_start: usize,
    pswd_len: usize,
}

impl Seed {
    fn from_file(path: &str) -> Result<Self, Box<dyn Error>> {
        let fs = fs::read_to_string(path)?;
        let mut lines = fs.lines();

        let seed = lines.next().unwrap().split(' ').nth(1).unwrap().to_string();
        let pswd_start = lines.next().unwrap().split(' ').nth(2).unwrap().parse()?;
        let pswd_len = lines.next().unwrap().split(' ').nth(2).unwrap().parse()?;

        Ok(Self {
            seed,
            pswd_start,
            pswd_len,
        })
    }
}

fn check_letter(index: usize, seed: &Seed) -> char {
    let mut test_index = seed.pswd_start + index - 1;
    let len = seed.seed.len();

    loop {
        if test_index < len {
            return seed.seed.chars().nth(test_index).unwrap();
        }

        let step =
            ((f64::sqrt(1.0 + 8.0 * (test_index + 1 - len) as f64) - 1.0) / 2.0).ceil() as usize;
        let step_len = len + (step * (step + 1)) / 2;

        test_index = step + (step_len - 1 - test_index) - 1;
    }
}

fn main() {
    let mut seed = Seed::from_file(INPUT).unwrap();

    let solution_1 = String::from_iter((0..seed.pswd_len).map(|i| check_letter(i, &seed)));
    println!("task1: {solution_1}");

    seed.pswd_start += 100_000_000_000_000;

    let solution_2 = String::from_iter((0..seed.pswd_len).map(|i| check_letter(i, &seed)));
    println!("task2: {solution_2}");
}
