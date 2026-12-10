use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::BufReader,
};

use helper_lib::utils::{
    CharMap,
    Direction::{self, Bottom, Left, Right, Top},
};

pub fn run_robot(
    pos: (usize, usize),
    cmap: &CharMap,
    visited: &mut [Vec<bool>],
) -> Vec<(usize, usize)> {
    println!();
    println!();
    println!();
    let mut options = VecDeque::new();

    let mut route = Vec::new();
    route.push(pos);
    options.push_back(route);

    while let Some(route) = options.pop_front() {
        let c_pos = route.last().unwrap();
        println!("{c_pos:?}");
        if visited[c_pos.0][c_pos.1] {
            continue;
        }
        visited[c_pos.0][c_pos.1] = true;
        if cmap.get(*c_pos) == Some('S') {
            return route;
        }
        let ds = Direction::cardinal_directions();
        for d in ds {
            if let Some(new_pos) = d.move_to(*c_pos) {
                if cmap.is_valid_coords(new_pos) {
                    if cmap.get(new_pos) != Some('#') && !visited[new_pos.0][new_pos.1] {
                        let mut new_route = route.clone();
                        new_route.push(new_pos);
                        options.push_back(new_route);
                    }
                }
            }
        }
    }

    Vec::new()
}

pub fn solution(reader: BufReader<File>) -> usize {
    let cmaps = CharMap::parse_maps(reader);
    println!("{}", cmaps.len());
    let mut res = 1;
    for cmap in cmaps {
        let robots = cmap.find_all('@');
        let mut visited = cmap.clone_to_val(false);

        let mut c_res = 0;
        for (robot_i, robot) in robots.iter().enumerate() {
            let len = run_robot(*robot, &cmap, &mut visited);
            println!("{len:?} {}", len.len());
            c_res += len.len() - 1;
        }
        res *= c_res;
    }

    res
}

pub fn move_robot_if_possible(
    c_pos: (usize, usize),
    d: Direction,
    cmap: &CharMap,
) -> (usize, usize) {
    if let Some(new_pos) = d.move_to(c_pos) {
        if cmap.is_valid_coords(new_pos) {
            if cmap.get(new_pos) != Some('#') {
                return new_pos;
            }
        }
    }
    c_pos
}

pub fn get_dists_map(cmap: &CharMap) -> Vec<Vec<usize>> {
    let mut res = cmap.map_to_val(0 as usize);

    for pos in cmap.find_all('S') {
        let mut options = VecDeque::new();
        options.push_back((pos, 0));
        while let Some((c_pos, dist)) = options.pop_front() {
            if res[c_pos.0][c_pos.1] != 0 {
                continue;
            }
            res[c_pos.0][c_pos.1] = dist;
            let ds = Direction::cardinal_directions();
            for d in ds {
                if let Some(new_pos) = d.move_to(c_pos) {
                    if cmap.is_valid_coords(new_pos) {
                        if cmap.get(new_pos) != Some('#') && res[new_pos.0][new_pos.1] == 0 {
                            options.push_back((new_pos, dist + 1));
                        }
                    }
                }
            }
        }
    }

    res
}

pub fn get_average_dist(robots: &[(usize, usize)], dists_map: &[Vec<usize>]) -> usize {
    let mut sum = 0;
    for pos in robots {
        sum += dists_map[pos.0][pos.1];
    }

    sum / robots.len()
}

pub fn get_position_to_insert(
    options: &VecDeque<(Vec<(usize, usize)>, usize, usize)>,
    new_heur: usize,
    new_dist: usize,
) -> usize {
    for (i, (_, dist, heur)) in options.iter().enumerate() {
        if new_heur < *heur {
            return i;
        } else if new_dist < *dist {
            return i;
        }
    }

    options.len()
}

pub fn run_robot_2(
    positions: &[(usize, usize)],
    cmap: &CharMap,
    visited: &mut HashMap<Vec<(usize, usize)>, usize>,
    dists_map: &[Vec<usize>],
) -> usize {
    let mut options = VecDeque::new();

    let poss = positions.iter().copied().collect::<Vec<(usize, usize)>>();
    options.push_back((poss, 0, get_average_dist(positions, dists_map)));

    let mut res = None;

    while let Some((c_poss, dist, heur)) = options.pop_front() {
        println!("{c_poss:?} {dist} {heur}");
        println!("{options:?}");
        if let Some(old_dist) = visited.get(&c_poss) {
            if dist >= *old_dist {
                continue;
            }
        }
        if let Some(best_dist) = res {
            if dist > best_dist {
                continue;
            }
        }
        visited.insert(c_poss.clone(), dist);

        if c_poss
            .iter()
            .map(|c_pos| cmap.get(*c_pos))
            .all(|x| x == Some('S'))
        {
            if res == None || res.unwrap() > dist {
                res = Some(dist);
                println!("{res:?}");
            }
        }

        let ds = Direction::cardinal_directions();
        for d in ds {
            let new_poss = c_poss
                .iter()
                .map(|x| move_robot_if_possible(*x, d, cmap))
                .collect::<Vec<(usize, usize)>>();
            if new_poss != c_poss {
                let new_heur = get_average_dist(&new_poss, dists_map) + dist;
                let new_index = get_position_to_insert(&options, new_heur, dist + 1);
                options.insert(new_index, (new_poss, dist + 1, new_heur));
            }
        }
    }

    res.unwrap()
}

pub fn solution2(reader: BufReader<File>) -> usize {
    let cmaps = CharMap::parse_maps(reader);
    println!("{}", cmaps.len());
    let mut res = 1;
    for cmap in cmaps {
        let dist_map = get_dists_map(&cmap);
        let robots = cmap.find_all('@');
        let mut visited = HashMap::new();

        let c_res = run_robot_2(&robots, &cmap, &mut visited, &dist_map);
        println!("{c_res}");

        res *= c_res;
    }

    res
}
