use std::fs;

fn main() {
    let input = fs::read_to_string("../inputs/day04.txt").expect("Failed to read input file");
    let total = total_min_instructions(&input);
    println!("Total minimum instructions: {total}");

    let combined = combine_lines(&parse(&input));
    let new_min = min_instructions(&combined);
    println!("Minimum instructions for combined lines: {new_min}");
}

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn combine_lines(lines: &[&str]) -> String {
    lines.join("")
}

fn min_instructions(line: &str) -> usize {
    let bytes = line.as_bytes();
    (1..=line.len())
        .find(|&window_size| fits(bytes, window_size))
        .unwrap_or(0)
}

fn fits(bytes: &[u8], window_size: usize) -> bool {
    (0..window_size).all(|i| {
        let mut know_char = bytes
            .iter()
            .skip(i)
            .step_by(window_size)
            .filter(|&&b| b != b'?');
        match know_char.next() {
            None => true,
            Some(&first) => know_char.all(|&b| b == first),
        }
    })
}

fn total_min_instructions(input: &str) -> usize {
    parse(input).iter().map(|line| min_instructions(line)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr\n?rv\n???", vec!["rgbrgbrgbr", "?rv", "???"])]
    fn parse_lines(#[case] input: &str, #[case] expected: Vec<&str>) {
        let lines = parse(input);
        assert_eq!(lines, expected);
    }
    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("???", 1)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    fn min_instructions_test(#[case] line: &str, #[case] expected: usize) {
        assert_eq!(min_instructions(line), expected);
    }
    #[rstest]
    #[case("rgbrgbrgbr\n?rv\n???", 6)]
    #[case("o??v???y", 5)]
    #[case("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???", 16)]
    fn total_min_instructions_test(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(total_min_instructions(input), expected);
    }

    #[rstest]
    #[case(vec!["rgbrgbrgbr", "?rv", "???"], "rgbrgbrgbr?rv???")]
    fn combine_lines_test(#[case] lines: Vec<&str>, #[case] expected: &str) {
        assert_eq!(combine_lines(&lines), expected);
    }
}
