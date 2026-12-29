use itertools::Itertools;

const INPUT: &'static str = include_str!("../input.txt");

fn main() {
    dbg!(part1(INPUT));
    dbg!(part2(INPUT));
}

fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(|barcode| min_instructions(barcode.trim().as_bytes()))
        .sum()
}

fn min_instructions(barcode: &[u8]) -> u32 {
    todo!()
}

fn part2(input: &str) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use itertools::assert_equal;

    #[test]
    fn part1() {
        let cases = &[
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        assert_equal(cases.map(|(tc, _)| super::part1(tc)),
                     cases.map(|(_, expected)| expected))
    }

    #[test]
    fn part2() {
        let cases = &[
        ];

        assert_equal(cases.map(|(tc, _)| super::part2(tc)),
                     cases.map(|(_, expected)| expected))
    }
}