use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fs::File,
    io::BufReader,
    option,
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

pub fn get_dists(robots: &[(usize, usize)], dists_map: &[Vec<usize>]) -> Vec<usize> {
    robots.iter().map(|(i, j)| dists_map[*i][*j]).collect()
}

pub fn run_robot_2(
    positions: &[(usize, usize)],
    cmap: &CharMap,
    visited: &mut HashMap<Vec<(usize, usize)>, usize>,
    dists_map: &[Vec<usize>],
) -> usize {
    let mut options = BinaryHeap::new();

    let poss = positions.iter().copied().collect::<Vec<(usize, usize)>>();
    options.push(Reverse((
        get_dists(positions, dists_map).iter().sum(),
        0,
        poss,
        Vec::new(),
        get_dists(positions, dists_map),
    )));

    let mut res = None;

    while let Some(Reverse((_heur, dist, c_poss, dir_list, dists))) = options.pop() {
        //println!("{c_poss:?} {dist} {heur} {dir_list:?}");
        //println!("{} ", options.len());
        if let Some(old_dist) = visited.get(&c_poss) {
            if dist > *old_dist {
                continue;
            }
        }
        if let Some(best_dist) = res {
            if dist + dists.iter().max().unwrap() - 1 > best_dist {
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
                options = options
                    .drain()
                    .filter(|x| (x.0.1 + x.0.4.iter().max().unwrap()) < dist)
                    .collect::<BinaryHeap<
                        Reverse<(
                            usize,
                            usize,
                            Vec<(usize, usize)>,
                            Vec<Direction>,
                            Vec<usize>,
                        )>,
                    >>();
                println!("{res:?} {dir_list:?}");
            }
        }

        let ds = Direction::cardinal_directions();
        for d in ds {
            let new_poss = c_poss
                .iter()
                .map(|x| move_robot_if_possible(*x, d, cmap))
                .collect::<Vec<(usize, usize)>>();
            if new_poss != c_poss {
                let new_dists = get_dists(&new_poss, dists_map);

                let mut new_dir_list = dir_list.clone();
                new_dir_list.push(d);
                options.push(Reverse((
                    new_dists.iter().sum::<usize>() + dist,
                    dist + 1,
                    new_poss,
                    new_dir_list,
                    new_dists,
                )));
            }
        }
    }

    res.unwrap()
}

// Now this can really get the answer within 2-3 working days. (between 20-30 minutes)
pub fn solution2(reader: BufReader<File>) -> usize {
    let cmaps = CharMap::parse_maps(reader);
    println!("{}", cmaps.len());
    let mut res = 1;
    for cmap in cmaps {
        let dist_map = get_dists_map(&cmap);
        let robots = cmap.find_all('@');
        let mut visited = HashMap::new();

        let c_res = run_robot_2(&robots, &cmap, &mut visited, &dist_map);
        println!("{c_res}-----");

        res *= c_res;
    }

    res
}
