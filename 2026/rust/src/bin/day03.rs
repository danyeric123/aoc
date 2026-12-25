use std::collections::HashSet;
use std::fs;

type Pos = (usize, usize);

fn main() {
    let input = fs::read_to_string("../inputs/day03.txt").expect("Failed to read input file");
    let trees = parse(&input);

    // Find the number of squares formed by the trees
    let square_count = count_squares(&trees);
    println!("Number of squares: {square_count}");
}

fn parse(input: &str) -> HashSet<Pos> {
    input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.bytes()
                .enumerate()
                .filter(|&(_, b)| b == b'#')
                .map(move |(c, _)| (r, c))
        })
        .collect()
}

fn count_squares(trees: &HashSet<Pos>) -> usize {
    let max_size = trees.iter().map(|&(r, c)| r.max(c)).max().unwrap_or(0);
    trees
        .iter()
        .map(|&(r, c)| {
            (1..=max_size)
                .filter(|&s| {
                    [(r + s, c), (r, c + s), (r + s, c + s)]
                        .iter()
                        .all(|&pos| trees.contains(&pos))
                })
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_grid() {
        assert_eq!(count_squares(&parse("#####\n#####\n#####\n#####\n#####")), 30);
    }

    #[test]
    fn every_other_cell() {
        // four 2-wide squares plus one 4-wide square
        assert_eq!(count_squares(&parse("#.#.#\n.....\n#.#.#\n.....\n#.#.#")), 5);
    }

    #[test]
    fn corners_only() {
        // interior doesn't matter, only the four corners
        assert_eq!(count_squares(&parse("#...#\n.....\n.....\n.....\n#...#")), 1);
    }

    #[test]
    fn smallest_square() {
        assert_eq!(count_squares(&parse("##\n##")), 1);
    }

    #[test]
    fn rectangle_is_not_a_square() {
        assert_eq!(count_squares(&parse("#..#\n....\n#..#\n")), 0);
    }

    #[test]
    fn three_corners_is_not_enough() {
        assert_eq!(count_squares(&parse("#.#\n...\n#..")), 0);
    }

    #[test]
    fn single_tree_and_empty() {
        assert_eq!(count_squares(&parse("#")), 0);
        assert_eq!(count_squares(&parse("")), 0);
        assert_eq!(count_squares(&parse("...\n...")), 0);
    }

    #[test]
    fn square_away_from_origin() {
        // square doesn't touch row 0 or column 0
        assert_eq!(count_squares(&parse(".....\n..#.#\n.....\n..#.#")), 1);
    }

    #[test]
    fn ragged_lines() {
        // rows of different lengths, like the real input
        assert_eq!(count_squares(&parse("##\n##...\n.")), 1);
        assert_eq!(count_squares(&parse("#.#\n\n#")), 0);
    }

    #[test]
    fn parse_positions() {
        let trees = parse(".#\n#.");
        assert_eq!(trees, HashSet::from([(0, 1), (1, 0)]));
    }
}
