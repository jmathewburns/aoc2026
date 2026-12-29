use crate::Command::{Append, Backspace, Divide, Multiply, Octal, Replace};
use itertools::Itertools;
use std::collections::HashSet;
use std::{slice, str};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    dbg!(part1(INPUT));
    dbg!(part2(INPUT));
}

fn part1(input: &str) -> u32 {
    let available = parse_commands(input);

    let mut numbers = HashSet::<u32>::new();
    add_reachable_numbers(&mut numbers, 0, &available, 3);

    numbers.iter().sum()
}


fn part2(input: &str) -> u32 {
    let available = parse_commands(input);

    let mut numbers = HashSet::<u32>::new();
    numbers.insert(0);

    let mut changed;
    loop {
        changed = false;

        let iter = numbers.iter().copied().collect_vec();
        for number in iter {
            for new_number in apply_all_commands(number, &available) {
                if number != new_number {
                    let added =numbers.insert(new_number);
                    if added {
                        changed = true;
                    }
                }
            }
        }

        if changed == false {
            break;
        }
    }

    numbers.iter().sum()
}


fn add_reachable_numbers(
    numbers: &mut HashSet<u32>,
    current: u32,
    commands: &[Command],
    limit: i32,
) {
    if limit == 0 { return; }
    for next in apply_all_commands(current, commands) {
        if next == current {
            /* no effect, no point in continuing down this road */
            continue;
        }

        numbers.insert(next);
        add_reachable_numbers(numbers, next, commands, limit.checked_sub(1).unwrap_or(-1));
    }
}

fn apply_all_commands(start_value: u32, available: &[Command]) -> impl Iterator<Item = u32> {
    available
        .iter()
        .map(|c| apply(start_value, c))
        .collect_vec()
        .into_iter()
}

fn parse_commands(input: &str) -> Vec<Command> {
    input
        .trim()
        .as_bytes()
        .split(|b| *b == b' ')
        .map(|command| command.into())
        .collect_vec()
}

#[derive(Ord, PartialOrd, Eq, PartialEq, Debug)]
enum Command {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace { from: u8, to: u8 },
    Octal,
    Backspace,
}

impl From<&[u8]> for Command {
    fn from(value: &[u8]) -> Self {
        match value {
            [b'[', value, b']'] => Append(*value),
            [b'[', b'*', value, b']'] => Multiply(*value),
            [b'[', b'/', value, b']'] => Divide(*value),
            [b'[', from, b'-', b'>', to, b']'] => Replace {
                from: *from,
                to: *to,
            },
            b"[oct]" => Octal,
            b"[bksp]" => Backspace,
            _ => panic!("unexpected token {value:?}"),
        }
    }
}

fn apply(current: u32, command: &Command) -> u32 {
    use Command as C;
    let new_val = match command {
        C::Append(digit) => {
            let mut d = current.to_string();
            d.push(*digit as char);
            d.parse().unwrap()
        }
        C::Multiply(digit) => current * parse_digit(digit),
        C::Divide(digit) => current / parse_digit(digit),
        C::Replace { from, to } => {
            let mut d = current.to_string();
            let to = str::from_utf8(slice::from_ref(to)).expect("utf8");
            d = d.replace(*from as char, to);
            d.parse().unwrap()
        }
        C::Octal => format!("{:o}", current)
            .parse()
            .expect("octal rep is parsable as base 10"),
        C::Backspace => {
            let mut d = current.to_string();
            let _ = d.pop();
            d.parse().unwrap_or(0)
        }
    };
    /* limit to 4 digits */
    if new_val <= 9999 {
        new_val
    } else {
        current
    }
}

fn parse_digit(digit: &u8) -> u32 {
    (*digit - b'0') as u32
}

#[cfg(test)]
mod tests {
    use itertools::assert_equal;

    #[test]
    fn part1() {
        let cases = &[("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)];

        assert_equal(
            cases.map(|(tc, _)| super::part1(tc)),
            cases.map(|(_, expected)| expected),
        )
    }

    #[test]
    fn part2() {
        let cases = &[
            ("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)
        ];

        assert_equal(
            cases.map(|(tc, _)| super::part2(tc)),
            cases.map(|(_, expected)| expected),
        )
    }
}
