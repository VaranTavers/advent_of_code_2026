use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn match_codes(chars: &[char], in_chars: &[char]) -> bool {
    let in_len = in_chars.len();
    if in_len == 0 {
        return false;
    }
    for (i, c) in chars.iter().enumerate() {
        if *c != '?' && in_chars[i % in_len] != *c {
            return false;
        }
    }

    true
}

pub fn calculate_necessary_instructions_rec_naive(
    chars: &[char],
    in_chars: &mut Vec<char>,
    k: usize,
) -> usize {
    if match_codes(chars, in_chars) {
        return k;
    }

    if k >= chars.len() {
        return k;
    }

    if chars[k] != '?' {
        in_chars.push(chars[k]);
        let res = calculate_necessary_instructions_rec_naive(chars, in_chars, k + 1);
        in_chars.pop();
        return res;
    }

    let mut best_v = chars.len();
    for c in ['r', 'o', 'y', 'g', 'b', 'v'] {
        in_chars.push(c);
        let v = calculate_necessary_instructions_rec_naive(chars, in_chars, k + 1);
        in_chars.pop();
        if v < best_v {
            best_v = v;
        }
    }

    best_v
}

pub fn calculate_necessary_instructions(code: &str) -> usize {
    let mut in_chars: Vec<char> = Vec::new();
    let chars = code.chars().collect::<Vec<char>>();

    let res = calculate_necessary_instructions_rec_naive(&chars, &mut in_chars, 0);

    res
}

pub fn solution(reader: BufReader<File>) -> usize {
    reader
        .lines()
        .map_while(Result::ok)
        .map(|x| calculate_necessary_instructions(&x))
        .sum()
}

pub fn smarter_matcher(chars: &[char], in_len: usize) -> bool {
    let mut in_chars = chars.iter().take(in_len).cloned().collect::<Vec<char>>();
    for (i, c) in chars.iter().enumerate() {
        if *c != '?' && in_chars[i % in_len] != '?' && in_chars[i % in_len] != *c {
            return false;
        } else if *c != '?' && in_chars[i % in_len] == '?' {
            in_chars[i % in_len] = *c;
        }
    }

    true
}

pub fn smarter_calculate_necessary_instructions(code: &str) -> usize {
    let chars = code.chars().collect::<Vec<char>>();
    for i in 1..chars.len() {
        if smarter_matcher(&chars, i) {
            return i;
        }
    }

    return chars.len();
}

pub fn solution2(reader: BufReader<File>) -> usize {
    smarter_calculate_necessary_instructions(
        &(reader
            .lines()
            .map_while(Result::ok)
            .fold(String::new(), |mut acc, x| {
                acc.push_str(&x);
                acc
            })),
    )
}
