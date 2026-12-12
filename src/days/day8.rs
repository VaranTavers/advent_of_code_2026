use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn read_input(mut reader: BufReader<File>) -> (String, usize, usize) {
    let mut seed = String::new();
    let mut start = String::new();
    let mut len = String::new();

    reader.read_line(&mut seed).unwrap();

    reader.read_line(&mut start).unwrap();

    reader.read_line(&mut len).unwrap();

    (
        seed.split(' ')
            .next_back()
            .unwrap()
            .replace('\n', "")
            .clone(),
        start
            .split(' ')
            .next_back()
            .unwrap()
            .replace('\n', "")
            .parse::<usize>()
            .unwrap(),
        len.split(' ')
            .next_back()
            .unwrap()
            .replace('\n', "")
            .parse::<usize>()
            .unwrap(),
    )
}

pub fn solution(mut reader: BufReader<File>) -> String {
    let (seed, start, size) = read_input(reader);

    let mut new = seed.clone();
    let mut i = 0;
    //println!("{new}");
    while new.len() < start + size {
        let new_new = new
            .chars()
            .skip(i)
            .take(i + 1)
            .collect::<Vec<char>>()
            .iter()
            .rev()
            .collect::<String>();

        new.push_str(&new_new);
        i += 1;
        //println!("{new}");
    }

    new[start - 1..start + size - 1].to_string()
}

pub fn rec(seed: &str, index: usize) -> char {
    if index <= seed.len() {
        return seed.chars().nth(index - 1).unwrap();
    }

    let last_step_needed =
        (f64::midpoint(-1.0, (1.0 + 8.0 * (index - seed.len()) as f64).sqrt())).ceil() as usize;

    let last_index_after_step = seed.len() + ((last_step_needed * (last_step_needed + 1)) / 2);

    rec(
        seed,
        last_step_needed - 1 + last_index_after_step + 1 - index,
    )
}

pub fn solution2(mut reader: BufReader<File>) -> String {
    let (seed, start, size) = read_input(reader);

    /*println!("{}", rec(&seed, 10));
    for i in 1..new.len() {
        print!("{}", rec(&seed, i));
    }
    println!();*/

    (0..size)
        .map(|i| rec(&seed, start + 100000000000000 + i))
        .collect::<String>()
}
