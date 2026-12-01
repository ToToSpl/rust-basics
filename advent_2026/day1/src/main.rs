use std::{collections::HashMap, fs};

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

fn task1() {
    let mut common: HashMap<u64, u64> = HashMap::new();

    fs::read_to_string(INPUT).unwrap().lines().for_each(|s| {
        let num = s.parse::<u64>().unwrap();
        *common.entry(num).or_insert(1) += 1;
    });

    let mut three_common = [u64::MIN; 3];

    for t in &mut three_common {
        let m = *common.iter().max_by_key(|(_, s)| **s).unwrap().0;
        *t = m;
        common.remove(&m);
    }

    let product = three_common[0] * three_common[1] * three_common[2];

    println!("task1: {product}");
}

fn task2() {
    let mut common: HashMap<u64, u64> = HashMap::new();

    fs::read_to_string(INPUT).unwrap().lines().for_each(|s| {
        let num = s.parse::<u64>().unwrap();
        *common.entry(num).or_insert(1) += 1;
    });

    let mut three_common = [u64::MIN; 3];

    for t in &mut three_common {
        let m = *common.iter().min_by_key(|(_, s)| **s).unwrap().0;
        *t = m;
        common.remove(&m);
    }

    let product = three_common[0] * three_common[1] * three_common[2];

    println!("task2: {product}");
}

fn main() {
    task1();
    task2();
}
