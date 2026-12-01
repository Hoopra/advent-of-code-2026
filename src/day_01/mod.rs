use std::{cmp::Ordering, collections::HashMap};

use crate::util::read_input;

fn construct_map(input: &str) -> HashMap<u32, u32> {
    let mut map: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        let number = line.parse::<u32>().unwrap();

        let value = map.get(&number).unwrap_or(&0);
        map.insert(number, value + 1);
    }

    map
}

fn sort_then_take(
    map: HashMap<u32, u32>,
    compare: impl FnMut(&(u32, u32), &(u32, u32)) -> Ordering,
    take: usize,
) -> Vec<(u32, u32)> {
    let mut sortable: Vec<(u32, u32)> = map.into_iter().collect();

    sortable.sort_by(compare);

    sortable.into_iter().take(take).collect()
}

pub fn solve_part_1() -> u32 {
    let input = read_input("src/day_01/input.txt");
    let map = construct_map(&input);

    let entries = sort_then_take(map, |a, b| b.1.cmp(&a.1), 3);

    entries.into_iter().fold(1, |result, next| result * next.0)
}

pub fn solve_part_2() -> u32 {
    let input = read_input("src/day_01/input.txt");
    let map = construct_map(&input);

    let entries = sort_then_take(map, |a, b| a.1.cmp(&b.1), 3);

    entries.into_iter().fold(1, |result, next| result * next.0)
}
