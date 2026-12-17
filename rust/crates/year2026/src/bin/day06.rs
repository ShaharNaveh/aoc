use std::{
    collections::{BTreeSet, HashMap},
    ops::{Deref, DerefMut},
};

use util::{Day, IVec2, aoc_main};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct LightID(usize);

impl From<usize> for LightID {
    fn from(value: usize) -> Self {
        Self(value)
    }
}

impl From<&str> for LightID {
    fn from(value: &str) -> Self {
        Self(value.parse().unwrap())
    }
}

#[derive(Clone, Debug, Default)]
struct Lights(BTreeSet<LightID>);

impl<const N: usize> From<[LightID; N]> for Lights {
    fn from(value: [LightID; N]) -> Self {
        Self(value.into())
    }
}

impl FromIterator<LightID> for Lights {
    fn from_iter<I: IntoIterator<Item = LightID>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl From<&str> for Lights {
    fn from(value: &str) -> Self {
        Self(value.trim().split(',').map(|x| x.trim().into()).collect())
    }
}

impl Deref for Lights {
    type Target = BTreeSet<LightID>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Lights {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Clone, Debug)]
struct Connections(HashMap<LightID, Lights>);

impl Deref for Connections {
    type Target = HashMap<LightID, Lights>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Connections {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<&str> for Connections {
    fn from(value: &str) -> Self {
        let mut table = HashMap::new();
        for line in value.trim().lines().map(|l| l.trim()) {
            let (raw_id, raw_connected) = line.split_once('-').unwrap();
            let id = raw_id.into();
            let connected = Lights::from(raw_connected);

            for other in connected.iter() {
                table
                    .entry(*other)
                    .or_insert_with(Lights::default)
                    .insert(id);
            }

            table
                .entry(id)
                .or_insert_with(Lights::default)
                .extend(connected.iter());
        }

        Self(table)
    }
}

#[derive(Clone, Debug)]
struct Grid(HashMap<IVec2, LightID>);

impl Grid {
    fn middle(&self) -> LightID {
        let max = self.keys().fold(IVec2::ZERO, |acc, &pos| acc.max(pos));
        self[&(max / 2)]
    }

    fn loc_of<T>(mut self, target: T, known_pos: &HashMap<LightID, IVec2>) -> IVec2
    where
        T: Into<LightID>,
    {
        let known_pos_1 = known_pos[&1.into()].yx();
        let known_pos_2 = known_pos[&2.into()].yx();
        let known_pos_3 = known_pos[&3.into()].yx();

        let pos_1_2 = known_pos_2 - known_pos_1;
        let pos_2_3 = known_pos_3 - known_pos_2;

        let (mut vec_1_2, mut vec_2_3) = self.vecs();

        while (pos_1_2 != vec_1_2) && (pos_2_3 != vec_2_3) {
            self = self.rotate();
            (vec_1_2, vec_2_3) = self.vecs();
        }

        let pos_1 = self.pos(1);

        let linear_shift = known_pos_1 - pos_1;

        (self.pos(target) + linear_shift).yx()
    }

    fn pos<T>(&self, target: T) -> IVec2
    where
        T: Into<LightID>,
    {
        let target = target.into();
        self.iter()
            .find_map(|(&pos, &light)| (light == target).then_some(pos))
            .unwrap()
    }

    fn vecs(&self) -> (IVec2, IVec2) {
        let pos_1 = self.pos(1);
        let pos_2 = self.pos(2);
        let pos_3 = self.pos(3);

        let vec_1_2 = pos_2 - pos_1;
        let vec_2_3 = pos_3 - pos_2;

        (vec_1_2, vec_2_3)
    }

    fn rotate(&self) -> Self {
        let rotated = self
            .iter()
            .map(|(&pos, &id)| (IVec2::new(-pos.y, pos.x), id))
            .collect::<Vec<_>>();

        let min = rotated
            .iter()
            .map(|(pos, _)| *pos)
            .fold(IVec2::splat(i32::MAX), |acc, pos| acc.min(pos));

        Self(
            rotated
                .into_iter()
                .map(|(pos, id)| (pos - min, id))
                .collect::<_>(),
        )
    }
}

impl From<HashMap<IVec2, LightID>> for Grid {
    fn from(value: HashMap<IVec2, LightID>) -> Self {
        Self(value)
    }
}

impl From<Connections> for Grid {
    fn from(mut connections: Connections) -> Self {
        let corners = connections
            .iter()
            .filter_map(|(&id, lights)| (lights.len() == 2).then_some(id))
            .collect::<BTreeSet<_>>();

        debug_assert_eq!(corners.len(), 4);

        let mut grid = HashMap::with_capacity(connections.len());

        let mut cur_pos = IVec2::ZERO;

        grid.insert(cur_pos, corners.iter().next().copied().unwrap());

        let mut pq = BTreeSet::new();

        let mut last_connected_to = 0;

        loop {
            let cur_light = grid[&cur_pos];
            let cur_connected = connections[&cur_light].clone();

            let is_last_line = last_connected_to == 1 && cur_connected.len() == 1;
            last_connected_to = cur_connected.len();

            let offset = if !is_last_line && cur_connected.len() == 1 {
                IVec2::Y
            } else if u32::try_from(cur_pos.y).unwrap().is_multiple_of(2) {
                IVec2::X
            } else {
                IVec2::NEG_X
            };

            let Some(next_light) = cur_connected.iter().min_by_key(|&light| {
                let is_prio = pq.contains(light) && offset != IVec2::Y && cur_pos.y.is_positive();
                (!is_prio, connections[light].len())
            }) else {
                return grid.into();
            };

            for neighbor in cur_connected.iter().copied() {
                if let Some(lights) = connections.get_mut(&neighbor) {
                    lights.remove(&cur_light);
                }

                pq.insert(neighbor);
            }

            connections.remove(&cur_light);
            cur_pos += offset;
            grid.insert(cur_pos, *next_light);
        }
    }
}

impl From<&str> for Grid {
    fn from(value: &str) -> Self {
        Connections::from(value).into()
    }
}

impl Deref for Grid {
    type Target = HashMap<IVec2, LightID>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

struct Day06;

impl Day for Day06 {
    type Parsed = Grid;

    fn parse(input: &str) -> Self::Parsed {
        input.into()
    }

    fn part1(input: &Self::Parsed) -> usize {
        input.middle().0
    }

    fn part2(input: &Self::Parsed) -> String {
        let pos = input.clone().loc_of(
            2026,
            &HashMap::from([
                (1.into(), IVec2::new(47, 30)),
                (2.into(), IVec2::new(29, 59)),
                (3.into(), IVec2::new(56, 35)),
            ]),
        );

        format!("{},{}", pos.x, pos.y)
    }
}

aoc_main!(Day06);

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part1() {
        assert_eq!(Day06::part1(&Day06::parse(INPUT)), 6)
    }

    #[test]
    fn part2() {
        let pos = Grid::from(INPUT).loc_of(
            7,
            &HashMap::from([
                (1.into(), IVec2::new(11, 20)),
                (2.into(), IVec2::new(10, 22)),
                (3.into(), IVec2::new(12, 20)),
            ]),
        );

        debug_assert_eq!(pos, IVec2::new(12, 22))
    }
}
