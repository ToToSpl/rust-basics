use std::{collections::HashSet, fs};

use regex::Regex;

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

fn to_digits(mut num: usize) -> Vec<usize> {
    if num == 0 {
        return vec![0];
    }

    let mut out = Vec::new();

    while num > 0 {
        out.push(num % 10);
        num /= 10;
    }

    out
}

fn from_digits(digits: &[usize]) -> usize {
    let mut out = 0;

    for d in digits.iter().rev() {
        out = 10 * out + d;
    }

    out
}

fn to_octal(input: usize) -> usize {
    let mut out = Vec::new();

    let mut rem = input;
    while rem != 0 {
        out.push(rem % 8);
        rem /= 8;
    }

    from_digits(&out)
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Action {
    Stop,                  // custom action to stop
    Append(usize),         // [A]
    Multiply(usize),       // [*A]
    Divide(usize),         // [/A]
    Replace(usize, usize), // [A->B]
    Oct,                   // [oct]
    Bksp,                  // [bksp]
}

impl TryFrom<&str> for Action {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.contains("[oct]") {
            return Ok(Action::Oct);
        }

        if value.contains("[bksp]") {
            return Ok(Action::Bksp);
        }

        let re = Regex::new(r"^\[(?:(?<star>\*)|(?<slash>/))?(?<a>\d+)(?:->(?<b>\d+))?\]").unwrap();

        let caps = re
            .captures(value)
            .ok_or(format!("could not parse {value}"))?;

        let a = caps
            .name("a")
            .ok_or(format!("could not parse {value}"))?
            .as_str()
            .parse::<usize>()
            .map_err(|e| format!("could not parse {value}\t{e}"))?;

        if let Some(b) = caps.name("b") {
            let b = b
                .as_str()
                .parse::<usize>()
                .map_err(|e| format!("could not parse {value}\t{e}"))?;
            return Ok(Action::Replace(a, b));
        }

        if caps.name("star").is_some() {
            return Ok(Action::Multiply(a));
        }

        if caps.name("slash").is_some() {
            return Ok(Action::Divide(a));
        }

        Ok(Action::Append(a))
    }
}

impl Action {
    fn apply(&self, input: usize) -> Option<usize> {
        use Action::*;
        match self {
            Stop => None,
            Append(a) => Some(input * 10 + a),
            Multiply(m) => Some(input * m),
            Divide(d) => Some(input / d),
            Replace(a, b) => {
                let digits: Vec<_> = to_digits(input)
                    .into_iter()
                    .map(|d| if d == *a { *b } else { d })
                    .collect();
                Some(from_digits(&digits))
            }
            Oct => Some(to_octal(input)),
            Bksp => Some(from_digits(
                &to_digits(input).into_iter().skip(1).collect::<Vec<_>>(),
            )),
        }
    }
}

fn task1() {
    let mut actions: Vec<Action> = fs::read_to_string(INPUT)
        .unwrap()
        .split(' ')
        .map(|s| s.try_into().unwrap())
        .collect();

    actions.push(Action::Stop);

    let mut unique_nums: HashSet<usize> = HashSet::new();

    let mut finish = |comb: &[Action; 3]| {
        let num = comb
            .iter()
            .filter(|a| !matches!(a, Action::Stop))
            .fold(0usize, |a, b| b.apply(a).unwrap());

        unique_nums.insert(num);
    };

    for &x in &actions {
        let mut comb = [x, Action::Stop, Action::Stop];
        if x == Action::Stop {
            finish(&comb);
        }
        for &y in &actions {
            comb[1] = y;
            if y == Action::Stop {
                finish(&comb);
            }
            for &z in &actions {
                comb[2] = z;
                if z == Action::Stop {
                    finish(&comb);
                }
                finish(&comb);
            }
        }
    }

    let mut s = 0;
    for n in unique_nums {
        s += n;
    }

    println!("task1: {s}");
}

fn comb_recur(
    available_actions: &Vec<Action>,
    map: &mut HashSet<usize>,
    new_action: Action,
    number: usize,
) {
    let Some(new_num) = new_action.apply(number) else {
        return;
    };

    if new_num > 9999 {
        return;
    }

    if map.contains(&new_num) {
        return;
    }

    map.insert(new_num);

    for a in available_actions {
        comb_recur(available_actions, map, *a, new_num);
    }
}

fn task2() {
    let mut actions: Vec<Action> = fs::read_to_string(INPUT)
        .unwrap()
        .split(' ')
        .map(|s| s.try_into().unwrap())
        .collect();

    actions.push(Action::Stop);

    let mut map: HashSet<usize> = HashSet::new();

    for a in &actions {
        comb_recur(&actions, &mut map, *a, 0);
    }

    let sum: usize = map.iter().sum();

    println!("task2: {sum}");
}

fn main() {
    task1();
    task2();
}
