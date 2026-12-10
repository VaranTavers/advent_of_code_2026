use std::{fs::File, io::BufReader};

use helper_lib::utils::{
    CharMap,
    Direction::{self, Bottom, Left, Right, Top},
};
use z3::{Solver, ast::Int};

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

static CHARS: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

pub fn generate_values_for_cell(i: usize, j: usize, c: char) -> ([Int; 4], bool) {
    match c {
        '.' => (
            [
                Int::fresh_const(&format!("up_{i}_{j}")),
                Int::fresh_const(&format!("left_{i}_{j}")),
                Int::fresh_const(&format!("right_{i}_{j}")),
                Int::fresh_const(&format!("down_{i}_{j}")),
            ],
            true,
        ),
        '|' => (
            [
                Int::from_i64(1),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(1),
            ],
            false,
        ),
        '-' => (
            [
                Int::from_i64(0),
                Int::from_i64(1),
                Int::from_i64(1),
                Int::from_i64(0),
            ],
            false,
        ),
        'F' => (
            [
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(1),
                Int::from_i64(1),
            ],
            false,
        ),
        '7' => (
            [
                Int::from_i64(0),
                Int::from_i64(1),
                Int::from_i64(0),
                Int::from_i64(1),
            ],
            false,
        ),
        'L' => (
            [
                Int::from_i64(1),
                Int::from_i64(0),
                Int::from_i64(1),
                Int::from_i64(0),
            ],
            false,
        ),
        'J' => (
            [
                Int::from_i64(1),
                Int::from_i64(1),
                Int::from_i64(0),
                Int::from_i64(0),
            ],
            false,
        ),
        _ => (
            [
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
            ],
            false,
        ),
    }
}

pub fn z3_group_to_c(ids: &Vec<usize>, sols: &Vec<Int>) -> char {
    let vals = ids
        .iter()
        .map(|x| sols[*x].as_u64().unwrap())
        .collect::<Vec<u64>>();
    match (vals[0], vals[1], vals[2], vals[3]) {
        (1, 0, 0, 1) => '|',
        (0, 1, 1, 0) => '-',
        (0, 0, 1, 1) => 'F',
        (0, 1, 0, 1) => '7',
        (1, 0, 1, 0) => 'L',
        (1, 1, 0, 0) => 'J',
        _ => panic!("{vals:?}"),
    }
}

pub fn z3_sol_to_cmap(vals: &Vec<Vec<Vec<usize>>>, cmap: &mut CharMap, sols: &Vec<Int>) {
    let mut changes = Vec::new();
    for (i, j, c) in cmap.iter() {
        if c == '.' {
            changes.push((i, j, z3_group_to_c(&vals[i][j], sols)));
        }
    }
    for (i, j, c) in changes {
        cmap.set((i, j), c);
    }
}

pub fn get_val<'a>(
    context: &'a Vec<Int>,
    vals: &Vec<Vec<Vec<usize>>>,
    i: usize,
    j: usize,
    d: Direction,
) -> &'a Int {
    &context[vals[i][j][d.to_index()]]
}

