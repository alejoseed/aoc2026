use std::{collections::HashMap, fs, hash::Hash};

fn part_1(distances: &HashMap<char, HashMap<char, i32>>, input: &String) -> i32 {
    let mut travel_distance: i32 = 0;
    let mut cur = 'r';
    
    for c in input.chars() {
        travel_distance += distances[&cur][&c];
        cur = c;
    }

    travel_distance
}

fn part_2(pattern: &Vec<char>, distances: &HashMap<char, HashMap<char, i32>>, input: &String) -> i32 {
    let mut counter = input.chars().into_iter().fold(HashMap::new(), |mut acc, c| {
        *acc.entry(c).or_insert(0) += 1;
        acc
    });
    
    let mut new_string: Vec<char> = vec!['r'];

    for c in pattern {
        loop {
            if !counter.contains_key(c) || counter[&c] == 0 {
                break;
            }
            else if counter[&c] > 0 {
                new_string.push(*c);
                *counter.entry(*c).or_insert(0) -= 1
            }
        }
    } 
    
    0
}

fn get_distances(pattern: &Vec<char>) -> HashMap<char, HashMap<char, i32>> {
    let mut distances: HashMap<char, HashMap<char, i32>> = HashMap::new();

    for (i, c) in pattern.iter().enumerate() {
        for (x, ch) in pattern.iter().enumerate() {
            let diff = (x as i32) - (i as i32);
            
            let dist = match diff {
                n if n <= 0 => n + pattern.len() as i32,
                n => n,
            };
            
            distances.entry(*c).or_default().insert(*ch, dist);
        }
    }

    distances
}

fn main() {
    let content: String = fs::read_to_string("src/input.xmas").expect("Failed to read input.xmas");
    let input: String = content.to_string();
    let pattern: Vec<char> = vec!['r','o','y','g','b','v'];

    let distances = get_distances(&pattern);
    let part_one = part_1(&distances, &input);
    // let part_two = part_2(&pattern, &distances, &input);

    println!("{}", part_one);
    // println!("{}", part_two);

}
