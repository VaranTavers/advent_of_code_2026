use std::{fs::File, io::BufReader};

use helper_lib::utils::{
    CharMap,
    Direction::{self, Bottom, Left, Right, Top},
};

use crate::days::day9::Status::{Blocked, Forced, Free};

#[derive(PartialEq, Eq)]
pub enum Status {
    Blocked,
    Free,
    Forced,
}

pub fn check_status(c: Option<char>, dir: Direction) -> Status {
    if c == None || c == Some('#') {
        return Blocked;
    }

    if c == Some('.') {
        return Status::Free;
    }

    match dir {
        Direction::Top => {
            if c == Some('|') || c == Some('F') || c == Some('7') {
                Status::Forced
            } else {
                Status::Blocked
            }
        }
        Direction::Bottom => {
            if c == Some('|') || c == Some('L') || c == Some('J') {
                Status::Forced
            } else {
                Status::Blocked
            }
        }
        Direction::Left => {
            if c == Some('-') || c == Some('F') || c == Some('L') {
                Status::Forced
            } else {
                Status::Blocked
            }
        }
        Direction::Right => {
            if c == Some('-') || c == Some('J') || c == Some('7') {
                Status::Forced
            } else {
                Status::Blocked
            }
        }
        _ => Status::Free,
    }
}

pub fn suggest_piece(status: &[Status; 4]) -> Option<char> {
    if (status[Direction::Top.to_index()] == Forced
        && status[Direction::Bottom.to_index()] == Forced)
        || (status[Direction::Top.to_index()] != Blocked
            && status[Direction::Bottom.to_index()] != Blocked
            && status[Direction::Right.to_index()] == Blocked
            && status[Direction::Left.to_index()] == Blocked)
    {
        return Some('|');
    }
    if (status[Direction::Top.to_index()] == Forced
        && status[Direction::Right.to_index()] == Forced)
        || (status[Direction::Top.to_index()] != Blocked
            && status[Direction::Right.to_index()] != Blocked
            && status[Direction::Bottom.to_index()] == Blocked
            && status[Direction::Left.to_index()] == Blocked)
    {
        return Some('L');
    }
    if (status[Direction::Top.to_index()] == Forced && status[Direction::Left.to_index()] == Forced)
        || (status[Direction::Top.to_index()] != Blocked
            && status[Direction::Left.to_index()] != Blocked
            && status[Direction::Bottom.to_index()] == Blocked
            && status[Direction::Right.to_index()] == Blocked)
    {
        return Some('J');
    }
    if (status[Direction::Bottom.to_index()] == Forced
        && status[Direction::Left.to_index()] == Forced)
        || (status[Direction::Bottom.to_index()] != Blocked
            && status[Direction::Left.to_index()] != Blocked
            && status[Direction::Top.to_index()] == Blocked
            && status[Direction::Right.to_index()] == Blocked)
    {
        return Some('7');
    }
    if (status[Direction::Bottom.to_index()] == Forced
        && status[Direction::Right.to_index()] == Forced)
        || (status[Direction::Bottom.to_index()] != Blocked
            && status[Direction::Right.to_index()] != Blocked
            && status[Direction::Top.to_index()] == Blocked
            && status[Direction::Left.to_index()] == Blocked)
    {
        return Some('F');
    }
    if (status[Direction::Right.to_index()] == Forced
        && status[Direction::Left.to_index()] == Forced)
        || (status[Direction::Right.to_index()] != Blocked
            && status[Direction::Left.to_index()] != Blocked
            && status[Direction::Top.to_index()] == Blocked
            && status[Direction::Bottom.to_index()] == Blocked)
    {
        return Some('-');
    }

    None
}

pub fn solve_possible(cmap: &mut CharMap) -> usize {
    let mut changes = Vec::new();
    for (i, j, x) in cmap.iter() {
        if x == '.' {
            let possibilities = Direction::cardinal_directions().map(|dir| {
                check_status(cmap.get(dir.move_to((i, j)).unwrap_or((10000, 10000))), dir)
            });
            if let Some(c) = suggest_piece(&possibilities) {
                changes.push((i, j, c));
            }
        }
    }

    for (i, j, c) in &changes {
        cmap.set((*i, *j), *c);
    }

    changes.len()
}

