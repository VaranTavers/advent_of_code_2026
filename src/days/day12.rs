use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs::File,
    io::{BufRead, BufReader},
};

use helper_lib::utils::{
    CharMap,
    Direction::{self, Bottom, Left, Right, Top},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Route {
    from_dir: Direction,
    from_slot: usize,
    to_dir: Direction,
    to_slot: usize,
    dist: usize,
}

// Read the room
pub fn read_rooms(reader: BufReader<File>) -> Vec<(char, CharMap, CharMap)> {
    let mut res = Vec::new();
    let mut room = None;
    let mut map1 = None;
    let mut map2 = None;
    let mut buffer = Vec::new();
    for line in reader.lines().map_while(Result::ok) {
        if line.is_empty() {
            if room.is_some() {
                if map1.is_none() && !buffer.is_empty() {
                    map1 = Some(CharMap::parse_map_string(&buffer));
                    buffer = Vec::new();
                } else if map2.is_none() && !buffer.is_empty() {
                    map2 = Some(CharMap::parse_map_string(&buffer));
                    buffer = Vec::new();
                } else if map1.is_some() && map2.is_some() {
                    res.push((
                        room.take().unwrap(),
                        map1.take().unwrap(),
                        map2.take().unwrap(),
                    ));
                }
            }
            continue;
        }
        if room.is_none() {
            let split = line.split('"').collect::<Vec<&str>>();
            room = Some(split[1].chars().next().unwrap());
        } else {
            buffer.push(line);
        }
    }

    if map2.is_none() && !buffer.is_empty() {
        map2 = Some(CharMap::parse_map_string(&buffer));
    }
    if map1.is_some() && map2.is_some() {
        res.push((
            room.take().unwrap(),
            map1.take().unwrap(),
            map2.take().unwrap(),
        ));
    }

    //println!("{res:?}");
    res
}

pub fn get_middle_of_dir(cmap: &CharMap, d: Direction) -> (usize, usize) {
    let (maxi, maxj) = cmap.size();

    match d {
        Top => (0, maxj / 2),
        Bottom => (maxi - 1, maxj / 2),
        Left => (maxi / 2, 0),
        Right => (maxi / 2, maxj - 1),
        _ => panic!(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RouteDistSlot {
    dist: usize,
    to_slot: usize,
    from_slot: usize,
    to_dir: Direction,
}

pub fn get_dists_and_slots(
    c: char,
    k: usize,
    from_slot: Option<usize>,
    from_dir: Direction,
    to_dir: Direction,
    dists: &HashMap<(char, usize), Vec<Route>>,
) -> Vec<RouteDistSlot> {
    let mut res = Vec::new();
    // println!("{:?}", (c, k.max(1) - 1));
    let v = dists.get(&(c, k)).unwrap();

    for r in v {
        if from_dir == r.from_dir
            && to_dir == r.to_dir
            && (from_slot.is_none() || from_slot == Some(r.from_slot))
        {
            res.push(RouteDistSlot {
                dist: r.dist,
                to_slot: r.to_slot,
                from_slot: r.from_slot,
                to_dir,
            });
        } else if from_dir == r.to_dir
            && to_dir == r.from_dir
            && (from_slot.is_none() || from_slot == Some(r.to_slot))
        {
            res.push(RouteDistSlot {
                dist: r.dist,
                to_slot: r.from_slot,
                from_slot: r.to_slot,
                to_dir,
            });
        }
    }

    res
}

pub fn shortest_routes_from_pos(
    cmap: &CharMap,
    k: usize,
    dists: &HashMap<(char, usize), Vec<Route>>,
    dir_from: Direction,
    (start_i, start_j): (usize, usize),
) -> Vec<RouteDistSlot> {
    //println!("Shortest found: {start_i} {start_j}");
    let mut res = Vec::new();
    let mut options = BinaryHeap::new();

    let (current_slots, _) = cmap.size();

    options.push(Reverse((0, start_i, start_j, None, dir_from, None)));
    let mut visited = cmap.clone_to_val(false);
    visited[start_i][start_j] = true;

    //println!("{dir_from:?}");
    while let Some(Reverse((dist, i, j, from_slot, from_dir, init_slot))) = options.pop() {
        //println!("\t{i} {j} {dist} {from_slot:?} {from_dir:?} {init_slot:?}");
        for d in Direction::cardinal_directions() {
            //println!("\t\t Testing {d:?}");
            if let Some((new_i, new_j)) = d.move_to((i, j))
                && let Some(c) = cmap.get((new_i, new_j))
            {
                if !dists[&(c, k.max(1) - 1)].is_empty() {
                    /*println!(
                        "OPTIONS: ({:?}, {:?}, {:?}, {:?}, {:?}) {:?}",
                        cmap.get((i, j)).unwrap(),
                        k.max(1) - 1,
                        from_slot,
                        from_dir,
                        d,
                        get_dists_and_slots(
                            cmap.get((i, j)).unwrap(),
                            k.max(1) - 1,
                            from_slot,
                            from_dir,
                            d,
                            dists,
                        )
                    );*/
                    for rds in get_dists_and_slots(
                        cmap.get((i, j)).unwrap(),
                        k.max(1) - 1,
                        from_slot,
                        from_dir,
                        d,
                        dists,
                    ) {
                        /*println!(
                            "\t\t\t Found place to move {new_i} {new_j} {}",
                            rds.dist + dist + 1
                        );*/
                        visited[new_i][new_j] = true;

                        options.push(Reverse((
                            rds.dist + dist + 1,
                            new_i,
                            new_j,
                            Some(rds.to_slot),
                            d.turn_180(),
                            if init_slot.is_none() {
                                Some(rds.from_slot)
                            } else {
                                init_slot
                            },
                        )));
                    }
                }
            } else {
                for rds in get_dists_and_slots(
                    cmap.get((i, j)).unwrap(),
                    k.max(1) - 1,
                    from_slot,
                    from_dir,
                    d,
                    dists,
                ) {
                    if Some(rds.to_slot) != from_slot
                        || i != start_i
                        || j != start_j
                        || d != dir_from.turn_180()
                    {
                        /*println!(
                            "\t\t\t Escaped to place to {d:?} {} after {} moves",
                            rds.to_slot,
                            rds.dist + dist
                        );*/
                        let s_row = match dir_from {
                            Top | Bottom => start_j,
                            Left | Right => start_i,
                            _ => {
                                panic!();
                            }
                        };
                        let e_row = match d {
                            Top | Bottom => j,
                            Left | Right => i,
                            _ => {
                                panic!();
                            }
                        };
                        if d.to_index() >= dir_from.to_index() {
                            res.push(RouteDistSlot {
                                dist: rds.dist + dist,
                                to_slot: if let Some(init_slot) = init_slot {
                                    e_row * current_slots + init_slot
                                } else {
                                    e_row * current_slots + rds.from_slot
                                },
                                from_slot: if let Some(init_slot) = init_slot {
                                    s_row * current_slots + init_slot
                                } else {
                                    s_row * current_slots + rds.from_slot
                                },
                                to_dir: d,
                            });
                        }
                    }
                }
            }
        }
    }
    //println!("RESS:{res:?}");
    res
}

pub fn shortest_routes_mundane(
    cmap: &CharMap,
    dists: &HashMap<(char, usize), Vec<Route>>,
) -> Vec<Route> {
    let mut res = Vec::new();

    for dir1 in Direction::cardinal_directions() {
        /*println!(
            "{dir1:?} {dir2:?} {:?}, {:?}",
            get_middle_of_dir(cmap, dir1),
            get_middle_of_dir(cmap, dir2)
        );*/
        let rdss = shortest_routes_from_pos(cmap, 0, dists, dir1, get_middle_of_dir(cmap, dir1));
        for rds in rdss {
            if rds.to_dir.to_index() > dir1.to_index() {
                //println!("{rds:?}");
                let from_slot;
                let to_slot;
                match dir1 {
                    Top | Bottom => {
                        (_, from_slot) = get_middle_of_dir(cmap, dir1);
                        (_, to_slot) = get_middle_of_dir(cmap, dir1);
                    }
                    Left | Right => {
                        (from_slot, _) = get_middle_of_dir(cmap, dir1);
                        (to_slot, _) = get_middle_of_dir(cmap, dir1);
                    }
                    _ => panic!(),
                }

                res.push(Route {
                    from_dir: dir1,
                    from_slot,
                    to_dir: rds.to_dir,
                    to_slot,
                    dist: rds.dist,
                });
            }
        }
    }

    res
}

pub fn get_pos(row: usize, d: Direction, maxij: usize) -> (usize, usize) {
    match d {
        Top => (0, row),
        Left => (row, 0),
        Right => (row, maxij - 1),
        Bottom => (maxij - 1, row),
        _ => panic!(),
    }
}

pub fn shortest_routes_rec(
    cmap: &CharMap,
    rows: usize,
    dists: &HashMap<(char, usize), Vec<Route>>,
    level: usize,
) -> Vec<Route> {
    let mut res = Vec::new();

    let (maxij, _) = cmap.size();
    for dir1 in Direction::cardinal_directions() {
        for row1 in 0..rows {
            let rdss =
                shortest_routes_from_pos(cmap, level, dists, dir1, get_pos(row1, dir1, maxij));

            for rds in rdss {
                res.push(Route {
                    from_dir: dir1,
                    from_slot: rds.from_slot,
                    to_dir: rds.to_dir,
                    to_slot: rds.to_slot,
                    dist: rds.dist,
                });
            }
        }
    }

    res
}

pub fn build_base_hashmap() -> HashMap<(char, usize), Vec<Route>> {
    let mut res = HashMap::new();

    res.insert(('#', 0), Vec::new());
    res.insert(
        ('.', 0),
        vec![
            Route {
                from_dir: Top,
                from_slot: 0,
                to_dir: Left,
                to_slot: 0,
                dist: 0,
            },
            Route {
                from_dir: Top,
                from_slot: 0,
                to_dir: Right,
                to_slot: 0,
                dist: 0,
            },
            Route {
                from_dir: Top,
                from_slot: 0,
                to_dir: Bottom,
                to_slot: 0,
                dist: 0,
            },
            Route {
                from_dir: Left,
                from_slot: 0,
                to_dir: Right,
                to_slot: 0,
                dist: 0,
            },
            Route {
                from_dir: Left,
                from_slot: 0,
                to_dir: Bottom,
                to_slot: 0,
                dist: 0,
            },
            Route {
                from_dir: Right,
                from_slot: 0,
                to_dir: Bottom,
                to_slot: 0,
                dist: 0,
            },
        ],
    );

    res
}

pub fn solution(reader: BufReader<File>) -> usize {
    let rooms = read_rooms(reader);
    let mut dists = build_base_hashmap();

    for (name, _rec, mund) in &rooms {
        //println!("{name}");
        //println!("{mund}");
        let v = shortest_routes_mundane(mund, &dists);
        //println!("{v:?}");
        dists.insert((*name, 0), v);
    }

    let levels: usize = 9;
    let start_map = 'T';

    for i in 1..=levels {
        //println!("DISTS {i}: {dists:?}");
        for (name, rec, _mund) in &rooms {
            //println!("CHAR: {name}");
            //println!("{rec}");
            let (size, _) = rec.size();
            let v = shortest_routes_rec(rec, size, &dists, i);
            //println!("{v:?}");
            dists.insert((*name, i), v);
        }
    }

    dists
        .get(&(start_map, levels))
        .unwrap()
        .iter()
        .filter(|route| route.from_dir == Left && route.to_dir == Right)
        .map(|route| route.dist)
        .min()
        .unwrap()
}
