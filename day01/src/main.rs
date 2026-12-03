use std::str::FromStr;
use itertools::Itertools;

const INPUT: &'static str = include_str!("../input.txt");

fn main() {
    dbg!(part1(INPUT));
    dbg!(part2(INPUT));
}

fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(|line| u32::from_str(line).expect("number"))
        .sorted()
        .chunk_by(|i| *i)
        .into_iter()
        .map(|(num, occurrences)| (num, occurrences.count()))
        .k_largest_by_key(3, |(_, count)| *count)
        .map(|(num,_)| num)
        .product::<u32>()
}

fn part2(input: &str) -> u32 {
    input
        .lines()
        .map(|line| u32::from_str(line).expect("number"))
        .sorted()
        .chunk_by(|i| *i)
        .into_iter()
        .map(|(num, occurrences)| (num, occurrences.count()))
        .k_smallest_by_key(3, |(_, count)| *count)
        .map(|(num,_)| num)
        .product::<u32>()
}

#[cfg(test)]
mod tests {
    use itertools::assert_equal;

    #[test]
    fn part1() {
        let cases = &[
            ("57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n", 186276)
        ];

        assert_equal(cases.map(|(tc, _)| super::part1(tc)),
                     cases.map(|(_, expected)| expected))
    }

    #[test]
    fn part2() {
        let cases = &[
            ("57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n", 193050)
        ];

        assert_equal(cases.map(|(tc, _)| super::part2(tc)),
                     cases.map(|(_, expected)| expected))
    }
}