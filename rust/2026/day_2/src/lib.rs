use std::collections::HashMap;

pub fn part1(input: &str) -> i64 {
    let mut map: HashMap<char, i64> = HashMap::new();

    map.insert('r', 0);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let mut curr = 0;
    let mut result = 0;

    for ele in input.chars() {
        let next = map.get(&ele).unwrap();
        let distance = 6 - (curr - *next);
        if distance > 6 {
            result += distance - 6;
        } else {
            result += distance;
        }
        curr = *next;
    }

    result
}

pub fn part2(input: &str) -> i64 {
    let mut map: HashMap<char, i64> = HashMap::new();

    map.insert('r', 6);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let mut distances: HashMap<char, HashMap<char, usize>> = HashMap::new();

    for letter in map.keys() {
        let curr = map.get(letter).unwrap();
        for letter2 in map.keys() {
            let distance = 6 - (curr - *map.get(letter2).unwrap());
            let mut result = 0;
            if distance > 6 {
                result += distance - 6;
            } else {
                result += distance;
            }
            distances
                .entry(*letter)
                .or_default()
                .insert(*letter2, result as usize);
        }
    }

    let mut input_vec: Vec<char> = input.chars().collect();
    input_vec.sort_by(|a, b| map.get(b).unwrap().cmp(map.get(a).unwrap()));

    let mut result = *distances
        .get(input_vec.first().unwrap())
        .unwrap()
        .get(input_vec.first().unwrap())
        .unwrap();

    let mut i = 0;
    let mut j = 1;

    while i < j && j < input_vec.len() {
        let distance = distances
            .get(input_vec.get(i).unwrap())
            .unwrap()
            .get(input_vec.get(j).unwrap())
            .unwrap();

        result += distance;
        i += 1;
        j += 1;
    }

    result as i64
}
