use std::fs;

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl Color {}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Any),
            _ => Err(format!("wrong input \"{value}\"")),
        }
    }
}

fn check_barcode(code: &[Color]) -> usize {
    if code.iter().all(|&c| c == Color::Any) {
        return 1;
    }

    'outer: for i in 1..=code.len() {
        let mut subcode = vec![Color::Any; i];

        for (j, c) in code.iter().enumerate() {
            if *c == Color::Any {
                continue;
            }

            let sub_c = &mut subcode[j % i];

            if *sub_c == Color::Any {
                *sub_c = *c;
            }

            if *sub_c != *c {
                continue 'outer;
            }
        }

        return i;
    }

    unreachable!("subcode of len of code must match {code:?}");
}

fn task1() {
    let barcodes: Vec<Vec<Color>> = fs::read_to_string(INPUT)
        .unwrap()
        .lines()
        .map(|l| l.chars().map_while(|c| c.try_into().ok()).collect())
        .collect();

    let sub_codes: usize = barcodes.iter().map(|c| check_barcode(c)).sum();

    println!("task1: {sub_codes}");
}

fn task2() {
    let barcode: Vec<Color> = fs::read_to_string(INPUT)
        .unwrap()
        .lines()
        .flat_map(|l| l.chars().map_while(|c| c.try_into().ok()))
        .collect();

    let sub_code: usize = check_barcode(&barcode);

    println!("task2: {sub_code}");
}

fn main() {
    task1();
    task2();
}
