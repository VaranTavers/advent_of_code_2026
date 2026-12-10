use std::{fs::File, io::BufReader};

use helper_lib::utils::{CharMap, Direction};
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

pub fn generate_values_for_cell(i: usize, j: usize, c: char) -> ([Int; 6], bool) {
    match c {
        '.' => (
            [
                Int::fresh_const(&format!("fg_{i}_{j}")),
                Int::fresh_const(&format!("vz_{i}_{j}")),
                Int::fresh_const(&format!("F_{i}_{j}")),
                Int::fresh_const(&format!("7_{i}_{j}")),
                Int::fresh_const(&format!("L_{i}_{j}")),
                Int::fresh_const(&format!("J_{i}_{j}")),
            ],
            true,
        ),
        '|' => (
            [
                Int::from_i64(1),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
            ],
            false,
        ),
        '-' => (
            [
                Int::from_i64(0),
                Int::from_i64(1),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
            ],
            false,
        ),
        'F' => (
            [
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(1),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
            ],
            false,
        ),
        '7' => (
            [
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(1),
                Int::from_i64(0),
                Int::from_i64(0),
            ],
            false,
        ),
        'L' => (
            [
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(1),
                Int::from_i64(0),
            ],
            false,
        ),
        'J' => (
            [
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(0),
                Int::from_i64(1),
            ],
            false,
        ),
        _ => (
            [
                Int::from_i64(0),
                Int::from_i64(0),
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
    CHARS[ids
        .iter()
        .map(|x| sols[*x].as_u64().unwrap())
        .position(|x| x != 0)
        .unwrap()]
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
    c: char,
) -> &'a Int {
    &context[vals[i][j][CHARS.iter().position(|x| *x == c).unwrap()]]
}

pub fn solution2(reader: BufReader<File>) -> usize {
    let mut cmap = CharMap::parse_map(reader);

    while solve_possible(&mut cmap) > 0 {}

    println!();
    println!("{cmap}");

    let solver = Solver::new();
    let mut context = Vec::new();

    let mut rows_vals = Vec::new();
    for (i, j, c) in cmap.iter() {
        let mut cols_vals = Vec::new();
        if j == 0 {
            if i != 0 {
                cols_vals = Vec::new();
            }
        }

        let (vars, unk) = generate_values_for_cell(i, j, c);
        let start_id = context.len();
        println!("");
        let ids = (0..vars.len())
            .map(|x| start_id + x)
            .collect::<Vec<usize>>();

        for var in vars {
            context.push(var);
        }
        if c != '#' && unk {
            solver.assert(
                (&context[start_id]
                    + &context[start_id + 1]
                    + &context[start_id + 2]
                    + &context[start_id + 3]
                    + &context[start_id + 4]
                    + &context[start_id + 5])
                    .eq(1),
            );
        }
        println!("{start_id} {} {:?}", context.len(), ids);

        cols_vals.push(ids);

        if j + 1 == cmap.size().1 {
            rows_vals.push(cols_vals);
        }
    }

    println!("{rows_vals:?}");

    let (max_i, max_j) = cmap.size();
    for (i, j, c) in cmap.iter() {
        if c == '.' {
            if i == 0 {
                solver.assert(get_val(&context, &rows_vals, i, j, '|').eq(0));
                solver.assert(get_val(&context, &rows_vals, i, j, 'L').eq(0));
                solver.assert(get_val(&context, &rows_vals, i, j, 'J').eq(0));
            } else {
            }

            if i == max_i - 1 {
                solver.assert(get_val(&context, &rows_vals, i, j, '|').eq(0));
                solver.assert(get_val(&context, &rows_vals, i, j, 'F').eq(0));
                solver.assert(get_val(&context, &rows_vals, i, j, '7').eq(0));

                solver.assert(
                    (get_val(&context, &rows_vals, i, j, 'L')
                        + get_val(&context, &rows_vals, i - 1, j, 'L')
                        + get_val(&context, &rows_vals, i - 1, j, '-')
                        + get_val(&context, &rows_vals, i - 1, j, 'J'))
                    .lt(2),
                );
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, 'J')
                        + get_val(&context, &rows_vals, i - 1, j, 'L')
                        + get_val(&context, &rows_vals, i - 1, j, '-')
                        + get_val(&context, &rows_vals, i - 1, j, 'J'))
                    .lt(2),
                );
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, '-')
                        + get_val(&context, &rows_vals, i - 1, j, 'F')
                        + get_val(&context, &rows_vals, i - 1, j, '|')
                        + get_val(&context, &rows_vals, i - 1, j, '7'))
                    .lt(2),
                );
            } else {
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, 'F')
                        + get_val(&context, &rows_vals, i + 1, j, 'F')
                        + get_val(&context, &rows_vals, i + 1, j, '-')
                        + get_val(&context, &rows_vals, i + 1, j, '7'))
                    .lt(2),
                );
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, '7')
                        + get_val(&context, &rows_vals, i + 1, j, 'F')
                        + get_val(&context, &rows_vals, i + 1, j, '-')
                        + get_val(&context, &rows_vals, i + 1, j, '7'))
                    .lt(2),
                );
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, '-')
                        + get_val(&context, &rows_vals, i + 1, j, 'L')
                        + get_val(&context, &rows_vals, i + 1, j, '|')
                        + get_val(&context, &rows_vals, i + 1, j, 'J'))
                    .lt(2),
                );
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, '|')
                        + get_val(&context, &rows_vals, i + 1, j, 'F')
                        + get_val(&context, &rows_vals, i + 1, j, '-')
                        + get_val(&context, &rows_vals, i + 1, j, '7'))
                    .lt(2),
                );
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, 'L')
                        + get_val(&context, &rows_vals, i + 1, j, '|')
                        + get_val(&context, &rows_vals, i + 1, j, 'L')
                        + get_val(&context, &rows_vals, i + 1, j, 'J'))
                    .lt(2),
                );
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, 'J')
                        + get_val(&context, &rows_vals, i + 1, j, '|')
                        + get_val(&context, &rows_vals, i + 1, j, 'L')
                        + get_val(&context, &rows_vals, i + 1, j, 'J'))
                    .lt(2),
                );
            }

            if j == 0 {
                solver.assert(get_val(&context, &rows_vals, i, j, '-').eq(0));
                solver.assert(get_val(&context, &rows_vals, i, j, '7').eq(0));
                solver.assert(get_val(&context, &rows_vals, i, j, 'J').eq(0));
            } else {
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, 'F')
                        + get_val(&context, &rows_vals, i, j, 'L')
                        + get_val(&context, &rows_vals, i, j, '-')
                        + get_val(&context, &rows_vals, i, j, 'F'))
                    .lt(2),
                );
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, '7')
                        + get_val(&context, &rows_vals, i, j - 1, '7')
                        + get_val(&context, &rows_vals, i, j - 1, '|')
                        + get_val(&context, &rows_vals, i, j - 1, 'J'))
                    .lt(2),
                );
                solver.assert(
                    (get_val(&context, &rows_vals, i, j, '-')
                        + get_val(&context, &rows_vals, i, j - 1, 'L')
                        + get_val(&context, &rows_vals, i, j - 1, '|')
                        + get_val(&context, &rows_vals, i, j - 1, 'J'))
                    .lt(2),
                );
            }

            if j == max_j - 1 {
                solver.assert(get_val(&context, &rows_vals, i, j, '-').eq(0));
                solver.assert(get_val(&context, &rows_vals, i, j, 'F').eq(0));
                solver.assert(get_val(&context, &rows_vals, i, j, 'L').eq(0));
            } else {
            }
        }
    }

    println!("{:?}", context);
    for solution in solver.into_solutions(context, true).take(2) {
        println!("{solution:?}");
        let mut cmap_c = cmap.clone();
        z3_sol_to_cmap(&rows_vals, &mut cmap_c, &solution);

        println!();
        println!("{cmap_c}");
    }
    // Annyi bemenő, ahány kimenő minden sorban és oszlopban és arra egy solver?

    calculate_cost(&cmap)
}
