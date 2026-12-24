use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;
use std::cmp::Reverse;

fn main() {
    let input = fs::read_to_string("../inputs/day01.txt").expect("Failed to read input file");

    let lines: Vec<&str> = input.lines().collect();

    // Find the three most common lines by
    // Count occurrences of each line and then
    // use a heap to efficiently find the top three most common lines
    let mut line_counts: HashMap<&str, usize> = HashMap::new();

    for line in lines {
        *line_counts.entry(line).or_insert(0) += 1;
    }

    // heapify
    let mut heap = BinaryHeap::new();
    for (line, count) in &line_counts {
        heap.push((count, line));
    }

    let mut top_three = Vec::new();
    for _ in 0..3 {
        if let Some((count, line)) = heap.pop() {
            top_three.push((count, line));
        }
    }
    for (count, line) in &top_three {
        println!("{line}: {count}");
    }

    // multiply the counts of the top three lines
    let product: usize = top_three
        .iter()
        .map(|&(_, line)| line.parse::<usize>().unwrap())
        .product();
    println!("Product of top three counts: {product}");

    // now we do the least common lines
    let mut min_heap = BinaryHeap::new();
    for (line, count) in &line_counts {
        min_heap.push((Reverse(count), line));
    }
    let mut bottom_three = Vec::new();
    for _ in 0..3 {
        if let Some((Reverse(count), line)) = min_heap.pop() {
            bottom_three.push((count, line));
        }
    }
    for (count, line) in &bottom_three {
        println!("{line}: {count}");
    }
    // multiply the counts of the bottom three lines
    let bottom_product: usize = bottom_three
        .iter()
        .map(|&(_, line)| line.parse::<usize>().unwrap())
        .product();
    println!("Product of bottom three counts: {bottom_product}");


}
