use std::{collections::HashMap, fs};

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
) {
}

fn task2() {
    let mut related_ids: HashMap<String, Vec<String>> = HashMap::new();

    let mut map: HashMap<String, Location> =
        HashMap::from_iter(fs::read_to_string(INPUT).unwrap().lines().map(|l| {
            let loc = Location::from_line(l);

            match &loc.instruction {
                Instruction::Relative(_, _, a) => {
                    related_ids
                        .entry(a.clone())
                        .or_default()
                        .push(loc.id.clone());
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
                }
                Instruction::Direct(_, _) => {}
            }

            (loc.id.clone(), loc)
        }));

    // try to find as many coordinates as possible
    {
        let keys = map.keys().cloned().collect::<Vec<_>>();
        for k in keys {
            find_location(&mut map, &k);
        }
    }

    // let giant_x = find_location(&mut map, "X");

    // for (k, l) in related_ids {
    //     println!("{k}\t{l:?}");
    // }

    // println!("task2: {},{}", giant_x.0, giant_x.1);
}

fn main() {
    task1();
    task2();
}