pub fn check_for_good_loop(cmap: &CharMap) -> bool {
    let mut visited = cmap.map_to(|c| *c == '#');
    let mut i = 1;
    let mut j = 0;
    let mut d = Bottom;
    visited[0][0] = true;
    while !visited[i][j] {
        visited[i][j] = true;
        //println!("{i} {j} {d:?} {}", cmap.get((i, j)).unwrap());
        match cmap.get((i, j)).unwrap() {
            '|' => {
                (i, j) = d.move_to((i, j)).unwrap();
            }
            '-' => {
                (i, j) = d.move_to((i, j)).unwrap();
            }

            'F' => match d {
                Left => {
                    d = Bottom;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                Top => {
                    d = Right;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                _ => panic!("Wrong direction F {d:?}"),
            },
            '7' => match d {
                Right => {
                    d = Bottom;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                Top => {
                    d = Left;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                _ => panic!("Wrong direction 7 {d:?}"),
            },
            'L' => match d {
                Left => {
                    d = Top;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                Bottom => {
                    d = Right;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                _ => panic!("Wrong direction L {d:?}"),
            },
            'J' => match d {
                Right => {
                    d = Top;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                Bottom => {
                    d = Left;
                    (i, j) = d.move_to((i, j)).unwrap();
                }
                _ => panic!("Wrong direction J {d:?}"),
            },
            c => panic!("Wrong character {i} {j} {c}"),
        }
    }

    !visited.iter().any(|x| x.iter().any(|y| !y))
}

pub fn solution2(reader: BufReader<File>) -> usize {
    let mut cmap = CharMap::parse_map(reader);

    while solve_possible(&mut cmap) > 0 {}

    println!();
    println!("{cmap}");

    let solver = Solver::new();
    let mut context = Vec::new();

    let (max_i, max_j) = cmap.size();
    let mut rows_vals = Vec::new();

    for i in 0..max_i {
        let mut cols_vals = Vec::new();
        for j in 0..max_j {
            let c = cmap.get((i, j)).unwrap();
            let (vars, unk) = generate_values_for_cell(i, j, c);
            let start_id = context.len();
            //println!("");
            let ids = (0..vars.len())
                .map(|x| start_id + x)
                .collect::<Vec<usize>>();

            for var in vars {
                context.push(var);
            }
            if c != '#' && unk {
                solver.assert(&context[start_id].le(1));
                solver.assert(&context[start_id + 1].le(1));
                solver.assert(&context[start_id + 2].le(1));
                solver.assert(&context[start_id + 3].le(1));
                solver.assert(&context[start_id].ge(0));
                solver.assert(&context[start_id + 1].ge(0));
                solver.assert(&context[start_id + 2].ge(0));
                solver.assert(&context[start_id + 3].ge(0));
                solver.assert(
                    (&context[start_id]
                        + &context[start_id + 1]
                        + &context[start_id + 2]
                        + &context[start_id + 3])
                        .eq(2),
                );
            }
            //println!("{start_id} {} {:?}", context.len(), ids);

            cols_vals.push(ids);
        }

        rows_vals.push(cols_vals);
    }

    /*
    for i in 1..max_i - 1 {
        let mut s1 = Int::from_u64(0);
        let mut s2 = Int::from_u64(0);
        for j in 0..max_j {
            s1 += get_val(&context, &rows_vals, i, j, Direction::Top);
            s2 += get_val(&context, &rows_vals, i, j, Direction::Bottom);
        }

        solver.assert(s1.gt(0));
        solver.assert(s2.gt(0));
        solver.assert(s1.eq(s2));
    }

    for j in 1..max_j - 1 {
        let mut s1 = Int::from_u64(0);
        let mut s2 = Int::from_u64(0);
        for i in 0..max_i {
            s1 += get_val(&context, &rows_vals, i, j, Direction::Left);
            s2 += get_val(&context, &rows_vals, i, j, Direction::Right);
        }

        solver.assert(s1.gt(0));
        solver.assert(s2.gt(0));
        solver.assert(s1.eq(s2));
    } */

    for (i, j, c) in cmap.iter() {
        if c == '.' {
            if i == 0 {
                solver.assert(get_val(&context, &rows_vals, i, j, Direction::Top).eq(0));
            } else {
                solver.assert(
                    get_val(&context, &rows_vals, i, j, Direction::Top).eq(get_val(
                        &context,
                        &rows_vals,
                        i - 1,
                        j,
                        Direction::Bottom,
                    )),
                );
            }

            if i == max_i - 1 {
                solver.assert(get_val(&context, &rows_vals, i, j, Direction::Bottom).eq(0));
            } else {
                solver.assert(
                    get_val(&context, &rows_vals, i, j, Direction::Bottom).eq(get_val(
                        &context,
                        &rows_vals,
                        i + 1,
                        j,
                        Direction::Top,
                    )),
                );
            }

            if j == 0 {
                solver.assert(get_val(&context, &rows_vals, i, j, Direction::Left).eq(0));
            } else {
                solver.assert(
                    get_val(&context, &rows_vals, i, j, Direction::Left).eq(get_val(
                        &context,
                        &rows_vals,
                        i,
                        j - 1,
                        Direction::Right,
                    )),
                );
            }

            if j == max_j - 1 {
                solver.assert(get_val(&context, &rows_vals, i, j, Direction::Right).eq(0));
            } else {
                solver.assert(
                    get_val(&context, &rows_vals, i, j, Direction::Right).eq(get_val(
                        &context,
                        &rows_vals,
                        i,
                        j + 1,
                        Direction::Left,
                    )),
                );
            }
        }
    }

    //println!("{:?}", context);
    for solution in solver.into_solutions(context, true) {
        //println!("{solution:?}");
        let mut cmap_c = cmap.clone();
        z3_sol_to_cmap(&rows_vals, &mut cmap_c, &solution);

        /*println!();
        println!("{cmap_c}");
        println!("{}", calculate_cost(&cmap_c));
        println!("{}", check_for_good_loop(&cmap_c));*/
        if check_for_good_loop(&cmap_c) {
            println!("{cmap_c}");
            return calculate_cost(&cmap_c);
        }
    }

    0
}
