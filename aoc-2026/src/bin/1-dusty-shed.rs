use std::collections::HashMap;

use aoc_utils::get_numbers_from_file;

fn main() {
    let ids = get_numbers_from_file("aoc-2026/inputs/dusty-shed.txt");
    let mut ids_count: HashMap<usize, usize> = HashMap::new();

    for id in ids {
        *ids_count.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = ids_count.iter().collect();
    sorted.sort_unstable_by(|a, b| b.1.cmp(a.1));

    let first_three: Vec<usize> = sorted
        .iter()
        .take(3)
        .map(|(id, _count)| **id)
        .collect();

    let last_three: Vec<usize> = sorted
        .iter()
        .rev()
        .take(3)
        .map(|(id, _count)| **id)
        .collect();

    let part1_result: usize = first_three.iter().product();
    let part2_result: usize = last_three.iter().product();

    println!("{part1_result}");
    println!("{part2_result}");
}
