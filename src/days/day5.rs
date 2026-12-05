use std::{
    collections::HashSet,
    fs::{File, read},
    io::{BufRead, BufReader},
};

pub fn to_octal(mut num: i64) -> i64 {
    let mut res = 0;
    let mut p = 1;
    while num > 0 {
        res = res + num % 8 * p;
        p *= 10;
        num /= 8;
    }
    res
}

pub fn replace_digits(mut num: i64, digit1: i64, digit2: i64) -> i64 {
    let mut res = 0;
    let mut p = 1;
    if num == 0 && digit1 == 0 {
        return digit2;
    }

    while num > 0 {
        let mut c_dig = num % 10;
        if c_dig == digit1 {
            c_dig = digit2;
        }
        res = res + c_dig * p;
        p *= 10;
        num /= 10;
    }

    res
}

pub fn parse_number(command: &str, from: usize, to: usize) -> i64 {
    command[from..to].parse::<i64>().unwrap()
}

pub fn apply_command(command: &str, acc: i64) -> i64 {
    if command == "[oct]" {
        return to_octal(acc);
    }
    if command == "[bksp]" {
        return acc / 10;
    }

    if let Some('*') = command.chars().nth(1) {
        return acc * parse_number(command, 2, command.len() - 1);
    }
    if let Some('/') = command.chars().nth(1) {
        return acc / parse_number(command, 2, command.len() - 1);
    }
    if command.contains("->") {
        return replace_digits(
            acc,
            parse_number(command, 1, 2),
            parse_number(command, 4, 5),
        );
    }

    acc * 10 + parse_number(command, 1, command.len() - 1)
}

pub fn read_commands(mut reader: BufReader<File>) -> Vec<String> {
    let mut command_line = String::new();
    reader.read_line(&mut command_line).unwrap();

    command_line.split(' ').map(|x| x.to_owned()).collect()
}

pub fn apply_commands_rec(
    k: usize,
    max_k: usize,
    acc: i64,
    commands: &[String],
    results: &mut HashSet<i64>,
) {
    if k == max_k {
        return;
    }

    for command in commands {
        let new_acc = apply_command(command, acc);
        results.insert(new_acc);
        apply_commands_rec(k + 1, max_k, new_acc, commands, results);
    }
}

pub fn solution(reader: BufReader<File>) -> i64 {
    let commands = read_commands(reader);

    let mut res_set = HashSet::new();

    apply_commands_rec(0, 3, 0, &commands, &mut res_set);

    let mut res_s = 0;
    for val in res_set.iter() {
        res_s += val;
    }
    res_s
}

pub fn apply_commands_rec_2(acc: i64, commands: &[String], results: &mut [bool; 10000]) {
    if acc > 9999 || results[acc as usize] {
        return;
    }

    results[acc as usize] = true;

    for command in commands {
        apply_commands_rec_2(apply_command(command, acc), commands, results);
    }
}

pub fn solution2(reader: BufReader<File>) -> i64 {
    let commands = read_commands(reader);

    let mut possibles = [false; 10000];

    apply_commands_rec_2(0, &commands, &mut possibles);

    let mut res_s = 0;
    for (i, v) in possibles.iter().enumerate() {
        if *v {
            res_s += i as i64;
        }
    }

    res_s
}
