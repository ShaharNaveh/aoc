use std::{collections::HashSet, ops::Deref};

use util::{Day, IVec2, aoc_main};

#[derive(Debug)]
struct Trees(HashSet<IVec2>);

impl From<&str> for Trees {
    fn from(value: &str) -> Self {
        Self(
            value
                .trim()
                .lines()
                .enumerate()
                .flat_map(|(y, line)| {
                    line.trim().char_indices().filter_map(move |(x, c)| {
                        (c == '#').then(|| IVec2::new(x.try_into().unwrap(), y.try_into().unwrap()))
                    })
                })
                .collect(),
        )
    }
}

impl Deref for Trees {
    type Target = HashSet<IVec2>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Trees {
    fn squares(&self) -> usize {
        let max = self.iter().fold(IVec2::ZERO, |acc, &pos| acc.max(pos));
        self.iter()
            .map(|&pos| {
                let furthest = max - pos;
                (1..=(furthest.x.min(furthest.y)))
                    .into_iter()
                    .filter(|&n| {
                        [IVec2::new(n, 0), IVec2::new(0, n), IVec2::splat(n)]
                            .into_iter()
                            .all(|offset| self.contains(&(pos + offset)))
                    })
                    .count()
            })
            .sum()
    }

    fn squares_rotated(&self) -> usize {
        self.iter()
            .flat_map(move |&a| {
                self.iter().filter(move |&&b| a != b).filter(move |&&b| {
                    let dist = b - a;
                    let offset = IVec2::new(-dist.y, dist.x);

                    let c = a + offset;
                    let d = b + offset;
                    self.contains(&c) && self.contains(&d)
                })
            })
            .count()
            / 4
    }
}

struct Day03;

impl Day for Day03 {
    type Parsed = Trees;

    fn parse(input: &str) -> Self::Parsed {
        input.into()
    }

    fn part1(input: &Self::Parsed) -> usize {
        input.squares()
    }

    fn part2(input: &Self::Parsed) -> usize {
        input.squares_rotated()
    }
}

aoc_main!(Day03);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        for (input, expected) in [
            (
                "
#...#
.....
.....
.....
#...#
",
                1,
            ),
            (
                "
.#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                "
.....
.....
.##..
.##..
.....
",
                1,
            ),
            (
                "
#.###
.##.#
##.##
.#.#.
.##.#
",
                1,
            ),
            (
                "
#..#
.##.
.##.
#..#
",
                2,
            ),
            (
                "
#...#
.....
..#.#
.....
#.#.#
",
                2,
            ),
            (
                "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
                2,
            ),
            (
                "
.##..
.##.#
.....
#.##.
..##.
",
                2,
            ),
            (
                "
#.#.#
.....
#.#.#
.....
#.#.#
",
                5,
            ),
            (
                "
#####
#####
#####
#####
#####
",
                30,
            ),
        ] {
            assert_eq!(Day03::part1(&Day03::parse(input)), expected, "{input}")
        }
    }

    #[test]
    fn part2() {
        for (input, expected) in [
            (
                "
#...#
.....
.....
.....
#...#
",
                1,
            ),
            (
                "
.#...
....#
.....
#....
...#.
",
                1,
            ),
            (
                "
..#..
.....
#...#
.....
..#..
",
                1,
            ),
            (
                "
....#..
.......
#......
.......
......#
.......
..#....
",
                1,
            ),
            (
                "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
                6,
            ),
            (
                "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
                6,
            ),
            (
                "
#.###
.##.#
##.##
.#.#.
.##.#
",
                5,
            ),
            (
                "
#######
#######
#######
#######
#######
#######
#######
",
                196,
            ),
        ] {
            assert_eq!(Day03::part2(&Day03::parse(input)), expected, "{input}")
        }
    }
}