pub fn calculate_cost(cmap: &CharMap) -> usize {
    let mut res = 0;
    for (i, j, c) in cmap {
        let multiplier = 1 + i + j * 1000;

        res += multiplier
            * match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            }
    }

    res
}

pub fn solution(reader: BufReader<File>) -> usize {
    let mut cmap = CharMap::parse_map(reader);

    while solve_possible(&mut cmap) > 0 {}

    //println!();
    //println!("{cmap}");

    calculate_cost(&cmap)
}

pub fn apply_move(
    mut i: usize,
    mut j: usize,
    mut d: Direction,
    c: char,
) -> Option<(usize, usize, Direction)> {
    match c {
        '|' => {
            (i, j) = d.move_to((i, j))?;
        }
        '-' => {
            (i, j) = d.move_to((i, j))?;
        }

        'F' => match d {
            Left => {
                d = Bottom;
                (i, j) = d.move_to((i, j))?;
            }
            Top => {
                d = Right;
                (i, j) = d.move_to((i, j))?;
            }
            _ => return None,
        },
        '7' => match d {
            Right => {
                d = Bottom;
                (i, j) = d.move_to((i, j))?;
            }
            Top => {
                d = Left;
                (i, j) = d.move_to((i, j))?;
            }
            _ => return None,
        },
        'L' => match d {
            Left => {
                d = Top;
                (i, j) = d.move_to((i, j))?;
            }
            Bottom => {
                d = Right;
                (i, j) = d.move_to((i, j))?;
            }
            _ => return None,
        },
        'J' => match d {
            Right => {
                d = Top;
                (i, j) = d.move_to((i, j))?;
            }
            Bottom => {
                d = Left;
                (i, j) = d.move_to((i, j))?;
            }
            _ => return None,
        },
        _ => return None,
    }

    Some((i, j, d))
}

