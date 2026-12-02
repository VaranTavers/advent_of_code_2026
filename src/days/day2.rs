use std::{
    fs::File,
    io::{BufRead, BufReader},
};

static FIELDS: &str = "roygbv";

pub fn process_input(reader: BufReader<File>) -> [i64; 1000] {
    let mut f_t = [0; 1000];

    for v in reader.lines().map_while(Result::ok) {
        if let Ok(id) = v.parse::<usize>() {
            f_t[id] += 1;
        }
    }

    f_t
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
        if pos < *val {
            dist += *val - pos;
        } else {
            dist += FIELDS.len() + *val - pos;
        }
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
        println!("{val} {}", vals[val]);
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
        if last_good < val {
            dist += val - last_good;
        } else {
            dist += FIELDS.len() + val - last_good;
        }
        vals[val] -= 1;
    }

    dist as i64
}
