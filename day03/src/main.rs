use std::cmp::{max, min};
use itertools::Itertools;

const INPUT: &'static [u8] = include_bytes!("../input.txt");

fn main() {
    let input = INPUT
        .strip_suffix(&[b'\n'])
        .unwrap();

    dbg!(part1(input));
    dbg!(part2(input));
}

fn part1(input: &[u8]) -> u32 {
    let rows = input
        .split(|b| *b == b'\n')
        .collect_vec();

    count_squares(rows.as_slice(), false)
}

fn part2(input: &[u8]) -> u32 {
    let rows = input
        .split(|b| *b == b'\n')
        .collect_vec();

    count_squares(rows.as_slice(), true)
}

fn count_squares(grid: &[&[u8]], rotation: bool) -> u32 {
    let mut count = 0u32;
    // assume the whole thing is a square
    let width = grid.len();

    for (y, row) in grid.iter().enumerate() {
        for (x, square) in row.iter().enumerate() {
            let square = *square;
            if square == b'#' {
                let remaining_space = min(width - x, width - y);

                for i in 1..remaining_space {
                    if square == grid[y+i][x] &&
                       square == grid[y][x+i] &&
                       square == grid[y+i][x+i] {
                        count = count + 1;
                    }
                    if i > 1 && rotation {
                        for rotation in 1..remaining_space - 1 {
                            if x >= rotation {
                                let bottom_left = (y + i - rotation, x - rotation);
                                let top_right = (y+rotation, x+i-rotation);
                                let bottom_right= (y+i - rotation, x+i-rotation);
                                dbg!(rotation, (y, x, i), bottom_left, top_right, bottom_right);

                                if square == grid[y+i-rotation][x-rotation] &&
                                    square == grid[y+rotation][x+i-rotation] &&
                                    square == grid[y+i][x+i-rotation] {
                                    count = count + 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use itertools::assert_equal;

    #[test]
    fn part1() {
        let cases: &[(&[u8], u32)] = &[
            (b"#...#\n.....\n.....\n.....\n#...#", 1),
            (b".#..#\n.....\n.....\n.#..#\n.....", 1),
            (b".....\n.....\n.##..\n.##..\n.....", 1),
            (b"#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            (b"#..#\n.##.\n.##.\n#..#", 2),
            (b"#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2),
            (b"#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            (b"#####\n#####\n#####\n#####\n#####", 30),
        ];

        assert_equal(cases.into_iter().map(|(tc, _)| super::part1(tc)),
                     cases.into_iter().map(|(_, expected)| *expected))
    }

    #[test]
    fn part2() {
        let cases: &[(&[u8], u32)] = &[
            (b"..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6),
            (b"#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            (b"#######\n#######\n#######\n#######\n#######\n#######\n#######", 196),
        ];

        assert_equal(cases.into_iter().map(|(tc, _)| super::part2(tc)),
                     cases.into_iter().map(|(_, expected)| *expected))
    }
}
