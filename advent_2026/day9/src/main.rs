use std::fs;

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl TryFrom<char> for Trace {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::BottomRight),
            '7' => Ok(Self::BottomLeft),
            'L' => Ok(Self::TopRight),
            'J' => Ok(Self::TopLeft),
            _ => Err("wrong input".into()),
        }
    }
}

impl From<Trace> for char {
    fn from(value: Trace) -> Self {
        match value {
            Trace::Obstruction => '#',
            Trace::Damaged => '.',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::BottomRight => 'F',
            Trace::BottomLeft => '7',
            Trace::TopRight => 'L',
            Trace::TopLeft => 'J',
        }
    }
}

impl Trace {
    fn score(&self) -> usize {
        use Trace::*;
        match self {
            Obstruction | Damaged => 0,
            Vertical => 2,
            Horizontal => 3,
            BottomRight => 5,
            BottomLeft => 7,
            TopRight => 11,
            TopLeft => 13,
        }
    }

    fn next_coord(
        &self,
        i: usize,
        j: usize,
        prev_i: usize,
        prev_j: usize,
    ) -> Option<(usize, usize)> {
        use Trace::*;
        match self {
            Obstruction | Damaged => None,
            Vertical => {
                if i > prev_i {
                    Some((i + 1, j))
                } else {
                    Some((i - 1, j))
                }
            }
            Horizontal => {
                if j > prev_j {
                    Some((i, j + 1))
                } else {
                    Some((i, j - 1))
                }
            }
            BottomRight => {
                if prev_j > j {
                    Some((i + 1, j))
                } else {
                    Some((i, j + 1))
                }
            }
            BottomLeft => {
                if prev_j < j {
                    Some((i + 1, j))
                } else {
                    Some((i, j - 1))
                }
            }
            TopRight => {
                if prev_j > j {
                    Some((i - 1, j))
                } else {
                    Some((i, j + 1))
                }
            }
            TopLeft => {
                if prev_j < j {
                    Some((i - 1, j))
                } else {
                    Some((i, j - 1))
                }
            }
        }
    }

    fn directions(&self, i: usize, j: usize) -> Option<[(usize, usize); 2]> {
        use Trace::*;
        match self {
            Obstruction | Damaged => None,
            _ => {
                let a = self.next_coord(i, j, i, j).unwrap();
                let b = self.next_coord(i, j, a.0, a.1).unwrap();
                Some([a, b])
            }
        }
    }
}

fn can_be_placed(y: usize, x: usize, map: &[Vec<Trace>]) -> Vec<Trace> {
    use Trace::*;

    let bottom_check_strict = matches!(map[y + 1][x], Vertical | TopRight | TopLeft);
    let bottom_check = matches!(map[y + 1][x], Damaged) || bottom_check_strict;

    let top_check_strict = matches!(map[y - 1][x], Vertical | BottomRight | BottomLeft);
    let top_check = matches!(map[y - 1][x], Damaged) || top_check_strict;

    let left_check_strict = matches!(map[y][x - 1], Horizontal | BottomRight | TopRight);
    let left_check = matches!(map[y][x - 1], Damaged) | left_check_strict;

    let right_check_strict = matches!(map[y][x + 1], Horizontal | BottomLeft | TopLeft);
    let right_check = matches!(map[y][x + 1], Damaged) | right_check_strict;

    [
        Vertical,
        Horizontal,
        BottomRight,
        BottomLeft,
        TopRight,
        TopLeft,
    ]
    .into_iter()
    .filter(|t| match t {
        Vertical => bottom_check && top_check && !left_check_strict && !right_check_strict,
        Horizontal => left_check && right_check && !bottom_check_strict && !top_check_strict,
        BottomLeft => bottom_check && left_check && !top_check_strict && !right_check_strict,
        BottomRight => bottom_check && right_check && !top_check_strict && !left_check_strict,
        TopLeft => top_check && left_check && !bottom_check_strict && !right_check_strict,
        TopRight => top_check && right_check && !bottom_check_strict && !left_check_strict,
        Obstruction | Damaged => unreachable!("not in slice"),
    })
    .collect()
}

fn does_loop(i: usize, j: usize, map: &[Vec<Trace>]) -> bool {
    let mut prev_i = i;
    let mut prev_j = j;
    let mut curr_i = i;
    let mut curr_j = j;

    loop {
        let Some(dir) = map[curr_i][curr_j].next_coord(curr_i, curr_j, prev_i, prev_j) else {
            return false;
        };

        prev_i = curr_i;
        prev_j = curr_j;

        curr_i = dir.0;
        curr_j = dir.1;

        if curr_i == i && curr_j == j {
            break;
        }
    }

    true
}

fn all_filled(map: &[Vec<Trace>]) -> bool {
    map.iter()
        .all(|l| l.iter().all(|t| !matches!(t, Trace::Damaged)))
}

fn can_be_placed_extended(y: usize, x: usize, map: &[Vec<Trace>]) -> Vec<Trace> {
    let pos = can_be_placed(y, x, map);
    if pos.len() == 1 {
        return pos;
    }

    let mut pos_strict = Vec::new();

    for p in pos {
        let mut new_map = map.to_owned().clone();
        new_map[y][x] = p;

        for (i, j) in p.directions(y, x).unwrap() {
            let ppos = can_be_placed(i, j, &new_map);
            if ppos.len() == 1 {
                new_map[i][j] = ppos[0];
            }
        }

        if !(does_loop(y, x, &new_map) && !all_filled(&new_map)) {
            pos_strict.push(p);
        }
    }

    pos_strict
}

fn load_map(input: &str) -> Vec<Vec<Trace>> {
    let mut map = Vec::new();

    fs::read_to_string(input).unwrap().lines().for_each(|s| {
        let mut v = vec![Trace::Obstruction];

        for c in s.chars() {
            v.push(c.try_into().unwrap());
        }
        v.push(Trace::Obstruction);
        map.push(v);
    });

    let border = vec![Trace::Obstruction; map[0].len()];
    map.insert(0, border.clone());
    map.push(border);

    map
}

fn calc_score(map: &[Vec<Trace>]) -> usize {
    map.iter()
        .enumerate()
        .take(map.len() - 1)
        .skip(1)
        .map(|(i, l)| {
            l.iter()
                .enumerate()
                .take(map[0].len() - 1)
                .skip(1)
                .map(|(j, t)| (1 + (i - 1) + (j - 1) * 1000) * t.score())
                .sum::<usize>()
        })
        .sum()
}

fn main() {
    let mut map = load_map(INPUT);

    // first stage repair
    loop {
        let mut changed = false;

        for i in 1..map.len() - 1 {
            for j in 1..map[0].len() - 1 {
                if !matches!(map[i][j], Trace::Damaged) {
                    continue;
                }

                let p = can_be_placed(i, j, &map);
                if p.len() == 1 {
                    map[i][j] = p[0];
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }

    println!("task1: {}", calc_score(&map));

    // second stage repair
    loop {
        let mut changed = false;

        for i in 1..map.len() - 1 {
            for j in 1..map[0].len() - 1 {
                if !matches!(map[i][j], Trace::Damaged) {
                    continue;
                }

                let p = can_be_placed_extended(i, j, &map);
                if p.len() == 1 {
                    map[i][j] = p[0];
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }

    println!("task2: {}", calc_score(&map));
}
