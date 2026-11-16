use std::ops::Deref;

use util::{Day, aoc_main};

#[derive(Debug)]
struct Combinations<'a, T> {
    items: &'a [T],
    /// Current combination length.
    len: usize,
    idx: Vec<usize>,
    /// true if [`Self::idx`] hasn't been yielded yet for this [`Self::len`].
    fresh: bool,
}

impl<'a, T> From<&'a [T]> for Combinations<'a, T> {
    fn from(items: &'a [T]) -> Self {
        Self {
            items,
            len: 0,
            idx: vec![],
            fresh: true,
        }
    }
}

impl<'a, T> Iterator for Combinations<'a, T> {
    type Item = Vec<&'a T>;

    fn next(&mut self) -> Option<Self::Item> {
        let n = self.items.len();
        loop {
            if self.len > n {
                return None;
            }

            if self.fresh {
                self.fresh = false;
                self.idx = (0..self.len).collect();
            } else {
                // find rightmost index that can be incremented.
                if let Some(i) = (0..self.len)
                    .rev()
                    .find(|&i| self.idx[i] != i + n - self.len)
                {
                    self.idx[i] += 1;
                    ((i + 1)..self.len).for_each(|j| self.idx[j] = self.idx[j - 1] + 1);
                } else {
                    self.len += 1;
                    self.fresh = true;
                    continue;
                }
            }

            return Some(self.idx.iter().map(|&i| &self.items[i]).collect());
        }
    }
}

#[derive(Debug)]
struct Packages(Box<[usize]>);

impl From<&str> for Packages {
    fn from(value: &str) -> Self {
        value
            .trim()
            .lines()
            .filter_map(|s| s.parse().ok())
            .collect()
    }
}

impl FromIterator<usize> for Packages {
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = usize>,
    {
        Self(iter.into_iter().collect())
    }
}

impl Deref for Packages {
    type Target = Box<[usize]>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Packages {
    fn solve(&self, groups: usize) -> usize {
        let group_sum = self.iter().sum::<usize>() / groups;
        let mut combinations = Combinations::from(self.0.deref())
            .filter(|comb| comb.iter().copied().sum::<usize>() == group_sum);

        let first = combinations.next().unwrap();
        let len = first.len();
        let quantum = first.into_iter().product::<usize>();

        combinations
            .map_while(|comb| (comb.len() == len).then(|| comb.into_iter().product::<usize>()))
            .chain(std::iter::once(quantum))
            .min()
            .unwrap()
    }
}

struct Day24;

impl Day for Day24 {
    type Parsed = Packages;

    fn parse(input: &str) -> Self::Parsed {
        input.into()
    }

    fn part1(input: &Self::Parsed) -> usize {
        input.solve(3)
    }

    fn part2(input: &Self::Parsed) -> usize {
        input.solve(4)
    }
}

aoc_main!(Day24);

#[cfg(test)]
mod tests {
    use super::*;

    fn packages() -> Packages {
        (1..=5).into_iter().chain(7..=11).collect()
    }

    #[test]
    fn part1() {
        assert_eq!(packages().solve(3), 99);
    }

    #[test]
    fn part2() {
        assert_eq!(packages().solve(4), 44);
    }
}
