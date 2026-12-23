use nalgebra as na;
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

            ((c1.0 + c2.0) / 2, (c1.1 + c2.1) / 2)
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

fn task2() {
    let locations: Vec<_> = fs::read_to_string(INPUT)
        .unwrap()
        .lines()
        .map(Location::from_line)
        .collect();

    let ids_to_vec: HashMap<String, usize> = {
        let mut ids = HashSet::new();
        for l in &locations {
            ids.insert(l.id.clone());
            match &l.instruction {
                Instruction::Direct(_, _) => {}
                Instruction::Relative(_, _, o) => {
                    ids.insert(o.clone());
                }
                Instruction::Between(a, b) => {
                    ids.insert(a.clone());
                    ids.insert(b.clone());
                }
            }
        }

        HashMap::from_iter(
            ids.iter()
                .enumerate()
                .map(|(index, id)| (id.clone(), index)),
        )
    };

    macro_rules! id {
        ($id:expr) => {
            *ids_to_vec.get(&$id).unwrap()
        };
    }

    let len = ids_to_vec.len();

    let mut mat_a_x: Vec<Vec<f64>> = Vec::new();
    let mut mat_a_y: Vec<Vec<f64>> = Vec::new();

    let mut mat_b_x: Vec<f64> = Vec::new();
    let mut mat_b_y: Vec<f64> = Vec::new();

    for l in &locations {
        let mut a_x = vec![0f64; len];
        let mut a_y = vec![0f64; len];

        let (b_x, b_y) = match &l.instruction {
            Instruction::Direct(x, y) => {
                a_x[id!(l.id)] = 1.0;
                a_y[id!(l.id)] = 1.0;

                (*x as f64, *y as f64)
            }
            Instruction::Relative(x, y, o) => {
                a_x[id!(l.id)] = 1.0;
                a_x[id!(*o)] = -1.0;

                a_y[id!(l.id)] = 1.0;
                a_y[id!(*o)] = -1.0;

                (*x as f64, *y as f64)
            }
            Instruction::Between(a, b) => {
                a_x[id!(*a)] = 1.0;
                a_x[id!(*b)] = 1.0;
                a_x[id!(*l.id)] = -2.0;

                a_y[id!(*a)] = 1.0;
                a_y[id!(*b)] = 1.0;
                a_y[id!(*l.id)] = -2.0;

                (0.0, 0.0)
            }
        };

        mat_a_x.push(a_x);
        mat_a_y.push(a_y);

        mat_b_x.push(b_x);
        mat_b_y.push(b_y);
    }

    let mat_a_x = na::DMatrix::from_fn(mat_a_x.len(), mat_a_x[0].len(), |i, j| mat_a_x[i][j]);
    let mat_a_y = na::DMatrix::from_fn(mat_a_y.len(), mat_a_y[0].len(), |i, j| mat_a_y[i][j]);

    let mat_b_x = na::DMatrix::from_fn(mat_b_x.len(), 1, |i, _j| mat_b_x[i]);
    let mat_b_y = na::DMatrix::from_fn(mat_b_y.len(), 1, |i, _j| mat_b_y[i]);

    let svd_x = mat_a_x.svd(true, true);
    let x_x = svd_x.solve(&mat_b_x, 1e-6).unwrap();

    let svd_y = mat_a_y.svd(true, true);
    let x_y = svd_y.solve(&mat_b_y, 1e-6).unwrap();

    let giant_x = (
        x_x[id!("X".to_string())].round() as i64,
        x_y[id!("X".to_string())].round() as i64,
    );

    println!("task2: {},{}", giant_x.0, giant_x.1);
}

fn main() {
    task1();
    task2();
}
