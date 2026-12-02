use std::{cmp::Ordering, collections::HashMap, fs};

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    fn distance(self, other: Self) -> usize {
        let a = self as usize;
        let b = other as usize;

        match a.cmp(&b) {
            Ordering::Equal => 6,
            Ordering::Less => b - a,
            Ordering::Greater => 6 - (a - b),
        }
    }
}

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
            _ => Err(format!("wrong input \"{value}\"")),
        }
    }
}

fn task1() {
    let mut colors = vec![Color::Red];

    fs::read_to_string(INPUT)
        .unwrap()
        .chars()
        .map_while(|c| c.try_into().ok())
        .for_each(|c| colors.push(c));

    let distance: usize = colors.windows(2).map(|arr| arr[0].distance(arr[1])).sum();

    println!("task1: {distance}");
}

fn task2() {
    let mut colors_bin: HashMap<Color, usize> = HashMap::new();
    fs::read_to_string(INPUT)
        .unwrap()
        .chars()
        .map_while(|c| c.try_into().ok())
        .for_each(|c| {
            *colors_bin.entry(c).or_insert(0) += 1;
        });

    let mut current_col = Color::Red;
    let mut distance: usize = 0;

    while let Some(furthest_next) = colors_bin
        .keys()
        .max_by_key(|c| current_col.distance(**c))
        .map(Color::to_owned)
    {
        let amount = colors_bin[&furthest_next];

        distance += current_col.distance(furthest_next) + amount.saturating_sub(1) * 6;

        colors_bin.remove(&furthest_next);
        current_col = furthest_next;
    }

    println!("task2: {distance}");
}

fn main() {
    task1();
    task2();
}
