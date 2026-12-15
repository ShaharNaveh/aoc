use std::{
    collections::HashMap,
    ops::{ControlFlow, Deref},
};

use util::{Day, aoc_main};

#[derive(Clone, Debug)]
struct Label(String);

impl Deref for Label {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<&str> for Label {
    fn from(value: &str) -> Self {
        Self(value.trim().into())
    }
}

impl Label {
    fn min_instructions(&self) -> usize {
        (1..=self.len())
            .try_for_each(|len| {
                let mut pattern = HashMap::with_capacity(len);

                for (index, c) in self.char_indices().filter(|&(_, c)| c != '?') {
                    let key = index % len;
                    match pattern.get(&key) {
                        Some(item) if *item != c => return ControlFlow::Continue(()),
                        Some(_) => {}
                        None => {
                            pattern.insert(key, c);
                            continue;
                        }
                    }
                }

                ControlFlow::Break(len)
            })
            .break_value()
            .expect(&format!("Could not find min instructions for {}", self.0))
    }
}

#[derive(Debug)]
struct Labels(Box<[Label]>);

impl Labels {
    fn flatten(&self) -> Label {
        Label(
            self.iter()
                .map(|label| &label.0)
                .cloned()
                .collect::<String>(),
        )
    }
}

impl From<&str> for Labels {
    fn from(value: &str) -> Self {
        Self(value.trim().lines().map(Into::into).collect())
    }
}

impl Deref for Labels {
    type Target = Box<[Label]>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

struct Day04;

impl Day for Day04 {
    type Parsed = Labels;

    fn parse(input: &str) -> Self::Parsed {
        input.into()
    }

    fn part1(input: &Self::Parsed) -> usize {
        input.iter().map(|label| label.min_instructions()).sum()
    }

    fn part2(input: &Self::Parsed) -> usize {
        input.flatten().min_instructions()
    }
}

aoc_main!(Day04);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        for (input, expected) in [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ] {
            assert_eq!(Day04::part1(&Day04::parse(input)), expected, "{input}")
        }
    }
}
