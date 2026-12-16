use std::{
    collections::HashSet,
    ops::{Deref, DerefMut},
};

use util::{Day, aoc_main};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Instruction {
    Append(char),
    Mul(usize),
    Div(usize),
    Replace { from: char, to: char },
    Oct,
    Bksp,
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let raw = value.trim().trim_start_matches('[').trim_end_matches(']');

        if raw == "oct" {
            return Self::Oct;
        } else if raw == "bksp" {
            return Self::Bksp;
        }

        if let Some((from, to)) = raw.split_once("->") {
            debug_assert_eq!(from.len(), 1);
            debug_assert_eq!(to.len(), 1);

            return Self::Replace {
                from: from.chars().next().unwrap(),
                to: to.chars().next().unwrap(),
            };
        }

        let mut chars = raw.chars();
        match chars.next().unwrap() {
            '/' => Self::Div(chars.as_str().parse().unwrap()),
            '*' => Self::Mul(chars.as_str().parse().unwrap()),
            other => Self::Append(other),
        }
    }
}

#[derive(Clone, Debug)]
struct Instructions(HashSet<Instruction>);

impl Deref for Instructions {
    type Target = HashSet<Instruction>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<&str> for Instructions {
    fn from(value: &str) -> Self {
        Self(
            value
                .trim()
                .split_ascii_whitespace()
                .map(Into::into)
                .collect(),
        )
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Microwave {
    display: String,
}

impl From<&Microwave> for usize {
    fn from(value: &Microwave) -> Self {
        value.display.parse().unwrap()
    }
}

impl From<&str> for Microwave {
    fn from(value: &str) -> Self {
        String::from(value).into()
    }
}

impl From<String> for Microwave {
    fn from(value: String) -> Self {
        Self { display: value }
    }
}

/*
impl From<usize> for Microwave {
    fn from(value: usize) -> Self {
        Self {
            display: value.to_string(),
        }
    }
}
*/

impl Deref for Microwave {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.display
    }
}

impl DerefMut for Microwave {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.display
    }
}

impl Default for Microwave {
    fn default() -> Self {
        Self {
            display: "0".into(),
        }
    }
}

impl Microwave {
    fn walk_limit(&self, instructions: &Instructions, depth: usize, seen: &mut HashSet<Self>) {
        let Some(ndepth) = depth.checked_sub(1) else {
            return;
        };

        seen.insert(self.clone());

        for instruction in instructions.iter() {
            self.clone()
                .apply(*instruction)
                .walk_limit(instructions, ndepth, seen);
        }
    }

    fn walk_limitless(&self, instructions: &Instructions, seen: &mut HashSet<Self>) {
        let mut todo = vec![self.clone()];
        while let Some(microwave) = todo.pop() {
            if !seen.insert(microwave.clone()) {
                continue;
            }
            for instruction in instructions.iter() {
                let nmicrowave = microwave.apply(*instruction);
                if nmicrowave.len() > 4 {
                    continue;
                }

                todo.push(nmicrowave);
            }
        }
    }

    fn walk(&self, instructions: &Instructions, depth_limit: Option<usize>) -> usize {
        let mut seen = HashSet::new();

        if let Some(depth) = depth_limit.map(|x| x + 1) {
            self.walk_limit(instructions, depth, &mut seen);
        } else {
            self.walk_limitless(instructions, &mut seen);
        }

        seen.iter().map(usize::from).sum()
    }

    fn apply(&self, instruction: Instruction) -> Self {
        match instruction {
            Instruction::Append(c) if self.display == "0" => c.to_string(),
            Instruction::Append(c) => format!("{}{}", self.display, c),
            Instruction::Div(x) => (usize::from(self) / x).to_string(),
            Instruction::Mul(x) => (usize::from(self) * x).to_string(),
            Instruction::Replace { from, to } => {
                self.display.replace(&from.to_string(), &to.to_string())
            }
            Instruction::Oct => format!("{:o}", usize::from(self)),
            Instruction::Bksp => {
                if self.len() == 1 {
                    "0".into()
                } else {
                    let mut chars = self.display.chars();
                    chars.next_back();
                    chars.as_str().to_string()
                }
            }
        }
        .into()
    }
}

struct Day05;

impl Day for Day05 {
    type Parsed = Instructions;

    fn parse(input: &str) -> Self::Parsed {
        input.into()
    }

    fn part1(input: &Self::Parsed) -> usize {
        Microwave::default().walk(input, Some(3))
    }

    fn part2(input: &Self::Parsed) -> usize {
        Microwave::default().walk(input, None)
    }
}

aoc_main!(Day05);

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1() {
        assert_eq!(Day05::part1(&Day05::parse(INPUT)), 4268)
    }

    #[test]
    fn part2() {
        assert_eq!(Day05::part2(&Day05::parse(INPUT)), 35332647)
    }
}
