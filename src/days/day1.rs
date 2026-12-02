use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn process_input(reader: BufReader<File>) -> [i64; 1000] {
    let mut f_t = [0; 1000];

    for v in reader.lines().map_while(Result::ok) {
        if let Ok(id) = v.parse::<usize>() {
            f_t[id] += 1;
        }
    }

    f_t
}

pub fn solution(reader: BufReader<File>) -> i64 {
    let f_t = process_input(reader);

    let mut f_t_s = f_t;
    f_t_s.sort_unstable();

    let mut s = 1;

    for (i, v) in f_t.iter().enumerate() {
        if *v == f_t_s[999] || *v == f_t_s[998] || *v == f_t_s[997] {
            s *= i;
        }
    }

    s as i64
}

pub fn solution2(reader: BufReader<File>) -> i64 {
    let f_t = process_input(reader);

    let mut f_t_s = f_t;
    f_t_s.sort_unstable();

    let mut s = 1;

    let mut min_ind = 0;
    while f_t_s[min_ind] == 0 {
        min_ind += 1;
    }

    for (i, v) in f_t.iter().enumerate() {
        if *v == f_t_s[min_ind] || *v == f_t_s[min_ind + 1] || *v == f_t_s[min_ind + 2] {
            s *= i;
        }
    }

    s as i64
}
