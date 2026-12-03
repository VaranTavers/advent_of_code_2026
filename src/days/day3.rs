use std::{fs::File, io::BufReader};

use helper_lib::utils::CharMap;

pub fn solution(reader: BufReader<File>) -> i64 {
    let c_map = CharMap::parse_map(reader);

    let (row_length, col_length) = c_map.size();
    let mut sqs = 0;
    for (i, j, val) in &c_map {
        if val == '#' {
            for k in (j + 1)..col_length.min(j + row_length - i) {
                if let Some('#') = c_map.get((i, k)) {
                    let dist = k - j;
                    if let Some('#') = c_map.get((i + dist, j))
                        && let Some('#') = c_map.get((i + dist, k))
                    {
                        sqs += 1;
                    }
                }
            }
        }
    }

    sqs
}

pub fn solution2(reader: BufReader<File>) -> i64 {
    let c_map = CharMap::parse_map(reader);

    let (row_length, col_length) = c_map.size();
    let mut sqs = 0;
    for (i, j, val) in &c_map {
        if val == '#' {
            for k in (j + 1)..col_length.min(j + row_length - i) {
                if let Some('#') = c_map.get((i, k)) {
                    let dist = k - j;
                    if let Some('#') = c_map.get((i + dist, j))
                        && let Some('#') = c_map.get((i + dist, k))
                    {
                        sqs += 1;
                    }
                }
            }

            for dist2 in 1..=j {
                for k in (j + 1)..col_length.min(j + row_length - i - dist2) {
                    if let Some('#') = c_map.get((i + dist2, k)) {
                        let dist = k - j;
                        if let Some('#') = c_map.get((i + dist, j - dist2))
                            && let Some('#') = c_map.get((i + dist + dist2, k - dist2))
                        {
                            sqs += 1;
                        }
                    }
                }
            }
        }
    }

    sqs
}
