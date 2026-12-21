use itertools::Itertools;
use std::cmp::{max, min};
use std::fmt::{Display, Formatter};
use std::iter::{empty, once};

const INPUT: &'static [u8] = include_bytes!("../input.txt");

fn main() {
    let input = INPUT.strip_suffix(&[b'\n']).unwrap();

    dbg!(part1(input));
    dbg!(part2(input));
}

fn part1(input: &[u8]) -> u32 {
    let rows = input.split(|b| *b == b'\n').collect_vec();

    count_squares(rows.as_slice(), false)
}

fn part2(input: &[u8]) -> u32 {
    let rows = input.split(|b| *b == b'\n').collect_vec();

    count_squares(rows.as_slice(), true)
}

fn count_squares(grid: &[&[u8]], allow_rotation: bool) -> u32 {
    let mut count = 0u32;
    // assume the whole grid is a square
    let width = grid.len();

    for (y, row) in grid.iter().enumerate() {
        for (x, square) in row.iter().enumerate() {
            let square = *square;
            if square == b'#' {
                let possible_squares =
                    possible_squares(YX(y, x), width, allow_rotation).collect_vec();
                for possible in possible_squares {
                    if possible.all_match(|YX(y, x)| grid[*y][*x] == square) {
                        count = count + 1;
                    }
                }
            }
        }
    }
    count
}

fn possible_squares(
    origin: YX,
    width: usize,
    allow_rotation: bool,
) -> PossibleSquares {
    let (y, x) = (origin.0, origin.1);

    let max_offset = width - 1;
    let remaining_w = max_offset - x;
    let remaining_h = max_offset - y;
    match (remaining_h, remaining_w) {
        (0, _) | (_, 0) => PossibleSquares::Empty,
        (1, _) => PossibleSquares::One(Some(square_points(origin, 1, 0))),
        _ => {
            let mut results = vec![];
            for w in 1..=min(remaining_w, remaining_h) {
                results.push(square_points(origin, w, 0));
            }

            if allow_rotation && remaining_h > 1 {
                for h in 2..=remaining_h {
                    /*
                        i forgot how this works fully the second i wrote it. there is a minimum
                        amount of possible rotation, though, based on how much space there
                        is to the right. top-right corner x-offset gets closer to the origin
                        with more rotation
                    */
                    for r in (max(1, h as isize - remaining_w as isize) as usize)..=min(x, h - 1) {
                        results.push(square_points(origin, h, r));
                    }
                }
            }

            PossibleSquares::Multi(results.into_iter())
        }
    }
}

fn square_points(origin: YX, offset: usize, rotation: usize) -> OtherCorners {
    let (y, x) = (origin.0, origin.1);
    assert!(x >= rotation, "{x} less than {rotation}");
    assert!(offset > rotation, "{offset} less than {rotation}");

    OtherCorners {
        bottom_left: YX(y + offset - rotation, x - rotation),
        bottom_right: YX(y + offset, x + offset - rotation * 2),
        top_right: YX(y + rotation, x + offset - rotation),
    }
}

enum PossibleSquares {
    Empty,
    One(Option<OtherCorners>),
    Multi(std::vec::IntoIter<OtherCorners>)
}

impl Iterator for PossibleSquares {
    type Item = OtherCorners;

    fn next(&mut self) -> Option<Self::Item> {
        use PossibleSquares as Ps;
        match self {
            Ps::Empty => None,
            Ps::One(one) => one.take(),
            Ps::Multi(iter) => iter.next()
        }
    }
}

#[derive(Ord, PartialOrd, Eq, PartialEq, Debug, Copy, Clone)]
struct OtherCorners {
    bottom_left: YX,
    bottom_right: YX,
    top_right: YX,
}

impl OtherCorners {
    fn all_match<F: Fn(&YX) -> bool>(&self, predicate: F) -> bool {
        [self.bottom_left, self.bottom_right, self.top_right].iter().all(predicate)
    }
}

#[derive(Ord, PartialOrd, Eq, PartialEq, Debug, Copy, Clone)]
struct YX(usize, usize);

impl Display for YX {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "YX({}, {})", self.0, self.1)
    }
}

#[cfg(test)]
mod tests {
    use crate::{possible_squares, square_points, YX};
    use itertools::{assert_equal, Itertools};

    #[test]
    fn part1() {
        let cases: &[(&[u8], u32)] = &[
            (b"#...#\n.....\n.....\n.....\n#...#", 1),
            (b".#..#\n.....\n.....\n.#..#\n.....", 1),
            (b".....\n.....\n.##..\n.##..\n.....", 1),
            (b"#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            (b"#..#\n.##.\n.##.\n#..#", 2),
            (
                b"#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                2,
            ),
            (b"#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            (b"#####\n#####\n#####\n#####\n#####", 30),
        ];

        assert_equal(
            cases.into_iter().map(|(tc, _)| super::part1(tc)),
            cases.into_iter().map(|(_, expected)| *expected),
        )
    }

    #[test]
    fn part2() {
        let cases: &[(&[u8], u32)] = &[
            (b"#...#\n.....\n.....\n.....\n#...#", 1),
            (b".#...\n....#\n.....\n#....\n...#.", 1),
            (b"..#..\n.....\n#...#\n.....\n..#..", 1),
            (b"....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1),
            (b"#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6),
            (
                b"..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                6,
            ),
            (b"#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            (
                b"#######\n#######\n#######\n#######\n#######\n#######\n#######",
                196,
            ),
        ];

        assert_equal(
            cases.into_iter().map(|(tc, _)| super::part2(tc)),
            cases.into_iter().map(|(_, expected)| *expected),
        )
    }

    #[test]
    fn smaller_part2() {
        let cases: &[(&[u8], u32)] = &[
            (b"#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
        ];

        assert_equal(
            cases.into_iter().map(|(tc, _)| super::part2(tc)),
            cases.into_iter().map(|(_, expected)| *expected),
        )
    }

    #[test]
    fn possible_squares_small_no_rotation() {
        let possible = possible_squares(YX(0, 0), 2, false).collect_vec();

        assert_eq!(1, possible.len());
    }

    #[test]
    fn possible_squares_end_no_rotation() {
        let possible = possible_squares(YX(3, 0), 5, false)
            .collect_vec();

        assert_eq!(1, possible.len());
    }

    #[test]
    fn possible_squares_no_rotation() {
        let possible = possible_squares(YX(0, 0), 3, false)
            .collect_vec();

        assert_eq!(2, possible.len());
    }

    #[test]
    fn rotation_0() {
        let result = square_points(YX(0, 0), 4, 0);

        assert_eq!(YX(4, 0), result.bottom_left);
        assert_eq!(YX(4, 4), result.bottom_right);
        assert_eq!(YX(0, 4), result.top_right);
    }

    #[test]
    fn rotation_small() {
        let result = square_points(YX(0, 1), 4, 1);

        assert_eq!(YX(3, 0), result.bottom_left);
        assert_eq!(YX(4, 3), result.bottom_right);
        assert_eq!(YX(1, 4), result.top_right);
    }

    #[test]
    fn rotation_45_deg() {
        let result = square_points(YX(0, 2), 4, 2);

        assert_eq!(YX(2, 0), result.bottom_left);
        assert_eq!(YX(4, 2), result.bottom_right);
        assert_eq!(YX(2, 4), result.top_right);
    }
}
