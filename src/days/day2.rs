use std::{
    fs::File,
    io::{BufRead, BufReader},
};

static FIELDS: &str = "roygbv";

pub fn calculate_dist(pos: usize, new_pos: usize) -> usize {
    if pos < new_pos {
        return new_pos - pos;
    } else {
        return FIELDS.len() + new_pos - pos;
    }
}

pub fn solution(mut reader: BufReader<File>) -> i64 {
    let mut prog = String::new();

    reader.read_line(&mut prog).unwrap();

    let prog_mod = prog
        .chars()
        .map(|c| FIELDS.find(c).unwrap_or(999))
        .collect::<Vec<usize>>();

    let mut pos = 0;
    let mut dist = 0;

    for val in prog_mod.iter() {
        dist += calculate_dist(pos, *val);
        pos = *val;
    }

    dist as i64
}

pub fn solution2(mut reader: BufReader<File>) -> i64 {
    let mut prog = String::new();

    reader.read_line(&mut prog).unwrap();

    let mut vals = [0; FIELDS.len()];
    for c in prog.chars() {
        vals[FIELDS.find(c).unwrap_or(999)] += 1;
    }

    let mut val = 0;
    let mut dist = 0;
    let mut last_good;

    loop {
        dist += vals[val] * FIELDS.len();
        last_good = val;
        loop {
            val = (val + FIELDS.len() - 1) % FIELDS.len();
            if val == 0 || vals[val] != 0 {
                break;
            }
        }
        if val == 0 {
            break;
        }
        calculate_dist(last_good, val);
        vals[val] -= 1;
    }

    dist as i64
}
