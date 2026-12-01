use std::collections::HashMap;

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

enum SortDirection {
    Ascending,
    Descending,
}

fn sort_by_occurrence(map: &HashMap<u32, u32>, direction: SortDirection) -> Vec<(&u32, &u32)> {
    let mut sortable: Vec<(&u32, &u32)> = map.into_iter().collect();

    sortable.sort_by(|a, b| match direction {
        SortDirection::Descending => b.1.cmp(a.1),
        SortDirection::Ascending => a.1.cmp(b.1),
    });

    sortable
}

pub fn solve_part_1() -> u32 {
    let input = read_input("src/day_01/input.txt");
    let map = construct_map(&input);

    sort_by_occurrence(&map, SortDirection::Descending)
        .into_iter()
        .take(3)
        .fold(1, |result, next| result * next.0)
}

pub fn solve_part_2() -> u32 {
    let input = read_input("src/day_01/input.txt");
    let map = construct_map(&input);

    sort_by_occurrence(&map, SortDirection::Ascending)
        .into_iter()
        .take(3)
        .fold(1, |result, next| result * next.0)
}
