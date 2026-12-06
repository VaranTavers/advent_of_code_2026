use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
};

pub fn read_graph(reader: BufReader<File>) -> HashMap<usize, Vec<usize>> {
    let mut edges: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in reader.lines().map_while(Result::ok) {
        let parts = line.split('-').collect::<Vec<&str>>();

        let left = parts[0]
            .parse::<usize>()
            .expect(&format!("{} not an int", parts[0]));
        let right = parts[1]
            .split(',')
            .map(|x| x.parse::<usize>())
            .map_while(Result::ok)
            .collect::<Vec<usize>>();

        let entry_left = edges.entry(left).or_insert(Vec::new());

        for val in right.iter() {
            entry_left.push(*val);
        }

        for val in right.iter() {
            let entry_right = edges.entry(*val).or_insert(Vec::new());

            entry_right.push(left);
        }
    }

    edges
}

pub fn remove_not_center(edges: &mut HashMap<usize, Vec<usize>>) -> usize {
    let mut corners = Vec::new();

    for (k, v) in edges.iter() {
        if v.len() < 4 {
            corners.push(*k);
        }
    }

    for (_, v) in edges.iter_mut() {
        for c in corners.iter() {
            if let Some(i) = v.iter().position(|x| *x == *c) {
                v.remove(i);
            }
        }
    }

    for c in corners.iter() {
        edges.remove(c);
    }

    corners.len()
}

pub fn solution(reader: BufReader<File>) -> usize {
    let mut edges = read_graph(reader);

    println!("{}", edges.len());

    while edges.len() > 1 {
        remove_not_center(&mut edges);
        println!("{}", edges.len());
    }

    for (k, _) in edges.iter() {
        return *k;
    }

    0
}

pub fn distance_from_point(edges: &HashMap<usize, Vec<usize>>, a: usize) -> HashMap<usize, usize> {
    let mut res = HashMap::new();
    let mut possibilities: VecDeque<(usize, usize)> = VecDeque::new();

    possibilities.push_back((a, 0));
    res.insert(a, 0);

    while possibilities.len() > 0 {
        let (current_i, current_d) = possibilities.pop_front().unwrap();

        for v in edges.get(&current_i).unwrap() {
            if !res.contains_key(v) {
                res.insert(*v, current_d + 1);
                possibilities.push_back((*v, current_d + 1));
            }
        }
    }
    res
}

pub fn calculate_possibility(
    xa: usize,
    ya: usize,
    xb: usize,
    yb: usize,
    da: usize,
    db: usize,
) -> (i64, i64, i64, i64) {
    let xai = xa as i64;
    let yai = ya as i64;
    let xbi = xb as i64;
    let ybi = yb as i64;
    let dai = da as i64;
    let dbi = db as i64;

    (
        (dai + dbi - yai + ybi - xai - xbi) / -2,
        (dai + dbi + yai - ybi - xai - xbi) / -2,
        (dai + dbi - yai - ybi - xai + xbi) / -2,
        (dai + dbi - yai - ybi + xai - xbi) / -2,
    )
}

pub fn solution2(reader: BufReader<File>) -> String {
    let edges = read_graph(reader);
    let (x1, y1) = (47, 30);
    let (x2, y2) = (29, 59);
    let (x3, y3) = (56, 35);

    let d1_2026 = *distance_from_point(&edges, 1).get(&2026).unwrap();
    let d2_2026 = *distance_from_point(&edges, 2).get(&2026).unwrap();
    let d3_2026 = *distance_from_point(&edges, 3).get(&2026).unwrap();
    println!("{d1_2026}");
    println!("{d2_2026}");
    println!("{d3_2026}");

    // (x1 - x2026).abs() + (y1 - y2026).abs() = d1_2026
    // (x2 - x2026).abs() + (y2 - y2026).abs() = d2_2026
    // (x3 - x2026).abs() + (y3 - y2026).abs() = d3_2026

    println!(
        "{:?}",
        calculate_possibility(x1, y1, x2, y2, d1_2026, d2_2026)
    );
    println!(
        "{:?}",
        calculate_possibility(x1, y1, x3, y3, d1_2026, d3_2026)
    );
    println!(
        "{:?}",
        calculate_possibility(x2, y2, x3, y3, d2_2026, d3_2026)
    );

    let x_2026 = 28;
    println!("{}", d1_2026 as i64 - (x1 as i64 - x_2026 as i64).abs());

    // Legenerálni az összes d-re lévőt a három pontnak és megkeresni a közös pontokat.

    //println!("{:?}", edges.get(&2026));

    println!("28,53 by hand calculations");

    "28,53".to_string()
}

pub fn generate_points_dist(x1: usize, y1: usize, d: usize) -> HashSet<(usize, usize)> {
    let mut res = HashSet::new();

    for i in 0..=d {
        res.insert((x1 + d - i, y1 + i));
    }
    for i in 0..=d.min(x1) {
        res.insert((x1 - d + i, y1 + i));
    }
    for i in 0..=d.min(y1) {
        res.insert((x1 + d - i, y1 - i));
    }
    for i in 0..=d.min(y1).min(x1) {
        res.insert((x1 - d + i, y1 - i));
    }

    res
}

// Suggested by B. Marton
pub fn solution2_m(reader: BufReader<File>) -> String {
    let edges = read_graph(reader);
    let (x1, y1) = (47, 30);
    let (x2, y2) = (29, 59);
    let (x3, y3) = (56, 35);

    let d1_2026 = *distance_from_point(&edges, 1).get(&2026).unwrap();
    let d2_2026 = *distance_from_point(&edges, 2).get(&2026).unwrap();
    let d3_2026 = *distance_from_point(&edges, 3).get(&2026).unwrap();

    let points_1 = generate_points_dist(x1, y1, d1_2026);
    let points_2 = generate_points_dist(x2, y2, d2_2026);
    let points_3 = generate_points_dist(x3, y3, d3_2026);

    let points_1_2 = points_1
        .intersection(&points_2)
        .cloned()
        .collect::<HashSet<(usize, usize)>>();

    for (x, y) in points_1_2.intersection(&points_3) {
        return format!("{x},{y}");
    }

    "".to_string()
}
