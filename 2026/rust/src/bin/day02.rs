use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("../inputs/day02.txt").expect("Failed to read input file");

    let lines: Vec<&str> = input.lines().collect();

    // Split the line into individual characters
    let chars: Vec<char> = lines[0].chars().collect();
    let starting_char = 'r';
    let mut total_distance = distance(starting_char, chars[0]);
    for i in 0..chars.len() - 1 {
        total_distance += distance(chars[i], chars[i + 1]);
    }
    println!("Total distance: {total_distance}");

    // Rearrange so that the robot goes the farthest distance possible
    let mut max_distance = 0;
    let mut char_counts: HashMap<char, usize> = HashMap::new();
    for &c in &chars {
        *char_counts.entry(c).or_insert(0) += 1;
    }
    // to maximize the distance between consecutive characters
    // this way we always are the farthest
    let mut prev_char = starting_char;
    for c in "rvbgyo".chars() {
        if let Some(&count) = char_counts.get(&c)
            && count > 0
        {
            max_distance += distance(prev_char, c) + 6 * (count - 1);
            prev_char = c;
        }
    }
    println!("Maximum distance: {max_distance}");
}

// To find the distance we need to calculate the mod
// plus wrapping around
fn distance(start: char, end: char) -> usize {
    let start_idx = "roygbv".find(start).unwrap();
    let end_idx = "roygbv".find(end).unwrap();
    (end_idx - start_idx - 1) % 6 + 1
}
