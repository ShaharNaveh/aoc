use std::{collections::HashMap, ops::Deref};

use util::{Day, aoc_main};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const LEN: i32 = 6;

    const fn index(self) -> i32 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            other => panic!("Unknown '{other}'"),
        }
    }
}

#[derive(Debug)]
struct Waypoints(Box<[Waypoint]>);

impl From<&str> for Waypoints {
    fn from(value: &str) -> Self {
        Self(value.trim().chars().map(Into::into).collect())
    }
}

impl Deref for Waypoints {
    type Target = Box<[Waypoint]>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Clone, Copy, Debug)]
struct Robot {
    pos: Waypoint,
}

impl Robot {
    fn walk_to(self, waypoint: Waypoint) -> usize {
        ((((waypoint.index() - self.pos.index() - 1) % Waypoint::LEN + Waypoint::LEN)
            % Waypoint::LEN)
            + 1)
        .try_into()
        .unwrap()
    }

    fn walk(&mut self, waypoints: &Waypoints) -> usize {
        let mut steps = 0;
        waypoints.iter().for_each(|&waypoint| {
            steps += self.walk_to(waypoint);
            self.pos = waypoint;
        });

        steps
    }

    fn walk_furthest(&mut self, waypoints: &Waypoints) -> usize {
        let mut counter = HashMap::new();
        waypoints
            .iter()
            .for_each(|&waypoint| *counter.entry(waypoint).or_insert(0) += 1);

        let mut steps = 0;
        while let Some((waypoint, count)) = counter
            .iter()
            .map(|(&w, &c)| (w, c))
            .max_by_key(|&(w, _)| self.walk_to(w))
        {
            steps += self.walk_to(waypoint) + ((Waypoint::LEN as usize) * (count - 1));
            self.pos = waypoint;
            counter.remove(&waypoint);
        }

        steps
    }
}

impl Default for Robot {
    fn default() -> Self {
        Self { pos: Waypoint::Red }
    }
}

struct Day02;

impl Day for Day02 {
    type Parsed = Waypoints;

    fn parse(input: &str) -> Self::Parsed {
        input.into()
    }

    fn part1(input: &Self::Parsed) -> usize {
        Robot::default().walk(input)
    }

    fn part2(input: &Self::Parsed) -> usize {
        Robot::default().walk_furthest(input)
    }
}

aoc_main!(Day02);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        for (input, expected) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(Day02::part1(&Day02::parse(input)), expected, "{input}")
        }
    }

    #[test]
    fn part2() {
        for (input, expected) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(Day02::part2(&Day02::parse(input)), expected, "{input}")
        }
    }
}
