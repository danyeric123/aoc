use std::collections::HashSet;
use std::fs;

type Pos = (i32, i32);

fn main() {
    let input = fs::read_to_string("../inputs/day03.txt").expect("Failed to read input file");
    let trees = parse(&input);

    // Find the number of squares formed by the trees
    let square_count = count_squares(&trees);
    println!("Number of squares: {square_count}");
    let rotated_count = count_rotated_squares(&trees);
    println!("Number of rotated squares: {rotated_count}");
}

fn parse(input: &str) -> HashSet<Pos> {
    input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.bytes()
                .enumerate()
                .filter(|&(_, b)| b == b'#')
                .map(move |(c, _)| (i32::try_from(r).unwrap(), i32::try_from(c).unwrap()))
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

fn count_rotated_squares(trees: &HashSet<Pos>) -> usize {
    let mut count = 0;
    for &(r1, c1) in trees {
        for &(r2, c2) in trees {
            let (dr, dc) = (r2 - r1, c2 - c1);

            if !(dr > 0 && dc >= 0) {
                continue;
            }

            let (r3, c3) = (r1 - dc, c1 + dr);
            let (r4, c4) = (r2 - dc, c2 + dr);
            if trees.contains(&(r3, c3)) && trees.contains(&(r4, c4)) {
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_grid() {
        assert_eq!(
            count_squares(&parse("#####\n#####\n#####\n#####\n#####")),
            30
        );
    }

    #[test]
    fn every_other_cell() {
        // four 2-wide squares plus one 4-wide square
        assert_eq!(
            count_squares(&parse("#.#.#\n.....\n#.#.#\n.....\n#.#.#")),
            5
        );
    }

    #[test]
    fn corners_only() {
        // interior doesn't matter, only the four corners
        assert_eq!(
            count_squares(&parse("#...#\n.....\n.....\n.....\n#...#")),
            1
        );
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

    // Rotated squares now
    fn rotated(rows: &[&str]) -> usize {
        count_rotated_squares(&parse(&rows.join("\n")))
    }

    #[test]
    fn rotated_square() {
        // a tilted square: edge step (1, 3)
        assert_eq!(
            count_rotated_squares(&parse(".#...\n....#\n.....\n#....\n...#.")),
            1
        );
    }

    #[test]
    fn rotated_upright_square_still_counts() {
        assert_eq!(rotated(&["#...#", ".....", ".....", ".....", "#...#"]), 1);
    }

    #[test]
    fn rotated_diamond() {
        // rotated 45 degrees
        assert_eq!(rotated(&["..#..", ".....", "#...#", ".....", "..#.."]), 1);
    }

    #[test]
    fn rotated_large_tilt() {
        assert_eq!(
            rotated(&[
                "....#..", ".......", "#......", ".......", "......#", ".......", "..#...."
            ]),
            1
        );
    }

    #[test]
    fn rotated_lattice() {
        // four small, one medium (tilted), one large
        assert_eq!(
            rotated(&[
                "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#"
            ]),
            6
        );
    }

    #[test]
    fn rotated_tilted_lattice() {
        assert_eq!(
            rotated(&[
                "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#.."
            ]),
            6
        );
    }

    #[test]
    fn rotated_messy() {
        assert_eq!(rotated(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"]), 5);
    }

    #[test]
    fn rotated_full_grid() {
        assert_eq!(rotated(&["#######"; 7]), 196);
    }

    #[test]
    fn rotated_tilted_rectangle_is_not_a_square() {
        // edge steps (1, -1) and (2, 2): right angles, unequal sides
        assert_eq!(rotated(&[".#..", "#...", "...#", "..#."]), 0);
    }

    #[test]
    fn rotated_nothing() {
        assert_eq!(rotated(&[""]), 0);
        assert_eq!(rotated(&["#"]), 0);
        assert_eq!(rotated(&["##", "#."]), 0);
    }
}
