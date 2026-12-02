use std::fs;

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    fn distance(&self, other: &Self) -> usize {
        let a = *self as usize;
        let b = *other as usize;

        if a == b {
            6
        } else if a < b {
            b - a
        } else {
            6 - (a - b)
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

fn calculate_distance(colors: &[Color]) -> usize {
    colors.windows(2).map(|arr| arr[0].distance(&arr[1])).sum()
}

fn task1() {
    let mut colors = vec![Color::Red];

    fs::read_to_string(INPUT)
        .unwrap()
        .chars()
        .map_while(|c| c.try_into().ok())
        .for_each(|c| colors.push(c));

    println!("task1: {}", calculate_distance(&colors));
}

fn task2() {
    let mut colors_to_sort: Vec<Option<Color>> = fs::read_to_string(INPUT)
        .unwrap()
        .chars()
        .map_while(|c| c.try_into().ok())
        .map(Some)
        .collect();

    let mut current_col = Color::Red;
    let mut colors = vec![Color::Red];

    while let Some((i, &m)) = colors_to_sort
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.as_ref().map(|c| (i, c)))
        .max_by_key(|(_, c)| current_col.distance(c))
    {
        colors_to_sort[i].take();
        colors.push(m);
        current_col = m;
    }

    println!("task2: {}", calculate_distance(&colors));
}

fn main() {
    task1();
    task2();
}
