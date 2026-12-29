use std::{slice, str};
use std::collections::HashSet;
use itertools::Itertools;
use crate::Command::{Append, Backspace, Divide, Multiply, Octal, Replace};

const INPUT: &'static str = include_str!("../input.txt");

fn main() {
    dbg!(part1(INPUT));
    dbg!(part2(INPUT));
}

fn part1(input: &str) -> u32 {
    let available = parse_commands(input);

    let mut numbers = HashSet::<u32>::new();
    for a in apply_all_commands(0, &available) {
        numbers.insert(a);
        for b in  apply_all_commands(a, &available) {
            numbers.insert(b);
            for c in apply_all_commands(b, &available) {
                numbers.insert(c);
            }
        }
    }


    numbers.iter().sum()
}

fn apply_all_commands(start_value: u32, available: &[Command]) -> impl Iterator<Item = u32> {
    available.iter()
        .map(|c| apply(start_value, c))
        .collect_vec()
        .into_iter()
}

fn part2(_input: &str) -> u32 {
    0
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
    Replace {
        from: u8,
        to: u8,
    },
    Octal,
    Backspace,
}

impl From<&[u8]> for Command {
    fn from(value: &[u8]) -> Self {
        match value {
            [b'[', value, b']'] => Append(*value),
            [b'[', b'*', value, b']'] => Multiply(*value),
            [b'[', b'/', value, b']'] => Divide(*value),
            [b'[', from, b'-', b'>', to, b']'] => Replace {from: *from, to: *to},
            b"[oct]" => Octal,
            b"[bksp]" => Backspace,
            _ => panic!("unexpected token {value:?}")
        }
    }
}

fn apply(display: u32, command: &Command) -> u32 {
    use Command as C;
    match command {
        C::Append(digit) => {
            let mut d = display.to_string();
            d.push(*digit as char);
            d.parse().unwrap()
        }
        C::Multiply(digit) => display * parse_digit(digit),
        C::Divide(digit) => display / parse_digit(digit),
        C::Replace { from, to } => {
            let mut d = display.to_string();
            let to = str::from_utf8(slice::from_ref(to)).expect("utf8");
            d = d.replace(*from as char, to);
            d.parse().unwrap()
        }
        C::Octal => {
            format!("{:o}", display).parse().expect("octal rep is parsable as base 10")
        }
        C::Backspace => {
            let mut d = display.to_string();
            let _  = d.pop();
            d.parse().unwrap_or(0)
        }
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
        let cases = &[
            ("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268),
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