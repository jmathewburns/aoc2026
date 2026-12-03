use itertools::Itertools;

const INPUT: &'static str = include_str!("../input.txt");
const WAYPOINTS_COUNT: i32 = 6;

fn main() {
    dbg!(part1(INPUT));
    dbg!(part2(INPUT));
}

fn part1(input: &str) -> i32 {
    total_distance(input.trim().chars())
}

fn part2(input: &str) -> i32 {
    let sorted = input
        .trim()
        .chars()
        .sorted_by_key(|c| distance(0 /* always starts at red */, seq_index(*c)))
        .rev();

    total_distance(sorted)
}

fn total_distance(waypoints: impl IntoIterator<Item = char>) -> i32 {
    let mut total = 0;

    for waypoint in waypoints {
        let current = total % WAYPOINTS_COUNT;
        let diff = distance(current, seq_index(waypoint));
        total = total + diff;
    }

    total
}

fn distance(from: i32, to: i32) -> i32 {
    match to - from {
        i if i <= 0 => i + WAYPOINTS_COUNT,
        i => i
    }
}

fn seq_index(waypoint: char) -> i32 {
    match waypoint {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid char {:?}", waypoint)
    }
}

#[cfg(test)]
mod tests {
    use itertools::assert_equal;

    #[test]
    fn part1() {
        let cases = &[
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        assert_equal(cases.map(|(tc, _)| super::part1(tc)),
                     cases.map(|(_, expected)| expected))
    }

    #[test]
    fn part2() {
        let cases = &[
            ("rybryb",             32),
            ("vrvbvg",             33),
            ("groovyyoyo",         55),
            ("roygbvroygbvroygbv", 103),
        ];

        assert_equal(cases.map(|(tc, _)| super::part2(tc)),
                     cases.map(|(_, expected)| expected))
    }
}