use std::fs;

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Clone, Copy, Debug)]
enum Operation {
    Add(i64),
    Sub(i64),
}

impl Operation {
    fn perform(&self, acc: i64) -> i64 {
        match self {
            Operation::Add(x) => i64::saturating_add(acc, *x),
            Operation::Sub(x) => i64::saturating_sub(*x, acc),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Condition {
    GreaterThan(i64),
    LessThan(i64),
}

impl Condition {
    fn check(&self, acc: i64) -> bool {
        match self {
            Condition::GreaterThan(o) => acc > *o,
            Condition::LessThan(o) => acc < *o,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Instruction {
    op: Operation,
    cond: Option<Condition>,
}

impl Instruction {
    fn execute(&self, acc: i64) -> i64 {
        if let Some(c) = self.cond {
            if c.check(acc) {
                self.op.perform(acc)
            } else {
                acc
            }
        } else {
            self.op.perform(acc)
        }
    }

    fn from_line(line: &str) -> Self {
        let (_, s) = line.split_at(6);

        let sv: Vec<_> = s.split(' ').collect();

        let op = if sv[0] == "acc" {
            Operation::Add(sv[2].parse().unwrap())
        } else {
            Operation::Sub(sv[0].parse().unwrap())
        };

        let cond = if sv.len() < 4 {
            None
        } else {
            if sv[5] == "<" {
                Some(Condition::LessThan(sv[6].parse().unwrap()))
            } else {
                Some(Condition::GreaterThan(sv[6].parse().unwrap()))
            }
        };

        Self { op, cond }
    }
}

fn task1() {
    let instr: Vec<_> = fs::read_to_string(INPUT)
        .unwrap()
        .lines()
        .map(Instruction::from_line)
        .collect();

    let mut acc = 2026i64;

    for i in instr {
        acc = i.execute(acc);
    }

    println!("task1: {acc}");
}

fn task2() {
    let instr: Vec<_> = fs::read_to_string(INPUT)
        .unwrap()
        .lines()
        .map(Instruction::from_line)
        .collect();

    let mut ranges: Vec<(i64, i64)> = vec![(i64::MIN, i64::MAX)];

    for i in instr {
        if let Some(c) = i.cond {
            let mut new_ranges = Vec::new();

            for r in &mut ranges {
                match c {
                    Condition::GreaterThan(o) => {
                        if r.0 <= o && r.1 > o {
                            let a = (r.0, o);
                            let b = (o + 1, r.1);

                            *r = a;
                            new_ranges.push(b);
                        }
                    }
                    Condition::LessThan(o) => {
                        if r.0 < o && r.1 >= o {
                            let a = (r.0, o - 1);
                            let b = (o, r.1);

                            *r = a;
                            new_ranges.push(b);
                        }
                    }
                }
            }

            ranges.append(&mut new_ranges);
        }

        for r in &mut ranges {
            let a = i.execute(r.0);
            let b = i.execute(r.1);

            if a < b {
                *r = (a, b);
            } else {
                *r = (b, a);
            }
        }
    }

    // println!("{ranges:?}");

    let count = ranges
        .iter()
        .filter(|&(a, b)| *a <= 2026 && *b >= 2026)
        .count();

    println!("task2: {}", count);
}

fn main() {
    task1();
    task2();
}