pub fn can_reach(
    cmap: &CharMap,
    start_i: usize,
    start_j: usize,
    end_i: usize,
    end_j: usize,
) -> Option<usize> {
    let mut i = start_i;
    let mut j = start_j;
    let start_c = cmap.get((i, j)).unwrap();
    let mut d = Bottom;
    if start_c == '-' || start_c == 'L' {
        d = Right;
    } else if start_c == 'J' {
        d = Left;
    }
    (i, j) = d.move_to((i, j)).unwrap();

    let mut steps = 1;
    //println!("{start_i} {start_j}");
    //println!("{i} {j}");
    while i != end_i || j != end_j {
        //println!("{i} {j} {d:?} {}", cmap.get((i, j)).unwrap());
        match cmap.get((i, j)) {
            Some('|') | Some('-') => {
                if let Some((ni, nj)) = d.move_to((i, j)) {
                    (i, j) = (ni, nj);
                } else {
                    //println!("BAD MOVE -|");
                    return None;
                }
            }

            Some('F') => match d {
                Left => {
                    d = Bottom;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                Top => {
                    d = Right;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                _ => {
                    //println!("BAD F {d:?} {i} {j}, {:?}", cmap.get((i, j)));

                    //println!("{cmap}");
                    return None;
                }
            },
            Some('7') => match d {
                Right => {
                    d = Bottom;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                Top => {
                    d = Left;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                _ => {
                    //println!("BAD 7");
                    return None;
                }
            },
            Some('L') => match d {
                Left => {
                    d = Top;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                Bottom => {
                    d = Right;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                _ => {
                    //println!("BAD L");
                    return None;
                }
            },
            Some('J') => match d {
                Right => {
                    d = Top;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                Bottom => {
                    d = Left;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                _ => {
                    //println!("BAD J");
                    return None;
                }
            },
            _ => {
                //println!("BAD Char");
                return None;
            }
        }
        //println!("{i} {j}");
        steps += 1;
    }

    //println!("true");
    Some(steps)
}

pub fn check_for_loop(cmap: &CharMap, start_i: usize, start_j: usize) -> Option<usize> {
    can_reach(cmap, start_i, start_j, start_i, start_j)
}

pub fn get_blocked_and_forced(
    i: usize,
    j: usize,
    max_i: usize,
    max_j: usize,
    cmap: &CharMap,
) -> ([bool; 4], [bool; 4]) {
    let mut blocked = [false; 4];
    let mut forced = [false; 4];
    if i == 0 {
        blocked[0] = true;
    } else {
        let c_up = cmap.get((i - 1, j)).unwrap();
        if c_up == '-' || c_up == 'L' || c_up == 'J' || c_up == '#' {
            blocked[0] = true;
        } else if c_up == 'F' || c_up == '7' || c_up == '|' {
            forced[0] = true;
        }
    }
    if i == max_i - 1 {
        blocked[3] = true;
    } else {
        let c_down = cmap.get((i + 1, j)).unwrap();
        if c_down == '-' || c_down == 'F' || c_down == '7' || c_down == '#' {
            blocked[3] = true;
        } else if c_down == 'L' || c_down == 'J' || c_down == '|' {
            forced[3] = true;
        }
    }
    if j == 0 {
        blocked[1] = true;
    } else {
        let c_left = cmap.get((i, j - 1)).unwrap();
        if c_left == '|' || c_left == '7' || c_left == 'J' || c_left == '#' {
            blocked[1] = true;
        } else if c_left == 'L' || c_left == 'F' || c_left == '-' {
            forced[1] = true;
        }
    }
    if j == max_j - 1 {
        blocked[2] = true;
    } else {
        let c_right = cmap.get((i, j + 1)).unwrap();
        if c_right == '|' || c_right == 'L' || c_right == 'F' || c_right == '#' {
            blocked[2] = true;
        } else if c_right == 'J' || c_right == '7' || c_right == '-' {
            forced[2] = true;
        }
    }

    (blocked, forced)
}

pub fn generate_all_possibilities_rec(
    k: usize,
    points_to_check: &[(usize, usize)],
    max_i: usize,
    max_j: usize,
    cmap: &CharMap,
    res: &mut Vec<CharMap>,
) {
    //println!("{k}");
    if k > 0 {
        let (oi, oj) = points_to_check[k - 1];
        if check_for_loop(&cmap, oi, oj).is_some() {
            //println!("Loop");
            //println!("{cmap}");
            return;
        }
    }

    if k >= points_to_check.len() {
        res.push(cmap.clone());
        return;
    }

    let (i, j) = points_to_check[k];
    //println!("I {i} J {j}");
    //println!("{cmap}");

    if cmap.get((i, j)) != Some('.') {
        generate_all_possibilities_rec(k + 1, points_to_check, max_i, max_j, cmap, res);
        return;
    }

    let (blocked, forced) = get_blocked_and_forced(i, j, max_i, max_j, cmap);

    if !blocked[0] && !blocked[3] && !forced[1] && !forced[2] {
        let mut new_cmap = cmap.clone();
        new_cmap.set((i, j), '|');
        while solve_possible(&mut new_cmap) > 0 {}
        generate_all_possibilities_rec(k + 1, points_to_check, max_i, max_j, &new_cmap, res);
    }
    if !blocked[0] && !blocked[1] && !forced[2] && !forced[3] {
        let mut new_cmap = cmap.clone();
        new_cmap.set((i, j), 'J');
        while solve_possible(&mut new_cmap) > 0 {}
        generate_all_possibilities_rec(k + 1, points_to_check, max_i, max_j, &new_cmap, res);
    }
    if !blocked[0] && !blocked[2] && !forced[1] && !forced[3] {
        let mut new_cmap = cmap.clone();
        new_cmap.set((i, j), 'L');
        while solve_possible(&mut new_cmap) > 0 {}
        generate_all_possibilities_rec(k + 1, points_to_check, max_i, max_j, &new_cmap, res);
    }
    if !blocked[1] && !blocked[2] && !forced[0] && !forced[3] {
        let mut new_cmap = cmap.clone();
        new_cmap.set((i, j), '-');
        while solve_possible(&mut new_cmap) > 0 {}
        generate_all_possibilities_rec(k + 1, points_to_check, max_i, max_j, &new_cmap, res);
    }
    if !blocked[3] && !blocked[2] && !forced[0] && !forced[1] {
        let mut new_cmap = cmap.clone();
        new_cmap.set((i, j), 'F');
        while solve_possible(&mut new_cmap) > 0 {}
        generate_all_possibilities_rec(k + 1, points_to_check, max_i, max_j, &new_cmap, res);
    }
    if !blocked[3] && !blocked[1] && !forced[0] && !forced[2] {
        let mut new_cmap = cmap.clone();
        new_cmap.set((i, j), '7');
        while solve_possible(&mut new_cmap) > 0 {}
        generate_all_possibilities_rec(k + 1, points_to_check, max_i, max_j, &new_cmap, res);
    }
}

pub fn find_zone_rec(
    cmap: &CharMap,
    i: usize,
    j: usize,
    visited: &mut Vec<Vec<bool>>,
    res: &mut Vec<(usize, usize)>,
) {
    if !cmap.is_valid_coords((i, j)) || visited[i][j] {
        return;
    }
    if cmap.get((i, j)) == Some('.') {
        visited[i][j] = true;
        res.push((i, j));
        if let Some((new_i, new_j)) = Top.move_to((i, j)) {
            find_zone_rec(cmap, new_i, new_j, visited, res);
        }
        if let Some((new_i, new_j)) = Left.move_to((i, j)) {
            find_zone_rec(cmap, new_i, new_j, visited, res);
        }
        if let Some((new_i, new_j)) = Right.move_to((i, j)) {
            find_zone_rec(cmap, new_i, new_j, visited, res);
        }
        if let Some((new_i, new_j)) = Bottom.move_to((i, j)) {
            find_zone_rec(cmap, new_i, new_j, visited, res);
        }
    }
}

pub fn merge_cmaps(cmap: &CharMap, cmap2: &CharMap) -> CharMap {
    let mut cmap3 = cmap.clone();
    for ((i, j, c1), (_, _, c2)) in cmap.iter().zip(cmap2.iter()) {
        if c1 == '.' && c2 != '.' {
            cmap3.set((i, j), c2);
        }
    }

    cmap3
}

pub fn match_zones_rec(
    k: usize,
    possibilities: &Vec<Vec<CharMap>>,
    zones: &Vec<Vec<(usize, usize)>>,
    cmap: CharMap,
) -> Option<CharMap> {
    if k == possibilities.len() {
        //println!("End");
        if let Some(steps) = check_for_loop(&cmap, 0, 0) {
            let coords_num = cmap.iter().filter(|(_, _, c)| *c != '#').count();
            if coords_num == steps {
                return Some(cmap);
            }
        } else {
            /* //println!()();
            //println!()("{cmap}");
            //println!()("No loop main");
            let (start_i, start_j) = zones[k - 1][0];
            if check_for_loop(&cmap, start_i, start_j) {
                //println!()("loop not on main");
            }*/
        }
        return None;
    } else if k > 0 {
        for (i, j) in &zones[k - 1] {
            if check_for_loop(&cmap, *i, *j).is_some() {
                //println!("Loop on non main");
                return None;
            }
        }
    }

    for p in possibilities[k].iter() {
        let new_map = merge_cmaps(&cmap, p);
        if let Some(res_map) = match_zones_rec(k + 1, possibilities, zones, new_map) {
            return Some(res_map);
        }
    }

    None
}

pub fn generate_all_possibilities(
    points_to_check: &[(usize, usize)],
    cmap: &CharMap,
) -> Vec<CharMap> {
    //println!()("Generating for: {}", points_to_check.len());
    let mut res = Vec::new();
    let (max_i, max_j) = cmap.size();
    generate_all_possibilities_rec(0, points_to_check, max_i, max_j, cmap, &mut res);
    res
}

pub fn match_zones_rec_max_k(
    k: usize,
    max_k: usize,
    possibilities: &Vec<Vec<CharMap>>,
    zones: &Vec<Vec<(usize, usize)>>,
    cmap: CharMap,
    results: &mut Vec<CharMap>,
) {
    if k == max_k {
        if check_for_loop(&cmap, 0, 0).is_none() {
            //println!()("{} paths", results.len());
            results.push(cmap);
        } else {
            //println!()("Refused END");
        }
        return;
    } else if k > 0 {
        for (i, j) in &zones[k - 1] {
            if check_for_loop(&cmap, *i, *j).is_some() {
                //println!("Loop on non main");
                //println!()("Refused MID");
                return;
            }
        }
    }

    for p in possibilities[k].iter() {
        let new_map = merge_cmaps(&cmap, p);
        match_zones_rec_max_k(k + 1, max_k, possibilities, zones, new_map, results);
    }
}

pub fn solution2(reader: BufReader<File>) -> usize {
    let mut cmap = CharMap::parse_map(reader);

    while solve_possible(&mut cmap) > 0 {}

    //println!()();
    //println!()("{cmap}");

    let mut old_poss_len = 10000;

    let mut zones;
    let mut possibilities;
    let mut i = 0;
    loop {
        //println!()("i: {i}");
        zones = Vec::new();
        let mut visited = cmap.clone_to_val(false);
        for (i, j, c) in cmap.iter() {
            if c == '.' && !visited[i][j] {
                let mut zone = Vec::new();
                find_zone_rec(&cmap, i, j, &mut visited, &mut zone);

                zones.push(zone);
            }
        }

        possibilities = zones
            .iter()
            .map(|zone| generate_all_possibilities(zone, &cmap))
            .collect::<Vec<Vec<CharMap>>>();

        /*for p in &possibilities {
            //println!()("---");
            for cm in p {
                //println!()();
                //println!()();
                //println!()("{cm}");
            }
        }*/

        let mut order = (0..possibilities.len()).collect::<Vec<usize>>();
        order.sort_by(|x, y| possibilities[*x].len().cmp(&possibilities[*y].len()));
        zones = order
            .iter()
            .map(|x| zones[*x].clone())
            .collect::<Vec<Vec<(usize, usize)>>>();
        possibilities.sort_by(|x, y| x.len().cmp(&y.len()));

        for cm in possibilities.iter().take_while(|x| x.len() == 1) {
            cmap = merge_cmaps(&cmap, &cm[0]);
        }
        if possibilities.len() < old_poss_len {
            old_poss_len = possibilities.len();
        } else {
            break;
        }
        i += 1;
    }

    /*println!()(
        "{:?}",
        possibilities
            .iter()
            .zip(zones.iter())
            .map(|(x, y)| (x.len(), y.len()))
            .collect::<Vec<(usize, usize)>>()
    );*/

    /*for (poss, zone) in possibilities.iter().zip(zones.iter()) {
        //println!()();
        //println!()();
        //println!()();
        //println!()("ZONE size {} elems: {zone:?}", zone.len());
        for cm in poss {
            //println!()();
            //println!()();
            let map_max = cm.size();
            let min_i = zone.iter().map(|x| x.0).min().unwrap().max(1) - 1;
            let max_i = zone.iter().map(|x| x.0).max().unwrap().min(map_max.0 - 2) + 1;
            let min_j = zone.iter().map(|x| x.1).min().unwrap().max(1) - 1;
            let max_j = zone.iter().map(|x| x.1).max().unwrap().min(map_max.1 - 2) + 1;

            //println!()("{min_i} {max_i} {min_j} {max_j}");
            for i in min_i..=max_i {
                for j in min_j..=max_j {
                    print!("{}", cmap.get((i, j)).unwrap());
                }
                print!("   ");
                for j in min_j..=max_j {
                    print!("{}", cm.get((i, j)).unwrap());
                }

                //println!()();
            }
        }
    }*/

    /*
    if let Some(last_index) = possibilities.iter().position(|x| x.len() > 2) {
        //println!()("Matching the twos");
        let mut res_maps = Vec::new();
        match_zones_rec_max_k(0, last_index, &possibilities, &zones, cmap, &mut res_maps);

        //println!()("{}", res_maps.len());
    }*/

    if let Some(cmap) = match_zones_rec(0, &possibilities, &zones, cmap) {
        return calculate_cost(&cmap);
    }

    0
}
