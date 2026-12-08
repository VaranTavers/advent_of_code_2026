use std::{
    collections::{HashMap, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
};

use crate::days::day7::Reference::{Absolute, Between, Continuation, Relative};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Reference {
    Absolute(i64, i64),
    Relative(i64, i64, String),
    Between(String, String),
    Continuation(String, String),
}

pub fn read_instructions(reader: BufReader<File>) -> HashMap<String, Reference> {
    let mut res = HashMap::new();
    for line in reader.lines().map_while(Result::ok) {
        let split = line.split(' ').collect::<Vec<&str>>();

        let key = split[0].to_string();
        match split[2] {
            "at" => {
                let coords = split[3]
                    .split(',')
                    .map(|x| x.parse::<i64>().unwrap())
                    .collect::<Vec<i64>>();
                res.insert(key, Absolute(coords[0], coords[1]));
            }
            "between" => {
                res.insert(key, Between(split[3].to_string(), split[5].to_string()));
            }
            _ => {
                let coords = split[2]
                    .split(',')
                    .map(|x| x.parse::<i64>().unwrap())
                    .collect::<Vec<i64>>();
                res.insert(key, Relative(coords[0], coords[1], split[4].to_string()));
            }
        }
    }

    res
}

pub fn solver(instructions: &mut HashMap<String, Reference>, to_solve: &String) -> (i64, i64) {
    //println!("{instructions:?}");
    let inst = instructions
        .get(to_solve)
        .expect(&format!("{to_solve} not found"))
        .clone();

    match inst {
        Absolute(x, y) => {
            return (x, y);
        }
        Relative(dx, dy, p) => {
            let (ox, oy) = solver(instructions, &p);

            instructions.insert(to_solve.clone(), Absolute(ox + dx, oy + dy));
            return (ox + dx, oy + dy);
        }
        Between(p1, p2) => {
            let (x1, y1) = solver(instructions, &p1);
            let (x2, y2) = solver(instructions, &p2);

            instructions.insert(to_solve.clone(), Absolute((x1 + x2) / 2, (y1 + y2) / 2));
            return ((x1 + x2) / 2, (y1 + y2) / 2);
        }
        Continuation(p1, p2) => {
            let (x1, y1) = solver(instructions, &p1);
            let (x2, y2) = solver(instructions, &p2);

            instructions.insert(
                to_solve.clone(),
                Absolute(x1 + (x2 - x1) * 2, y1 + (y2 - y1) * 2),
            );
            return (x1 + (x2 - x1) * 2, y1 + (y2 - y1) * 2);
        }
    }
}

pub fn solution(reader: BufReader<File>) -> (i64, i64) {
    let mut instructions = read_instructions(reader);

    solver(&mut instructions, &"SHOVEL".to_string())
}

pub fn read_instructions_2(reader: BufReader<File>) -> HashMap<String, VecDeque<Reference>> {
    let mut res = HashMap::new();

    for line in reader.lines().map_while(Result::ok) {
        let split = line.split(' ').collect::<Vec<&str>>();

        let key = split[0].to_string();
        match split[2] {
            "at" => {
                let coords = split[3]
                    .split(',')
                    .map(|x| x.parse::<i64>().unwrap())
                    .collect::<Vec<i64>>();
                let v_res: &mut VecDeque<Reference> = res.entry(key.clone()).or_default();
                v_res.push_back(Absolute(coords[0], coords[1]));
            }
            "between" => {
                let v_res = res.entry(key.clone()).or_default();
                v_res.push_back(Between(split[3].to_string(), split[5].to_string()));
                let v_res2: &mut VecDeque<Reference> = res.entry(split[3].to_string()).or_default();
                v_res2.push_back(Continuation(split[5].to_string(), key.clone()));
                let v_res3: &mut VecDeque<Reference> = res.entry(split[5].to_string()).or_default();
                v_res3.push_back(Continuation(split[3].to_string(), key));
            }
            _ => {
                let coords = split[2]
                    .split(',')
                    .map(|x| x.parse::<i64>().unwrap())
                    .collect::<Vec<i64>>();
                let v_res = res.entry(key.clone()).or_default();
                v_res.push_back(Relative(coords[0], coords[1], split[4].to_string()));
                let v_res2 = res.entry(split[4].to_string()).or_default();
                v_res2.push_back(Relative(-coords[0], -coords[1], key));
            }
        }
    }

    res
}

pub fn get_references_copy(
    instructions: &mut HashMap<String, VecDeque<Reference>>,
    p: &String,
) -> VecDeque<Reference> {
    instructions
        .get(p)
        .unwrap()
        .iter()
        .cloned()
        .collect::<VecDeque<Reference>>()
}

static LOG: bool = true;

pub fn solver_2(
    instructions: &mut HashMap<String, VecDeque<Reference>>,
    to_solve: &String,
    calls: &mut Vec<String>,
    k: usize,
) -> Option<(i64, i64)> {
    //println!("{to_solve}, {calls:?}");

    if calls.contains(to_solve) {
        if let Absolute(x, y) = instructions.get(to_solve).unwrap().get(0).unwrap() {
            return Some((*x, *y));
        }
        return None;
    }

    while k < calls.len() {
        calls.pop();
    }

    let relevant_instructions = instructions.get(to_solve).unwrap().clone();
    //println!("{relevant_instructions:?}");
    for (inst_i, inst) in relevant_instructions.iter().enumerate() {
        match inst {
            Absolute(x, y) => {
                if LOG {
                    //println!("{to_solve} is absolute");
                }
                return Some((*x, *y));
            }
            Relative(dx, dy, p) => {
                calls.push(to_solve.clone());
                if let Some((ox, oy)) = solver_2(instructions, &p, calls, k + 1) {
                    let v_res = instructions.entry(to_solve.clone()).or_default();
                    if LOG {
                        println!("{to_solve} got value from Relative calculation {p}");
                    }
                    v_res.push_front(Absolute(ox + dx, oy + dy));
                    calls.pop();
                    return Some((ox + dx, oy + dy));
                }
                calls.pop();
            }
            Between(p1, p2) => {
                calls.push(to_solve.clone());
                if let Some((x1, y1)) = solver_2(instructions, &p1, calls, k + 1) {
                    if let Some((x2, y2)) = solver_2(instructions, &p2, calls, k + 1) {
                        let v_res = instructions.entry(to_solve.clone()).or_default();
                        if LOG {
                            println!("{to_solve} got value from Between  calculation {p1} {p2}");
                        }
                        v_res.push_front(Absolute((x1 + x2) / 2, (y1 + y2) / 2));
                        calls.pop();
                        return Some(((x1 + x2) / 2, (y1 + y2) / 2));
                    }
                }
                let insts_p1 = get_references_copy(instructions, &p1);
                let insts_p2 = get_references_copy(instructions, &p2);
                for inst_p1 in &insts_p1 {
                    if let Continuation(a, b) = inst_p1 {
                        if a != to_solve && b != to_solve {
                            if *a == *p2 {
                                if let Some((x3, y3)) = solver_2(instructions, b, calls, k + 1) {
                                    let v_res = instructions.entry(to_solve.clone()).or_default();
                                    if LOG {
                                        println!(
                                            "{to_solve} got value from Between copy calculation {p1} {p2} {b}"
                                        );
                                    }
                                    v_res.push_front(Absolute(x3, y3));
                                    return Some((x3, y3));
                                }
                            } else if *b == *p2 {
                                if let Some((x3, y3)) = solver_2(instructions, a, calls, k + 1) {
                                    let v_res = instructions.entry(to_solve.clone()).or_default();
                                    if LOG {
                                        println!(
                                            "{to_solve} got value from Between copy calculation {p1} {p2} {a}"
                                        );
                                    }
                                    v_res.push_front(Absolute(x3, y3));
                                    return Some((x3, y3));
                                }
                            }
                        }
                    }
                    if let Relative(dx1, dy1, p3) = inst_p1 {
                        for inst_p2 in &insts_p2 {
                            if let Relative(dx2, dy2, p4) = inst_p2 {
                                if dx1 == dx2 && dy1 == dy2 && p3 != p4 {
                                    let insts_p3 = get_references_copy(instructions, &p3);
                                    for inst_p3 in &insts_p3 {
                                        if let Continuation(p5, p6) = inst_p3 {
                                            /*println!(
                                                "{calls:?} {to_solve} {p1} {p2} -> {p3} ({inst_p3:?}) {p4} -> {p5} {p6}"
                                            );*/
                                            if p5 == p4 {
                                                if let Some((x6, y6)) =
                                                    solver_2(instructions, p6, calls, k + 1)
                                                {
                                                    println!("ret?");
                                                    let v_res = instructions
                                                        .entry(to_solve.clone())
                                                        .or_default();
                                                    if LOG {
                                                        println!(
                                                            "{to_solve} got value from Between + dx calculation {p1} {p2} {p3} {p4} {p6}"
                                                        );
                                                    }
                                                    v_res.push_front(Absolute(x6 + dx1, y6 + dy1));
                                                    calls.pop();
                                                    return Some((x6 + dx1, y6 + dy1));
                                                }
                                            } else if p6 == p4 {
                                                if let Some((x5, y5)) =
                                                    solver_2(instructions, p5, calls, k + 1)
                                                {
                                                    println!("ret?");
                                                    let v_res = instructions
                                                        .entry(to_solve.clone())
                                                        .or_default();
                                                    if LOG {
                                                        println!(
                                                            "{to_solve} got value from Between + dx calculation {p1} {p2} {p3} {p4} {p5}"
                                                        );
                                                    }
                                                    v_res.push_front(Absolute(x5 + dx1, y5 + dy1));
                                                    calls.pop();
                                                    return Some((x5 + dx1, y5 + dy1));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                for inst2 in relevant_instructions.iter().skip(inst_i) {
                    if let Continuation(p3, p4) = inst2 {
                        if (p3 == p2 && p4 == p1) || (p3 == p1 && p4 == p2) {
                            println!("jojojo");
                            if let Some((x1, y1)) = solver_2(instructions, p1, calls, k + 1) {
                                println!("tttret?");
                                let v_res = instructions.entry(to_solve.clone()).or_default();
                                if LOG {
                                    println!(
                                        "{to_solve} got value from Between + Continuation calculation {p1} {p2}"
                                    );
                                }
                                v_res.push_front(Absolute(x1, y1));
                                calls.pop();
                                return Some((x1, y1));
                            }
                            if let Some((x2, y2)) = solver_2(instructions, p2, calls, k + 1) {
                                println!("tttret?");
                                let v_res = instructions.entry(to_solve.clone()).or_default();
                                if LOG {
                                    println!(
                                        "{to_solve} got value from Between + Continuation calculation {p1} {p2}"
                                    );
                                }
                                v_res.push_front(Absolute(x2, y2));
                                calls.pop();
                                return Some((x2, y2));
                            }
                        }
                    }
                }
                calls.pop();
            }
            Continuation(p1, p2) => {
                calls.push(to_solve.clone());
                if to_solve == "BHKT" {
                    println!("BHKT: {p1} {p2}");
                    println!("{:?} {calls:?}", solver_2(instructions, &p1, calls, k + 1))
                }

                if let Some((x1, y1)) = solver_2(instructions, &p1, calls, k + 1) {
                    println!("BHKT: {p1} p {p2}",);
                    if let Some((x2, y2)) = solver_2(instructions, &p2, calls, k + 1) {
                        {
                            println!("BHKT: {p1} p {p2} p");
                            let v_res = instructions.entry(to_solve.clone()).or_default();
                            if LOG {
                                println!(
                                    "{to_solve} got value from Continuation calculation {p1} {p2}"
                                );
                            }
                            v_res.push_front(Absolute(x1 + (x2 - x1) * 2, y1 + (y2 - y1) * 2));

                            calls.pop();
                            return Some((x1 + (x2 - x1) * 2, y1 + (y2 - y1) * 2));
                        }
                    }
                }
                for inst2 in relevant_instructions.iter().skip(inst_i) {
                    if let Continuation(p3, p4) = inst2 {
                        if (p3 == p1 && p4 != p2) || (p3 == p2 && p4 != p1) {
                            if let Some((x4, y4)) = solver_2(instructions, &p4, calls, k + 1) {
                                let v_res = instructions.entry(to_solve.clone()).or_default();
                                if LOG {
                                    println!(
                                        "{to_solve} got value from Continuation symmetry {p1} {p2} {p4}"
                                    );
                                }
                                v_res.push_front(Absolute(x4, y4));
                                calls.pop();
                                return Some((x4, y4));
                            }
                        } else if (p4 == p1 && p3 != p2) || (p4 == p2 && p3 != p1) {
                            if let Some((x3, y3)) = solver_2(instructions, &p3, calls, k + 1) {
                                let v_res = instructions.entry(to_solve.clone()).or_default();
                                if LOG {
                                    println!(
                                        "{to_solve} got value from Continuation symmetry {p1} {p2} {p3}"
                                    );
                                }
                                v_res.push_front(Absolute(x3, y3));
                                calls.pop();
                                return Some((x3, y3));
                            }
                        }
                    }
                }

                let insts_p1 = get_references_copy(instructions, p1);
                for inst_p1 in &insts_p1 {
                    if let Continuation(p3, p4) = inst_p1 {
                        if p3 == p2 && p4 != to_solve {
                            if let Some((x4, y4)) = solver_2(instructions, &p4, calls, k + 1) {
                                let v_res = instructions.entry(to_solve.clone()).or_default();
                                if LOG {
                                    println!(
                                        "{to_solve} got value from Continuation symmetry chained {p1} {p2} {p4}"
                                    );
                                }
                                v_res.push_front(Absolute(x4, y4));
                                calls.pop();
                                return Some((x4, y4));
                            }
                        } else if p4 == p2 && p1 != to_solve {
                            if let Some((x3, y3)) = solver_2(instructions, &p3, calls, k + 1) {
                                let v_res = instructions.entry(to_solve.clone()).or_default();
                                if LOG {
                                    println!(
                                        "{to_solve} got value from Continuation symmetry chained {p1} {p2} {p3}"
                                    );
                                }
                                v_res.push_front(Absolute(x3, y3));
                                calls.pop();
                                return Some((x3, y3));
                            }
                        }
                    }
                }
                /*let insts_p1 = get_references_copy(instructions, &p1);
                for inst_p1 in &insts_p1 {
                    if let Between(a, b) = inst_p1 {
                        if a != to_solve && b != to_solve {
                            if a == p2 {
                                if let Some((x3, y3)) = solver_2(instructions, b, calls) {
                                    let v_res = instructions.entry(to_solve.clone()).or_default();
                                    println!(
                                        "{to_solve} got value from Continuation copy {p1} {p2} {b}"
                                    );
                                    v_res.push_front(Absolute(x3, y3));
                                    calls.pop();
                                    return Some((x3, y3));
                                }
                            } else if b == p2 {
                                if let Some((x3, y3)) = solver_2(instructions, a, calls) {
                                    let v_res = instructions.entry(to_solve.clone()).or_default();
                                    println!(
                                        "{to_solve} got value from Continuation copy {p1} {p2} {a}"
                                    );
                                    v_res.push_front(Absolute(x3, y3));
                                    calls.pop();
                                    return Some((x3, y3));
                                }
                            }
                        }
                    }
                }*/
                calls.pop();
            }
        }
    }

    None
}

pub fn solution2(reader: BufReader<File>) -> (i64, i64) {
    let mut instructions = read_instructions_2(reader);
    let mut commands = Vec::new();

    let mut keys = instructions.keys().cloned().collect::<Vec<String>>();

    keys.sort();

    for key in keys.iter() {
        solver_2(&mut instructions, key, &mut commands, 0);
    }

    println!("----------");
    println!(
        "{commands:?}, {:?}",
        solver_2(&mut instructions, &"BHKT".to_string(), &mut commands, 0)
    );
    println!("----------");
    solver_2(&mut instructions, &"X".to_string(), &mut commands, 0);
    /*while simplify(&mut instructions, &mut replacements, &keys) {
        if solver_2(
            &mut instructions,
            &"X".to_string(),
            &mut commands,
            &replacements,
        )
        .is_some()
        {
            break;
        }
    }*/

    println!(
        "BHKT{:?}",
        get_references_copy(&mut instructions, &"BHKT".to_string())
    );
    println!(
        "BN{:?}",
        get_references_copy(&mut instructions, &"BN".to_string())
    );
    /*println!(
        "{:?}",
        solver_2(&mut instructions, &"CW".to_string(), &mut commands)
    );*/

    println!(
        "{} / {}",
        instructions
            .values()
            .filter(|x| x.iter().any(|y| matches!(y, Absolute { .. })))
            .count(),
        instructions.values().count()
    );

    println!(
        "UNREACHABLE: {:?}",
        instructions
            .iter()
            .filter(|(_k, x)| !x.iter().any(|y| matches!(y, Absolute { .. })))
            .map(|(k, _)| k)
            .collect::<Vec<&String>>()
    );

    for (i, k1) in keys.iter().enumerate() {
        for (j, k2) in keys.iter().enumerate() {
            let mut related = false;
            for inst in instructions.get(k2).unwrap() {
                match inst {
                    Relative(_, _, k3) => {
                        if k3 == k1 {
                            related = true;
                        }
                    }
                    Between(k3, k4) => {
                        if k3 == k1 || k4 == k1 {
                            related = true;
                        }
                    }
                    Continuation(k3, k4) => {
                        if k3 == k1 || k4 == k1 {
                            related = true;
                        }
                    }
                    _ => {}
                }
            }

            if related {
                println!("{i},{j},1");
            }
        }
    }

    for (i, k1) in keys.iter().enumerate() {
        println!(
            "{i} {k1} {}",
            if instructions
                .get(k1)
                .unwrap()
                .iter()
                .any(|y| matches!(y, Absolute { .. }))
            {
                1
            } else {
                0
            }
        )
    }
    /*
    for (i, k1) in keys.iter().enumerate() {
        let k_n = get_non_replaced(&replacements, k1);
        let val = instructions
            .get(k_n)
            .unwrap()
            .iter()
            .find(|x| matches!(x, Reference::Absolute { .. }));
        if let Some(Absolute(x1, y1)) = val {
            println!("{k1}-> {k_n} ABS: {x1}, {y1}");
        }
    }

    for k1 in &keys {
        if instructions
            .get(k1)
            .unwrap()
            .iter()
            .filter(|x| matches!(x, Between { .. }))
            .count()
            == 2
        {
            println!("{k1}");
            let val = instructions
                .get(k1)
                .unwrap()
                .iter()
                .find(|x| matches!(x, Reference::Absolute { .. }));
            if let Some(Absolute(x1, y1)) = val {
                println!("{x1}, {y1}");
            }
        }
    }

    for k1 in &keys {
        let val = instructions
            .get(k1)
            .unwrap()
            .iter()
            .find(|x| matches!(x, Reference::Absolute { .. }));

        if let Some(Absolute(x1, y1)) = val {
            for k2 in &keys {
                for k3 in &keys {
                    for k4 in &keys {
                        for k5 in &keys {}
                    }
                }
            }
        }
    }*/

    solver_2(&mut instructions, &"X".to_string(), &mut commands, 0).unwrap_or((-1, -1))
}
