use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fs,
};

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Clone, Debug)]
struct RawInput {
    id: char,
    recur_map: Vec<Vec<char>>,
    map: Vec<Vec<bool>>,
}

impl Default for RawInput {
    fn default() -> Self {
        Self {
            id: '_',
            recur_map: Vec::new(),
            map: Vec::new(),
        }
    }
}

fn load_input(input: &str) -> Vec<RawInput> {
    let mut output = Vec::new();

    enum State {
        Id,
        Recur,
        Map,
    }

    let mut curr_state = State::Id;

    let fs = fs::read_to_string(input).unwrap();
    let mut lines = fs.lines().peekable();

    let mut next_input = RawInput::default();

    while lines.peek().is_some() {
        match curr_state {
            State::Id => {
                next_input.id = lines.next().unwrap().chars().nth(6).unwrap();
                lines.next();
                curr_state = State::Recur;
            }
            State::Recur => {
                let next_line: Vec<_> = lines.next().unwrap().chars().collect();
                if next_line.is_empty() {
                    curr_state = State::Map;
                } else {
                    next_input.recur_map.push(next_line);
                }
            }
            State::Map => {
                let next_line: Vec<_> = lines
                    .next()
                    .unwrap()
                    .chars()
                    .map(|c| match c {
                        '#' => true,
                        '.' => false,
                        _ => unreachable!("should nor occur in map"),
                    })
                    .collect();

                if next_line.is_empty() {
                    lines.next();
                    curr_state = State::Id;
                    output.push(next_input);
                    next_input = RawInput::default();
                } else {
                    next_input.map.push(next_line);
                }
            }
        }
    }

    output.push(next_input);
    output
}

#[derive(Clone, Copy, Debug, Default)]
struct DirectionCost {
    left_right: Option<usize>,
    left_up: Option<usize>,
    left_down: Option<usize>,
    up_right: Option<usize>,
    up_down: Option<usize>,
    down_right: Option<usize>,
}

fn distance_in_map(start: (usize, usize), end: (usize, usize), map: &[Vec<bool>]) -> Option<usize> {
    let mut discovered = vec![vec![false; map[0].len()]; map.len()];
    let mut queue = VecDeque::new();
    queue.push_back((0, start));

    while let Some((dist, point)) = queue.pop_front() {
        if point.0 == end.0 && point.1 == end.1 {
            return Some(dist);
        }

        if discovered[point.0][point.1] || map[point.0][point.1] {
            continue;
        }

        discovered[point.0][point.1] = true;

        if point.0 != 0 {
            queue.push_back((dist + 1, (point.0 - 1, point.1)));
        }
        if point.0 != map.len() - 1 {
            queue.push_back((dist + 1, (point.0 + 1, point.1)));
        }
        if point.1 != 0 {
            queue.push_back((dist + 1, (point.0, point.1 - 1)));
        }
        if point.1 != map[0].len() - 1 {
            queue.push_back((dist + 1, (point.0, point.1 + 1)));
        }
    }

    None
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn to_cost(from: &Self, to: &Self, cost: &DirectionCost) -> Option<usize> {
        use Direction::*;
        match (from, to) {
            (Left, Right) | (Right, Left) => cost.left_right,
            (Left, Up) | (Up, Left) => cost.left_up,
            (Left, Down) | (Down, Left) => cost.left_down,
            (Up, Down) | (Down, Up) => cost.up_down,
            (Up, Right) | (Right, Up) => cost.up_right,
            (Down, Right) | (Right, Down) => cost.down_right,
            _ => None,
        }
    }
}

