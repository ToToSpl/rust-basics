use std::{
    collections::{HashMap, HashSet},
    fs,
};

use nalgebra as na;

const INPUT: &str = "input.txt";
// const INPUT: &str = "input.test.txt";

fn get_node_map() -> Vec<Vec<usize>> {
    let raw_nodes: HashMap<usize, Vec<usize>> = fs::read_to_string(INPUT)
        .unwrap()
        .lines()
        .map(|l| {
            let mut splitted = l.split('-');
            let id = splitted.next().unwrap().parse::<usize>().unwrap();
            let connections = splitted
                .next()
                .unwrap()
                .split(',')
                .map(|c| c.parse::<usize>().unwrap())
                .collect();

            (id, connections)
        })
        .collect();

    let mut nodes_ids = HashSet::<usize>::new();
    for (n, c) in &raw_nodes {
        nodes_ids.insert(*n);
        for cn in c {
            nodes_ids.insert(*cn);
        }
    }

    let nodes: HashMap<usize, Vec<usize>> = HashMap::from_iter(nodes_ids.iter().map(|n| {
        let mut c = raw_nodes.get(n).cloned().unwrap_or_default();

        for (k, np) in &raw_nodes {
            if np.contains(n) {
                c.push(*k);
            }
        }

        (*n, c)
    }));

    // search for corners, corners have only two connections
    let corners = nodes
        .iter()
        .filter_map(|(k, c)| if c.len() == 2 { Some(*k) } else { None })
        .collect::<Vec<_>>();

    let first_edge = {
        let mut first_edge = vec![corners[0]];
        let mut index = 0;
        loop {
            let e = *nodes[&first_edge[index]]
                .iter()
                .find(|c| nodes[c].len() <= 3 && !first_edge.contains(c))
                .unwrap();
            first_edge.push(e);
            index += 1;
            if corners.iter().find(|c| **c == e).is_some() {
                break;
            }
        }
        first_edge
    };

    let mut next_first_node = *nodes[&first_edge[0]]
        .iter()
        .find(|c| !first_edge.contains(c))
        .unwrap();
    let mut nodes_map = vec![first_edge.clone()];
    loop {
        let mut line = vec![next_first_node];
        for i in 1..first_edge.len() {
            let conns = &nodes[&line[i - 1]];
            let next = *conns
                .iter()
                .find(|c| {
                    !line.contains(c)
                        && !nodes_map.last().unwrap().contains(c)
                        && nodes_map
                            .last()
                            .unwrap()
                            .iter()
                            .find(|&cp| nodes[cp].contains(c))
                            .is_some()
                })
                .unwrap();

            line.push(next);
        }

        if nodes[&line[0]].len() == 2 {
            nodes_map.push(line);
            break;
        }

        next_first_node = *nodes[&line[0]]
            .iter()
            .find(|c| !line.contains(c) && !nodes_map.last().unwrap().contains(c))
            .unwrap();

        nodes_map.push(line);
    }

    nodes_map
}

fn task1() {
    let nodes_map = get_node_map();
    let center = nodes_map[nodes_map.len() / 2][nodes_map[0].len() / 2];

    println!("task1: {center}");
}

fn find_id(map: &[Vec<usize>], id: usize) -> (i32, i32) {
    for (y, l) in map.iter().enumerate() {
        for (x, d) in l.iter().enumerate() {
            if *d == id {
                return (y as i32, x as i32);
            }
        }
    }

    unreachable!("id {id} should exist");
}

fn task2() {
    let nodes_map = get_node_map();

    let y = na::Matrix2x3::new(
        47.0, 29.0, 56.0, //
        30.0, 59.0, 35f32,
    );

    let id1 = find_id(&nodes_map, 1);
    let id2 = find_id(&nodes_map, 2);
    let id3 = find_id(&nodes_map, 3);
    let id2026 = find_id(&nodes_map, 2026);

    let x = na::Matrix3::new(
        id1.0 as f32,
        id2.0 as f32,
        id3.0 as f32,
        id1.1 as f32,
        id2.1 as f32,
        id3.1 as f32,
        1.0,
        1.0,
        1.0,
    );

    let translate_mat = y * x.try_inverse().unwrap();

    let coords = translate_mat * na::Vector3::new(id2026.0 as f32, id2026.1 as f32, 1.0);

    let cy = coords[0] as i32;
    let cx = coords[1] as i32;

    println!("task2: {cy},{cx}");
}

fn main() {
    task1();
    task2();
}
