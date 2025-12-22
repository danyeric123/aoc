use std::fs;

#[derive(Debug)]
struct Move {
    direction: Direction,
    steps: u32,
}

#[derive(Debug)]
enum Direction {
    Left,
    Right,
}

impl TryFrom<char> for Direction {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'L' => Ok(Direction::Left),
            'R' => Ok(Direction::Right),
            other => Err(other),
        }
    }
}

fn main() {
    let input = fs::read_to_string("../inputs/day01.txt")
        .expect("Failed to read input file");
    
    let moves: Vec<_> = input
        .lines()
        .filter_map(|line| Move::try_parse(line).ok())
        .collect();

    let start_position = 50u32;
    
    let part1 = solve_part_1(&moves, start_position);
    println!("Part 1: {part1}");

    let part2 = solve_part_2(&moves, start_position);
    println!("Part 2: {part2}");
}

impl Move {
    fn try_parse(line: &str) -> Result<Self, String> {
        let direction = line
            .chars()
            .next()
            .ok_or_else(|| "Empty line".to_string())?
            .try_into()
            .map_err(|c| format!("Invalid direction: {c}"))?;
        
        let steps = line[1..]
            .parse::<u32>()
            .map_err(|e| format!("Invalid steps: {e}"))?;
        
        Ok(Move { direction, steps })
    }
}

fn rotate(position: u32, m: &Move) -> u32 {
    match m.direction {
        Direction::Right => (position + m.steps) % 100,
        Direction::Left => ((position as i32 - m.steps as i32).rem_euclid(100)) as u32,
    }
}

fn solve_part_1(moves: &[Move], start_position: u32) -> u32 {
    moves
        .iter()
        .scan(start_position, |pos, m| {
            *pos = rotate(*pos, m);
            Some(*pos)
        })
        .filter(|&pos| pos == 0)
        .count() as u32
}

fn solve_part_2(moves: &[Move], start_position: u32) -> u32 {
    let mut zeros_passed = 0;
    let mut position = start_position;

    for m in moves {
        zeros_passed += count_zero_crossings(position, m);
        position = rotate(position, m);
    }

    zeros_passed
}

fn count_zero_crossings(position: u32, m: &Move) -> u32 {
    if m.steps == 0 {
        return 0;
    }

    match m.direction {
        Direction::Right => {
            let first_crossing = (100 - position) % 100;
            let first_crossing = if first_crossing == 0 { 100 } else { first_crossing };

            if first_crossing <= m.steps {
                1 + (m.steps - first_crossing) / 100
            } else {
                0
            }
        }
        Direction::Left => {
            let first_crossing = if position > 0 { position } else { 100 };

            if first_crossing <= m.steps {
                1 + (m.steps - first_crossing) / 100
            } else {
                0
            }
        }
    }
}