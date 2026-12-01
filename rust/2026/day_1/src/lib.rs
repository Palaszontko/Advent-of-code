use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap, HashMap},
    println,
};

pub fn part1(input: &str) -> i64 {
    let _ = input;

    let parsed: Vec<i32> = input
        .split("\n")
        .map(|x| x.parse::<i32>().unwrap())
        .collect();

    let mut hash_map: HashMap<i32, usize> = HashMap::with_capacity(parsed.len());

    for ele in parsed {
        *hash_map.entry(ele).or_default() += 1;
    }

    let mut heap = BinaryHeap::with_capacity(3);

    for (id, amount) in hash_map {
        heap.push(Reverse((amount, id)));

        if heap.len() > 3 {
            heap.pop();
        }
    }

    heap.iter().map(|Reverse((_, id))| *id as i64).product()
}

#[allow(dead_code)]
pub fn part2(input: &str) -> i64 {
    let _ = input;

    let parsed: Vec<i32> = input
        .split("\n")
        .map(|x| x.parse::<i32>().unwrap())
        .collect();

    let mut hash_map: HashMap<i32, usize> = HashMap::with_capacity(parsed.len());

    for ele in parsed {
        *hash_map.entry(ele).or_default() += 1;
    }

    let mut heap = BinaryHeap::with_capacity(3);

    for (id, amount) in hash_map {
        heap.push((amount, id));

        if heap.len() > 3 {
            heap.pop();
        }
    }

    heap.iter().map(|(_, id)| *id as i64).product()
}
