use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

use crate::days::day11::{
    Condition::{Less, More},
    ReverseCommandResult::Single,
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
                let less_int = Interval {
                    start: new_int.start,
                    end: (x - 1).min(new_int.end),
                };
                let more_int = Interval {
                    start: x.max(self.start),
                    end: self.end,
                };
                //println!("{less_int:?} {more_int:?}");
                if less_int.get_length() < 1 && more_int.get_length() < 1 {
                    ReverseCommandResult::None
                } else if more_int.get_length() < 1 {
                    ReverseCommandResult::Single(less_int)
                } else if less_int.get_length() < 1 {
                    ReverseCommandResult::Single(more_int)
                } else {
                    ReverseCommandResult::Double(less_int, more_int)
                }
            }
            Some(More(x)) => {
                let less_int = Interval {
                    start: self.start,
                    end: x.min(self.end),
                };
                let more_int = Interval {
                    start: (x + 1).max(new_int.start),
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
            break;
        }
        index = i + 1;
    }
    if combine {
        ints[index] = ints[index].combine_intersect_or_neighbor(&val);
    } else {
        ints.insert(index, val);
    }
}

pub fn merge_possible_intervals(ints: Vec<Interval>) -> Vec<Interval> {
    let mut res = Vec::new();

    for inter in ints {
        insert_into_interval_vec(&mut res, inter);
    }

    res
}

pub fn solution(reader: BufReader<File>) -> i64 {
    let commands = read_commands(reader);

    run_commands(&commands, 2026)
}

pub fn run_command_backwards(ints: Vec<Interval>, command: &Command) -> Vec<Interval> {
    let mut res = Vec::new();

    if command.ctpye == '-' {
        for inter in ints.iter().rev() {
            match inter.apply_reverse_command(command) {
                ReverseCommandResult::Single(new_int) => {
                    insert_into_interval_vec(&mut res, new_int);
                }
                ReverseCommandResult::Double(new_int1, new_int2) => {
                    insert_into_interval_vec(&mut res, new_int1);
                    insert_into_interval_vec(&mut res, new_int2);
                }
                ReverseCommandResult::None => {}
            }
        }
    } else {
        for inter in ints.iter() {
            match inter.apply_reverse_command(command) {
                ReverseCommandResult::Single(new_int) => {
                    insert_into_interval_vec(&mut res, new_int);
                }
                ReverseCommandResult::Double(new_int1, new_int2) => {
                    insert_into_interval_vec(&mut res, new_int1);
                    insert_into_interval_vec(&mut res, new_int2);
                }
                ReverseCommandResult::None => {}
            }
        }
    }

    res
}

pub fn solution2(reader: BufReader<File>) -> i64 {
    let commands = read_commands(reader);
    let mut res: Vec<Interval> = Vec::new();

    res.push(Interval {
        start: 2026,
        end: 2026,
    });

    for (_i, c) in commands.iter().enumerate().rev() {
        res = run_command_backwards(res, c);

        // println!("{i}, {c:?} {} {res:?}", res.len());
        /*if i % 5 == 0 {
            let hs = res.iter().copied().collect::<HashSet<i64>>();
            res = hs.iter().copied().collect::<Vec<i64>>();
            println!("HS:{i}, {c:?} {}", res.len());
        }*/
    }

    res.iter().map(|i| i.get_length()).sum()
    //(2 as u128).pow(commands.iter().filter(|x| x.cond.is_some()).count() as u32)
}
