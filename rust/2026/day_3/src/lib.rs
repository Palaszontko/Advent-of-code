use std::collections::HashSet;

pub fn part1(input: &str) -> i64 {
    let input_vec: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let ind: Vec<(usize, usize)> = input_vec
        .iter()
        .enumerate()
        .flat_map(|(index_i, row)| {
            row.iter().enumerate().filter_map(move |(index_j, &ele)| {
                if ele == '#' {
                    Some((index_i, index_j))
                } else {
                    None
                }
            })
        })
        .collect();

    let points: HashSet<(usize, usize)> = ind.iter().copied().collect();
    let mut count = 0;

    for (x1, y1) in &ind {
        for (x2, y2) in &ind {
            if x1 == x2 && y1 < y2 {
                let distance = y2 - y1;

                if points.contains(&(x1 + distance, *y1)) && points.contains(&(x2 + distance, *y2))
                {
                    count += 1;
                }
            }
        }
    }

    count
}

#[allow(dead_code)]
pub fn part2(input: &str) -> i64 {
    let _ = input;
    0
}
