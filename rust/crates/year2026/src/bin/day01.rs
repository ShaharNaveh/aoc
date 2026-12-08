use std::{collections::HashMap, ops::Deref};

use util::{Day, aoc_main};

#[derive(Debug)]
struct IDs(HashMap<usize, usize>);

impl IDs {
    fn top_n<F>(&self, n: usize, f: F) -> Box<[usize]>
    where
        F: Fn(usize, usize) -> bool,
    {
        let mut top = Vec::with_capacity(n);

        for (&id, &count) in self.iter() {
            let pos = top
                .iter()
                .position(|&(_, top_value)| f(count, top_value))
                .unwrap_or_else(|| top.len());

            if pos < n {
                top.insert(pos, (id, count));
                if top.len() > n {
                    top.pop();
                }
            }
        }

        top.into_iter().map(|(id, _)| id).collect()
    }
}

impl From<&str> for IDs {
    fn from(value: &str) -> Self {
        let mut counter = HashMap::new();
        value
            .trim()
            .lines()
            .filter_map(|l| l.parse().ok())
            .for_each(|id| *counter.entry(id).or_insert(0) += 1);

        Self(counter)
    }
}

impl Deref for IDs {
    type Target = HashMap<usize, usize>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

struct Day01;

impl Day for Day01 {
    type Parsed = IDs;

    fn parse(input: &str) -> Self::Parsed {
        input.into()
    }

    fn part1(input: &Self::Parsed) -> usize {
        input.top_n(3, |x, y| x > y).iter().product()
    }

    fn part2(input: &Self::Parsed) -> usize {
        input.top_n(3, |x, y| x < y).iter().product()
    }
}

aoc_main!(Day01);

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1() {
        assert_eq!(Day01::part1(&Day01::parse(INPUT)), 186276)
    }

    #[test]
    fn part2() {
        assert_eq!(Day01::part2(&Day01::parse(INPUT)), 193050)
    }
}
