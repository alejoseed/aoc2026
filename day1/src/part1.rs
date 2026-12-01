use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

fn main() {
    let content = fs::read_to_string("/home/alejoseed/aoc2026/day1/src/input.xmas").expect("Failed to read input.xmas");
    let input_str = content.to_string();

    let numbers = input_str
        .lines()
        .filter_map(|x| x.trim().parse::<i32>().ok());
    let mut counter: HashMap<i32, usize> = HashMap::new();
    for num in numbers {
        *counter.entry(num).or_insert(0) += 1;
    }

    let mut min_heap: BinaryHeap<Reverse<(usize, i32)>> = BinaryHeap::new();

    for (num, count) in counter {
        min_heap.push(Reverse((count, num)));
        if min_heap.len() > 3 {
            min_heap.pop();
        }
    }

    let result = min_heap
        .into_iter()
        .map(|Reverse((_, num))| num)
        .fold(1, |acc, x: i32| acc * x);

    println!("{:?}", result);
}
