use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub enum Condition {
    Less(i64),
    More(i64),
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Command {
    value: i64,
    ctpye: char,
    cond: Option<Condition>,
}

pub fn read_commands(reader: BufReader<File>) -> Vec<Command> {
    let mut res = Vec::new();
    for line in reader.lines().map_while(Result::ok) {
        let split = line.split(' ').collect::<Vec<&str>>();

        let ctype = split[3].chars().nth(0).unwrap();

        res.push(Command {
            value: if ctype == '-' {
                split[2].parse::<i64>().unwrap()
            } else {
                split[4].parse::<i64>().unwrap()
            },
            ctpye: ctype,
            cond: if split.len() > 5 {
                Some(if split[7] == ">" {
                    Condition::More(split[8].parse::<i64>().unwrap())
                } else {
                    Condition::Less(split[8].parse::<i64>().unwrap())
                })
            } else {
                None
            },
        });
    }

    res
}

pub fn run_commands(commands: &Vec<Command>, mut acc: i64) -> i64 {
    for command in commands {
        match command.cond {
            Some(Condition::More(x)) => {
                if x >= acc {
                    continue;
                }
            }
            Some(Condition::Less(x)) => {
                if x <= acc {
                    continue;
                }
            }
            _ => {}
        }

        if command.ctpye == '-' {
            acc = command.value - acc;
        } else {
            acc = command.value + acc;
        }
    }

    acc
}

pub fn solution(reader: BufReader<File>) -> i64 {
    let commands = read_commands(reader);

    run_commands(&commands, 2026)
}

pub fn run_command_backwards(accs: Vec<i64>, command: &Command) -> Vec<i64> {
    let new_accs_iter = accs.iter().map(|acc| {
        if command.ctpye == '-' {
            command.value - acc
        } else {
            acc - command.value
        }
    });

    let mut new_accs: Vec<i64> = match command.cond {
        Some(Condition::More(x)) => new_accs_iter.filter(|new_acc| *new_acc > x).collect(),
        Some(Condition::Less(x)) => new_accs_iter.filter(|new_acc| *new_acc < x).collect(),
        _ => new_accs_iter.collect(),
    };

    let mut old_accs: Vec<i64> = match command.cond {
        Some(Condition::More(x)) => accs.iter().filter(|acc| **acc <= x).copied().collect(),
        Some(Condition::Less(x)) => accs.iter().filter(|acc| **acc >= x).copied().collect(),
        _ => vec![],
    };

    new_accs.append(&mut old_accs);

    new_accs
}

pub fn solution2(reader: BufReader<File>) -> usize {
    let commands = read_commands(reader);
    let mut res: Vec<i64> = Vec::new();

    res.push(2026);
    for (i, c) in commands.iter().enumerate().rev() {
        res = run_command_backwards(res, c);

        println!("{i}, {c:?} {}", res.len());
        /*if i % 5 == 0 {
            let hs = res.iter().copied().collect::<HashSet<i64>>();
            res = hs.iter().copied().collect::<Vec<i64>>();
            println!("HS:{i}, {c:?} {}", res.len());
        }*/
    }

    res.len()
    //(2 as u128).pow(commands.iter().filter(|x| x.cond.is_some()).count() as u32)
}