fn distance_in_recur(
    start_dir: Direction,
    end_dir: Direction,
    recur_map: &[Vec<char>],
    lookup: &HashMap<char, DirectionCost>,
) -> Option<usize> {
    use Direction::*;

    let rows = recur_map.len();
    let cols = recur_map[0].len();
    let mid_row = rows / 2;
    let mid_col = cols / 2;

    let start = match start_dir {
        Left => (mid_row, 0, Left),
        Right => return None,
        Up => (0, mid_col, Up),
        Down => (rows - 1, mid_col, Down),
    };

    let mut best: HashMap<(usize, usize, Direction), usize> = HashMap::new();
    let mut heap = BinaryHeap::new();
    heap.push((Reverse(0), start.0, start.1, start.2));

    let mut answer: Option<usize> = None;

    while let Some((Reverse(dist), r, c, entry)) = heap.pop() {
        if let Some(a) = answer
            && dist >= a
        {
            break;
        }

        if best.get(&(r, c, entry)).is_some_and(|&d| d < dist) {
            continue;
        }

        let block_cost = lookup.get(&recur_map[r][c]).unwrap();

        for exit in [Left, Right, Up, Down] {
            let Some(w) = Direction::to_cost(&entry, &exit, block_cost) else {
                continue;
            };
            let nd = dist + w;

            match exit {
                Right => {
                    if c + 1 < cols {
                        relax(&mut best, &mut heap, nd + 1, (r, c + 1, Left));
                    } else if r == mid_row && end_dir == Right {
                        answer = Some(answer.map_or(nd, |a| a.min(nd)));
                    }
                }
                Left => {
                    if c > 0 {
                        relax(&mut best, &mut heap, nd + 1, (r, c - 1, Right));
                    } else if r == mid_row && end_dir == Left {
                        answer = Some(answer.map_or(nd, |a| a.min(nd)));
                    }
                }
                Up => {
                    if r > 0 {
                        relax(&mut best, &mut heap, nd + 1, (r - 1, c, Down));
                    } else if c == mid_col && end_dir == Up {
                        answer = Some(answer.map_or(nd, |a| a.min(nd)));
                    }
                }
                Down => {
                    if r + 1 < rows {
                        relax(&mut best, &mut heap, nd + 1, (r + 1, c, Up));
                    } else if c == mid_col && end_dir == Down {
                        answer = Some(answer.map_or(nd, |a| a.min(nd)));
                    }
                }
            }
        }
    }

    answer
}

fn relax(
    best: &mut HashMap<(usize, usize, Direction), usize>,
    heap: &mut BinaryHeap<(Reverse<usize>, usize, usize, Direction)>,
    nd: usize,
    state: (usize, usize, Direction),
) {
    if best.get(&state).is_none_or(|&d| nd < d) {
        best.insert(state, nd);
        heap.push((Reverse(nd), state.0, state.1, state.2));
    }
}

impl DirectionCost {
    fn from_map(map: &[Vec<bool>]) -> Self {
        Self {
            left_right: distance_in_map((map.len() / 2, 0), (map.len() / 2, map[0].len() - 1), map),
            left_up: distance_in_map((map.len() / 2, 0), (0, map[0].len() / 2), map),
            left_down: distance_in_map((map.len() / 2, 0), (map.len() - 1, map[0].len() / 2), map),
            up_right: distance_in_map(
                (0, map[0].len() / 2),
                (map.len() / 2, map[0].len() - 1),
                map,
            ),
            up_down: distance_in_map(
                (0, map[0].len() / 2),
                (map.len() - 1, map[0].len() / 2),
                map,
            ),
            down_right: distance_in_map(
                (map.len() - 1, map[0].len() / 2),
                (map.len() / 2, map[0].len() - 1),
                map,
            ),
        }
    }

    fn from_directions(recur_map: &[Vec<char>], lookup: &HashMap<char, DirectionCost>) -> Self {
        use Direction::*;
        Self {
            left_right: distance_in_recur(Left, Right, recur_map, lookup),
            left_up: distance_in_recur(Left, Up, recur_map, lookup),
            left_down: distance_in_recur(Left, Down, recur_map, lookup),
            up_right: distance_in_recur(Up, Right, recur_map, lookup),
            up_down: distance_in_recur(Up, Down, recur_map, lookup),
            down_right: distance_in_recur(Down, Right, recur_map, lookup),
        }
    }
}

fn task1() {
    let maps: HashMap<char, RawInput> =
        HashMap::from_iter(load_input(INPUT).into_iter().map(|r| (r.id, r)));
    let map_ids: Vec<_> = maps.keys().copied().collect();

    let mut path_layers = vec![HashMap::from_iter(
        map_ids
            .iter()
            .map(|id| (*id, DirectionCost::from_map(&maps[id].map))),
    )];

    for _ in 0..9 {
        let prev = path_layers.last().unwrap();
        let next: HashMap<char, DirectionCost> = map_ids
            .iter()
            .map(|id| {
                (
                    *id,
                    DirectionCost::from_directions(&maps[id].recur_map, prev),
                )
            })
            .collect();
        path_layers.push(next);
    }

    println!(
        "task1: {}",
        path_layers.last().unwrap()[&'T'].left_right.unwrap()
    );
}

fn main() {
    task1();
}
