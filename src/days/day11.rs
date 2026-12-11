use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

use crate::days::day11::Condition::{Less, More};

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

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug, Clone, Copy)]
pub struct Interval {
    pub start: i64,
    pub end: i64,
}

pub enum ReverseCommandResult {
    Single(Interval),
    Double(Interval, Interval),
    None,
}

impl Interval {
    pub fn get_length(&self) -> i64 {
        return self.end - self.start + 1;
    }

    pub fn intersects_or_neighbor(&self, other: &Interval) -> bool {
        return !(other.end + 1 < self.start || other.start - 1 > self.end);
    }

    pub fn combine_intersect_or_neighbor(&self, other: &Interval) -> Interval {
        Interval {
            start: self.start.min(other.start),
            end: (self.end.max(other.end)),
        }
    }

    pub fn apply_reverse_command(&self, command: &Command) -> ReverseCommandResult {
        let new_int = if command.ctpye == '-' {
            Interval {
                start: command.value - self.end,
                end: command.value - self.start,
            }
        } else {
            Interval {
                start: self.start - command.value,
                end: self.end - command.value,
            }
        };

        match command.cond {
            Some(Less(x)) => {
                if x > new_int.start && x <= new_int.end {
                    let less_int = Interval {
                        start: new_int.start,
                        end: x - 1,
                    };
                    let more_int = Interval {
                        start: x,
                        end: self.end,
                    };
                    if less_int.get_length() < 1 && more_int.get_length() < 1 {
                        ReverseCommandResult::None
                    } else if more_int.get_length() < 1 {
                        ReverseCommandResult::Single(less_int)
                    } else if less_int.get_length() < 1 {
                        ReverseCommandResult::Single(more_int)
                    } else {
                        ReverseCommandResult::Double(less_int, more_int)
                    }
                } else if x <= new_int.start {
                    ReverseCommandResult::Single(*self)
                } else {
                    ReverseCommandResult::Single(new_int)
                }
            }
            Some(More(x)) => {
                if x >= new_int.start && x < new_int.end {
                    let less_int = Interval {
                        start: self.start,
                        end: x,
                    };
                    let more_int = Interval {
                        start: x + 1,
                        end: new_int.end,
                    };

                    if less_int.get_length() < 1 && more_int.get_length() < 1 {
                        ReverseCommandResult::None
                    } else if more_int.get_length() < 1 {
                        ReverseCommandResult::Single(less_int)
                    } else if less_int.get_length() < 1 {
                        ReverseCommandResult::Single(more_int)
                    } else {
                        ReverseCommandResult::Double(less_int, more_int)
                    }
                } else if x < new_int.start {
                    ReverseCommandResult::Single(new_int)
                } else {
                    ReverseCommandResult::Single(*self)
                }
            }
            None => ReverseCommandResult::Single(new_int),
        }
    }
}

pub fn insert_into_interval_vec(ints: &mut Vec<Interval>, val: Interval) {
    let mut combine = false;
    let mut index = 0;
    for (i, int_i) in ints.iter().enumerate() {
        if int_i.intersects_or_neighbor(&val) {
            combine = true;
            index = i;
            break;
        }
        if int_i.start > val.end {
            if i > 0 {
                index = i - 1;
            }
            break;
        }
    }

    if combine {
        ints[index] = ints[index].combine_intersect_or_neighbor(&val);
    } else {
        ints.insert(index, val);
    }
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

        println!("{i}, {c:?} {res:?}");
        /*if i % 5 == 0 {
            let hs = res.iter().copied().collect::<HashSet<i64>>();
            res = hs.iter().copied().collect::<Vec<i64>>();
            println!("HS:{i}, {c:?} {}", res.len());
        }*/
    }

    res.len()
    //(2 as u128).pow(commands.iter().filter(|x| x.cond.is_some()).count() as u32)
}
