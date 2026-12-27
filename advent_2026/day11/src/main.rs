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

    // returns value that should be in acc to produce `new_acc` with this operation
    fn perform_rev(&self, new_acc: i64) -> i64 {
        match self {
            Operation::Add(x) => i64::saturating_sub(new_acc, *x),
            Operation::Sub(x) => i64::saturating_sub(*x, new_acc),
        }
    }

    fn perform_rev_range(&self, new_acc: (i64, i64)) -> (i64, i64) {
        let a = self.perform_rev(new_acc.0);
        let b = self.perform_rev(new_acc.1);

        if a < b { (a, b) } else { (b, a) }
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

    // first element in tuple is not affected range by condition
    #[expect(clippy::type_complexity)]
    fn splits_range(&self, acc: (i64, i64)) -> (Option<(i64, i64)>, Option<(i64, i64)>) {
        match self {
            Condition::GreaterThan(o) => {
                if acc.0 <= *o && acc.1 > *o {
                    (Some((acc.0, *o)), Some((*o + 1, acc.1)))
                } else if acc.0 > *o {
                    (None, Some(acc))
                } else {
                    (Some(acc), None)
                }
            }
            Condition::LessThan(o) => {
                if acc.0 < *o && acc.1 >= *o {
                    (Some((*o, acc.1)), Some((acc.0, *o - 1)))
                } else if acc.1 < *o {
                    (None, Some(acc))
                } else {
                    (Some(acc), None)
                }
            }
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

    #[expect(clippy::type_complexity)]
    fn execute_rev_range(&self, prev_acc: (i64, i64)) -> Option<((i64, i64), Option<(i64, i64)>)> {
        if let Some(c) = self.cond {
            let performed = self.op.perform_rev_range(prev_acc);

            match (c.splits_range(prev_acc), c.splits_range(performed)) {
                ((Some(p), _), (_, b)) => Some((p, b)),
                ((None, Some(_)), (_, Some(p))) => Some((p, None)),
                ((None, Some(_)), (Some(_), None)) => None,

                _c => panic!("should not occur {_c:?}"),
            }
        } else {
            Some((self.op.perform_rev_range(prev_acc), None))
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

fn merge_ranges(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    ranges.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));

    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(ranges.len());

    for (start, end) in ranges {
        match merged.last_mut() {
            Some(last) if start <= last.1 + 1 => {
                last.1 = last.1.max(end);
            }
            _ => merged.push((start, end)),
        }
    }

    merged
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

    let mut ranges = vec![(2026, 2026)];

    for ins in instr.into_iter().rev() {
        let mut to_remove = Vec::new();
        for i in 0..ranges.len() {
            if let Some((next, maybe_next)) = ins.execute_rev_range(ranges[i]) {
                ranges[i] = next;
                if let Some(p) = maybe_next {
                    ranges.push(p);
                }
            } else {
                to_remove.push(i);
            }
        }

        for (i, j) in to_remove.into_iter().enumerate() {
            ranges.remove(j - i);
        }

        ranges = merge_ranges(ranges);
    }

    let amount: i64 = ranges.iter().map(|(s, e)| e - s + 1).sum();

    println!("task2: {amount}");
}

fn main() {
    task1();
    task2();
}
