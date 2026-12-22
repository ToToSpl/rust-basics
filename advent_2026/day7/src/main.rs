use std::{
    collections::{HashMap, HashSet},
    fs,
};

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

#[derive(Clone, Debug)]
enum Instruction {
    Direct(i64, i64),
    Relative(i64, i64, String),
    Between(String, String),
}

#[derive(Clone, Debug)]
struct Location {
    id: String,
    instruction: Instruction,
    calculated: Option<(i64, i64)>,
}

impl Location {
    fn from_line(line: &str) -> Location {
        let parts = line.split(' ').collect::<Vec<_>>();
        let id = parts[0].to_string();

        let instruction = match parts.len() {
            4 => {
                let mut coords = parts[3].split(',');
                Instruction::Direct(
                    coords.next().unwrap().parse().unwrap(),
                    coords.next().unwrap().parse().unwrap(),
                )
            }
            5 => {
                let mut coords = parts[2].split(',');
                let id = parts[4].to_string();

                Instruction::Relative(
                    coords.next().unwrap().parse().unwrap(),
                    coords.next().unwrap().parse().unwrap(),
                    id,
                )
            }
            6 => Instruction::Between(parts[3].to_string(), parts[5].to_string()),
            _ => panic!("could not parse {parts:?}"),
        };

        let calculated = if let Instruction::Direct(x, y) = instruction {
            Some((x, y))
        } else {
            None
        };

        Location {
            id,
            instruction,
            calculated,
        }
    }
}

fn find_location(map: &mut HashMap<String, Location>, id: &str) -> Option<(i64, i64)> {
    let location = &map.get(id)?;

    if let Some(cords) = location.calculated {
        return Some(cords);
    }

    let instruction = location.instruction.clone();

    let coords = match instruction {
        Instruction::Direct(_, _) => panic!("should be calculated at parsing"),
        Instruction::Relative(x, y, id) => {
            let c = find_location(map, &id)?;
            (c.0 + x, c.1 + y)
        }
        Instruction::Between(a, b) => {
            let c1 = find_location(map, &a)?;
            let c2 = find_location(map, &b)?;

            (c1.0 + (c2.0 - c1.0) / 2, c1.1 + (c2.1 - c1.1) / 2)
        }
    };

    map.get_mut(id).unwrap().calculated = Some(coords);

    Some(coords)
}

fn task1() {
    let mut map: HashMap<String, Location> =
        HashMap::from_iter(fs::read_to_string(INPUT).unwrap().lines().map(|l| {
            let loc = Location::from_line(l);
            (loc.id.clone(), loc)
        }));

    let shovel = find_location(&mut map, "SHOVEL").unwrap();

    println!("task1: {},{}", shovel.0, shovel.1);
}

fn backward_traverse(
    map: &HashMap<String, Location>,
    reverse_map: &mut HashMap<String, Location>,
    related: &HashMap<String, Vec<String>>,
    id: &str,
    prev_id: &str,
) {
}

struct Node {
    id: String,
    edges: HashMap<String, (i64, i64)>,
    absolute_pos: Option<(i64, i64)>,
    between: Option<(String, String)>,
}

impl Node {
    fn default_id(id: String) -> Self {
        Self {
            id,
            edges: HashMap::new(),
            absolute_pos: None,
            between: None,
        }
    }
}

fn task2() {
    let mut related_ids: HashMap<String, Vec<String>> = HashMap::new();
    let mut nodes: HashMap<String, Node> = HashMap::new();

    let mut map: HashMap<String, Location> =
        HashMap::from_iter(fs::read_to_string(INPUT).unwrap().lines().map(|l| {
            let loc = Location::from_line(l);

            match &loc.instruction {
                Instruction::Relative(x, y, a) => {
                    related_ids
                        .entry(a.clone())
                        .or_default()
                        .push(loc.id.clone());

                    nodes
                        .entry(loc.id.clone())
                        .or_insert(Node::default_id(loc.id.clone()))
                        .edges
                        .insert(a.clone(), (*x, *y));

                    nodes
                        .entry(a.clone())
                        .or_insert(Node::default_id(a.clone()))
                        .edges
                        .insert(loc.id.clone(), (-*x, -*y));
                }
                Instruction::Between(a, b) => {
                    related_ids
                        .entry(a.clone())
                        .or_default()
                        .push(loc.id.clone());
                    related_ids
                        .entry(b.clone())
                        .or_default()
                        .push(loc.id.clone());

                    nodes
                        .entry(loc.id.clone())
                        .or_insert(Node::default_id(loc.id.clone()))
                        .between = Some((a.clone(), b.clone()));
                }
                Instruction::Direct(x, y) => {
                    nodes
                        .entry(loc.id.clone())
                        .or_insert(Node::default_id(loc.id.clone()))
                        .absolute_pos = Some((*x, *y));
                }
            }

            (loc.id.clone(), loc)
        }));

    // try to find as many coordinates as possible
    {
        let keys = map.keys().cloned().collect::<Vec<_>>();
        for k in keys {
            if let Some(pos) = find_location(&mut map, &k) {
                nodes
                    .entry(k.clone())
                    .or_insert(Node::default_id(k.clone()))
                    .absolute_pos = Some(pos);
            }
        }
    }

    // for n in nodes.values() {
    //     println!("{:}\t{:?}\t{:?}", n.id, n.absolute_pos, n.edges);
    // }

    let mut checked_ids: HashSet<String> = HashSet::new();

    let pos = recur_search("X", (0, 0), &nodes, &mut checked_ids, 0, 0);
    println!("{pos:?}");

    // for (k, l) in related_ids {
    //     println!("{k}\t{l:?}");
    // }

    // println!("task2: {},{}", giant_x.0, giant_x.1);
}

fn recur_search(
    current: &str,
    relative_pos: (i64, i64),
    nodes: &HashMap<String, Node>,
    checked: &mut HashSet<String>,
    depth: u32,
    subdepth: u32,
) -> Option<(i64, i64)> {
    if checked.contains(current) {
        return None;
    }

    checked.insert(current.to_string());

    println!("{subdepth} {depth} {current}");

    let node = nodes.get(current)?;

    if let Some(pos) = node.absolute_pos {
        return Some((pos.0 - relative_pos.0, pos.1 - relative_pos.1));
    }

    if let Some((a, b)) = &node.between
        && let Some(pos_a) = recur_search(a, (0, 0), nodes, checked, 0, subdepth + 1)
        && let Some(pos_b) = recur_search(b, (0, 0), nodes, checked, 0, subdepth + 1)
    {
        return Some((
            ((pos_a.0 + pos_b.0) / 2) - relative_pos.0,
            ((pos_a.1 + pos_b.1) / 2) - relative_pos.1,
        ));
    }

    for e in &node.edges {
        if let Some(pos) = recur_search(
            e.0,
            (relative_pos.0 + e.1.0, relative_pos.1 + e.1.1),
            nodes,
            checked,
            depth + 1,
            subdepth,
        ) {
            return Some((pos.0 - relative_pos.0, pos.1 - relative_pos.1));
        }
    }

    None
}

fn main() {
    task1();
    task2();
}
